// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

pub mod agents;
pub mod cockpit_http;
pub mod cockpit_ui;
pub mod dream;
pub mod fuzzy;
pub mod gif_lzw;
pub mod hal;
pub mod mcp_tools;
pub mod security;
pub mod url_clean;

pub const NALA_DECK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 64-bit FNV-1a hash (zero-alloc, constant-time byte walk) for deduplication & privacy fingerprints.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Minimal safe JSON string escaper (0 external crates).
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_is_deterministic() {
        assert_eq!(fnv1a64(b"NALA Deck"), fnv1a64(b"NALA Deck"));
        assert_ne!(fnv1a64(b"NALA Deck"), fnv1a64(b"NALA deck"));
    }
}
