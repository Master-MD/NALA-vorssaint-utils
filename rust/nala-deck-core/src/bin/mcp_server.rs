// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Local-Only 12-Tool Stdio MCP JSON-RPC 2.0 Server for NALA Deck (0% Python, 0 crates).

use nala_deck_core::mcp_tools::handle_jsonrpc_line;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if let Some(response) = handle_jsonrpc_line(&line) {
            let _ = writeln!(stdout, "{response}");
            let _ = stdout.flush();
        }
    }
}
