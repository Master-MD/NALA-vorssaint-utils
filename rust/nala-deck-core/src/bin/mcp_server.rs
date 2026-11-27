// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Local-Only Stdio MCP JSON-RPC 2.0 Server for NALA Deck (0% Python, 0 crates).

use nala_deck_core::agents::{discover_nala_apps, discovered_apps_json};
use nala_deck_core::dream::{compile_ide_prompt, proposals_json};
use nala_deck_core::fuzzy::fuzzy_score;
use nala_deck_core::url_clean::clean_url;
use nala_deck_core::{fnv1a64, json_escape, NALA_DECK_VERSION};
use std::io::{self, BufRead, Write};

fn extract_json_str(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = line.find(&needle)?;
    let rest = &line[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => {
                if let Some(esc) = chars.next() {
                    match esc {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        other => out.push(other),
                    }
                }
            }
            other => out.push(other),
        }
    }
    None
}

fn extract_id(line: &str) -> String {
    if let Some(idx) = line.find("\"id\"") {
        let rest = &line[idx + 4..];
        if let Some(colon) = rest.find(':') {
            let after = rest[colon + 1..].trim_start();
            if after.starts_with('"') {
                if let Some(end) = after[1..].find('"') {
                    return format!("\"{}\"", &after[1..1 + end]);
                }
            } else {
                let digits: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                if !digits.is_empty() {
                    return digits;
                }
            }
        }
    }
    "null".to_string()
}

fn tools_list_json() -> &'static str {
    r#"{"tools":[
{"name":"deck_version_info","description":"Returns NALA Deck Rust core version and zero-Python status","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_discover_nala_apps","description":"Lists installed NALA*.app bundles under /Applications","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_fuzzy_rank","description":"Scores a query against a candidate string using the Safe Rust fuzzy engine","inputSchema":{"type":"object","properties":{"query":{"type":"string"},"candidate":{"type":"string"}},"required":["query","candidate"]}},
{"name":"deck_clean_url","description":"Strips tracking parameters (utm_*, fbclid, gclid, si, etc.) in O(N) safe Rust","inputSchema":{"type":"object","properties":{"url":{"type":"string"}},"required":["url"]}},
{"name":"deck_fnv1a_hash","description":"Computes a 64-bit FNV-1a hex fingerprint","inputSchema":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}},
{"name":"deck_dream_proposals","description":"Returns the NALA Deck Dream/REA/RSI solution & delta overview matrix","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_compile_ide_prompt","description":"Compiles a TheStandart + NCSP v2.5 Multi-IDE prompt for Antigravity, Codex, ZCode, or OpenCode","inputSchema":{"type":"object","properties":{"tool":{"type":"string"},"proposal_id":{"type":"string"}},"required":["tool","proposal_id"]}}
]}"#
}

fn call_tool(line: &str) -> String {
    let name = extract_json_str(line, "name").unwrap_or_default();
    let text = match name.as_str() {
        "deck_version_info" => format!(
            "{{\"name\":\"NALA Deck\",\"version\":\"{NALA_DECK_VERSION}\",\"python_percent\":0.0,\"unsafe_code\":false}}"
        ),
        "deck_discover_nala_apps" => discovered_apps_json(&discover_nala_apps()),
        "deck_fuzzy_rank" => {
            let q = extract_json_str(line, "query").unwrap_or_default();
            let c = extract_json_str(line, "candidate").unwrap_or_default();
            format!("{{\"score\":{}}}", fuzzy_score(&q, &c))
        }
        "deck_clean_url" => {
            let u = extract_json_str(line, "url").unwrap_or_default();
            format!("{{\"cleaned\":{}}}", json_escape(&clean_url(&u)))
        }
        "deck_fnv1a_hash" => {
            let t = extract_json_str(line, "text").unwrap_or_default();
            format!("{{\"fnv1a64\":\"{:016x}\"}}", fnv1a64(t.as_bytes()))
        }
        "deck_dream_proposals" => proposals_json(),
        "deck_compile_ide_prompt" => {
            let tool = extract_json_str(line, "tool").unwrap_or_else(|| "Antigravity".to_string());
            let pid = extract_json_str(line, "proposal_id").unwrap_or_else(|| "DECK-RSI-01".to_string());
            compile_ide_prompt(&tool, &pid)
        }
        other => format!("{{\"error\":{}}}", json_escape(&format!("unknown tool: {other}"))),
    };
    format!(
        "{{\"content\":[{{\"type\":\"text\",\"text\":{}}}]}}",
        json_escape(&text)
    )
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = extract_id(trimmed);
        let method = extract_json_str(trimmed, "method").unwrap_or_default();
        let response = match method.as_str() {
            "initialize" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"nala-deck-mcp\",\"version\":\"{NALA_DECK_VERSION}\"}}}}}}"
            ),
            "notifications/initialized" => continue,
            "tools/list" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{}}}",
                tools_list_json()
            ),
            "tools/call" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{}}}",
                call_tool(trimmed)
            ),
            _ => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}"
            ),
        };
        let _ = writeln!(stdout, "{response}");
        let _ = stdout.flush();
    }
}
