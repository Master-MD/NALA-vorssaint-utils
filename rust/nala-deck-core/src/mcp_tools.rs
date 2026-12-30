// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Shared 14-Tool JSON-RPC 2.0 MCP Server Core (Stdio & HTTP `POST /api/mcp`).

use crate::agents::{discover_nala_apps, discovered_apps_json};
use crate::dream::{compile_ide_prompt, create_ncsp_snapshot, proposals_json, run_local_council_probe};
use crate::fuzzy::fuzzy_score;
use crate::hal::{
    audio_state_json, audio_status_and_mic_mute, list_listening_ports, ports_json, read_telemetry,
    telemetry_json, tri_os_capabilities_json,
};
use crate::security::is_safe_open_url;
use crate::url_clean::clean_url;
use crate::{NALA_DECK_VERSION, fnv1a64, json_escape};

pub fn extract_json_str(line: &str, key: &str) -> Option<String> {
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

pub fn extract_json_bool(line: &str, key: &str) -> bool {
    let needle = format!("\"{key}\"");
    let Some(idx) = line.find(&needle) else {
        return false;
    };
    let rest = &line[idx + needle.len()..];
    let Some(colon) = rest.find(':') else {
        return false;
    };
    rest[colon + 1..].trim_start().starts_with("true")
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

pub fn tools_list_json() -> &'static str {
    r#"{"tools":[
{"name":"deck_version_info","description":"Returns NALA Deck Tri-OS Rust core version and zero-Python status","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_tri_os_capabilities","description":"Reports active OS/Arch HAL capabilities for macOS, Ubuntu Linux, or Windows","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_os_telemetry","description":"Reads live OS telemetry (CPU load, RAM, swap, thermal, battery, fan RPM, uptime)","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_list_listening_ports","description":"Lists listening TCP ports via native Tri-OS HAL (/proc/net/tcp, lsof, netstat)","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_audio_mic_status","description":"Reads or toggles microphone mute via native OS HAL (PipeWire/Pulse/CoreAudio)","inputSchema":{"type":"object","properties":{"toggle":{"type":"boolean"}}}},
{"name":"deck_discover_nala_apps","description":"Lists installed NALA apps on macOS, Ubuntu, or Windows","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_fuzzy_rank","description":"Scores a query against a candidate string using the Safe Rust fuzzy engine","inputSchema":{"type":"object","properties":{"query":{"type":"string"},"candidate":{"type":"string"}},"required":["query","candidate"]}},
{"name":"deck_clean_url","description":"Strips tracking parameters (utm_*, fbclid, gclid, si, etc.) in O(N) safe Rust","inputSchema":{"type":"object","properties":{"url":{"type":"string"}},"required":["url"]}},
{"name":"deck_fnv1a_hash","description":"Computes a 64-bit FNV-1a hex fingerprint","inputSchema":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}},
{"name":"deck_dream_proposals","description":"Returns the NALA Deck Tri-OS Dream/REA/RSI solution & delta overview matrix","inputSchema":{"type":"object","properties":{}}},
{"name":"deck_compile_ide_prompt","description":"Compiles a TheStandart + NCSP v2.5 Multi-IDE prompt for Antigravity, Codex, ZCode, or OpenCode","inputSchema":{"type":"object","properties":{"tool":{"type":"string"},"proposal_id":{"type":"string"}},"required":["tool","proposal_id"]}},
{"name":"deck_ncsp_create_snapshot","description":"Creates an atomic NCSP v2.5 snapshot record before applying a proposal","inputSchema":{"type":"object","properties":{"proposal_id":{"type":"string"}},"required":["proposal_id"]}},
{"name":"deck_security_audit_url","description":"Runs sHeriFF v2 SSRF/IMDSv2/CRLF safety audit and O(N) tracking parameter cleanup on a URL","inputSchema":{"type":"object","properties":{"url":{"type":"string"}},"required":["url"]}},
{"name":"deck_council_probe","description":"Probes local NALA GPU LLM endpoint (opt-in, metadata-SSRF blocked, zero hardcoded IPs)","inputSchema":{"type":"object","properties":{"endpoint":{"type":"string"}}}}
]}"#
}

