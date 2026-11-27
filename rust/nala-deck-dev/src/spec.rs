// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Length-prefixed binary/text-safe line reader for `.spec` manifests (0 external crates).
//! Format: every token is encoded as `<byte_len>:<exact utf-8 bytes>\n` so arbitrary
//! newlines, quotes, backslashes, and Swift source code round-trip with 0 escaping loss.

pub struct SpecReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> SpecReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn is_eof(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn read_line(&mut self) -> Result<&'a str, String> {
        if self.pos >= self.data.len() {
            return Err("unexpected EOF reading line".to_string());
        }
        let start = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != b'\n' {
            self.pos += 1;
        }
        let end = self.pos;
        if self.pos < self.data.len() && self.data[self.pos] == b'\n' {
            self.pos += 1;
        }
        std::str::from_utf8(&self.data[start..end])
            .map_err(|e| format!("invalid utf-8 at {}: {e}", start))
    }

    pub fn read_usize(&mut self) -> Result<usize, String> {
        let s = self.read_line()?;
        s.parse::<usize>()
            .map_err(|e| format!("expected usize, got {:?}: {e}", s))
    }

    pub fn read_i64(&mut self) -> Result<i64, String> {
        let s = self.read_line()?;
        s.parse::<i64>()
            .map_err(|e| format!("expected i64, got {:?}: {e}", s))
    }

    pub fn read_str(&mut self) -> Result<String, String> {
        let len = self.read_usize()?;
        if self.pos + len > self.data.len() {
            return Err(format!(
                "truncated string: need {} bytes, only {} left",
                len,
                self.data.len().saturating_sub(self.pos)
            ));
        }
        let slice = &self.data[self.pos..self.pos + len];
        self.pos += len;
        if self.pos < self.data.len() && self.data[self.pos] == b'\n' {
            self.pos += 1;
        }
        std::str::from_utf8(slice)
            .map(|s| s.to_string())
            .map_err(|e| format!("invalid utf-8 string payload: {e}"))
    }

    pub fn read_opt_str(&mut self) -> Result<Option<String>, String> {
        let flag = self.read_line()?;
        match flag {
            "0" => Ok(None),
            "1" => Ok(Some(self.read_str()?)),
            other => Err(format!("expected 0/1 optional marker, got {:?}", other)),
        }
    }
}