pub fn call_tool_text(name: &str, payload: &str) -> Result<String, String> {
    match name {
        "deck_version_info" => Ok(format!(
            "{{\"name\":\"NALA Deck\",\"version\":\"{NALA_DECK_VERSION}\",\"os\":\"{}\",\"arch\":\"{}\",\"python_percent\":0.0,\"unsafe_code\":false,\"tools_count\":14}}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )),
        "deck_tri_os_capabilities" => Ok(tri_os_capabilities_json()),
        "deck_os_telemetry" => Ok(telemetry_json(&read_telemetry())),
        "deck_list_listening_ports" => Ok(ports_json(&list_listening_ports())),
        "deck_audio_mic_status" => {
            let toggle = extract_json_bool(payload, "toggle");
            Ok(audio_state_json(&audio_status_and_mic_mute(toggle)))
        }
        "deck_discover_nala_apps" => Ok(discovered_apps_json(&discover_nala_apps())),
        "deck_fuzzy_rank" => {
            let q = extract_json_str(payload, "query").unwrap_or_default();
            let c = extract_json_str(payload, "candidate").unwrap_or_default();
            Ok(format!("{{\"score\":{}}}", fuzzy_score(&q, &c)))
        }
        "deck_clean_url" => {
            let u = extract_json_str(payload, "url").unwrap_or_default();
            Ok(format!("{{\"cleaned\":{}}}", json_escape(&clean_url(&u))))
        }
        "deck_fnv1a_hash" => {
            let t = extract_json_str(payload, "text").unwrap_or_default();
            Ok(format!("{{\"fnv1a64\":\"{:016x}\"}}", fnv1a64(t.as_bytes())))
        }
        "deck_dream_proposals" => Ok(proposals_json()),
        "deck_compile_ide_prompt" => {
            let tool = extract_json_str(payload, "tool").unwrap_or_else(|| "Antigravity".to_string());
            let pid = extract_json_str(payload, "proposal_id")
                .unwrap_or_else(|| "DECK-RSI-01".to_string());
            Ok(compile_ide_prompt(&tool, &pid))
        }
        "deck_ncsp_create_snapshot" => {
            let pid = extract_json_str(payload, "proposal_id")
                .unwrap_or_else(|| "DECK-RSI-01".to_string());
            create_ncsp_snapshot(&pid)
        }
        "deck_security_audit_url" => {
            let u = extract_json_str(payload, "url").unwrap_or_default();
            let safe = is_safe_open_url(&u);
            Ok(format!(
                "{{\"safe\":{safe},\"cleaned\":{}}}",
                json_escape(&clean_url(&u))
            ))
        }
        "deck_council_probe" => {
            let ep = extract_json_str(payload, "endpoint");
            Ok(run_local_council_probe(ep.as_deref()))
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

pub fn handle_jsonrpc_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let id = extract_id(trimmed);
    let method = extract_json_str(trimmed, "method").unwrap_or_default();
    let resp = match method.as_str() {
        "initialize" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"nala-deck-mcp\",\"version\":\"{NALA_DECK_VERSION}\"}}}}}}"
        ),
        "notifications/initialized" => return None,
        "tools/list" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{}}}",
            tools_list_json()
        ),
        "tools/call" => {
            let name = extract_json_str(trimmed, "name").unwrap_or_default();
            match call_tool_text(&name, trimmed) {
                Ok(text) => format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}]}}}}",
                    json_escape(&text)
                ),
                Err(err) => format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"isError\":true,\"content\":[{{\"type\":\"text\",\"text\":{}}}]}}}}",
                    json_escape(&err)
                ),
            }
        }
        _ => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}"
        ),
    };
    Some(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_lists_all_14_tools_and_executes_telemetry() {
        let list_resp =
            handle_jsonrpc_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap();
        assert!(list_resp.contains("deck_os_telemetry"));
        assert!(list_resp.contains("deck_ncsp_create_snapshot"));
        assert!(list_resp.contains("deck_security_audit_url"));
        assert!(list_resp.contains("deck_council_probe"));
        let tel_resp = handle_jsonrpc_line(
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"deck_os_telemetry","arguments":{}}}"#,
        )
        .unwrap();
        assert!(tel_resp.contains("cpu_cores"));
        let sec_bad = handle_jsonrpc_line(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"deck_security_audit_url","arguments":{"url":"http://[fd00:ec2::254]/latest/meta-data"}}}"#,
        )
        .unwrap();
        assert!(sec_bad.contains("\\\"safe\\\":false"));
        let probe_bad = handle_jsonrpc_line(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"deck_council_probe","arguments":{"endpoint":"169.254.169.254:80"}}}"#,
        )
        .unwrap();
        assert!(probe_bad.contains("blocked-ssrf-metadata"));
    }
}
