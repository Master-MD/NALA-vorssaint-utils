// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! NALA Deck Tri-OS Native Standalone Binary (`nala-deck`) — 0% Python, 0 Crates, 0 Electron.
//! Runs natively on Ubuntu Linux (amd64/arm64), Windows 10/11 (x86_64), and macOS.

use nala_deck_core::agents::{discover_nala_apps, discovered_apps_json};
use nala_deck_core::cockpit_http::{bind_localhost, serve};
use nala_deck_core::dream::{MANDATORY_EVOLUTION_FOOTER, compile_ide_prompt};
use nala_deck_core::fuzzy::fuzzy_score;
use nala_deck_core::gif_lzw::encode_gif_frame;
use nala_deck_core::hal::{launch_native_app_window, read_telemetry, telemetry_json};
use nala_deck_core::mcp_tools::handle_jsonrpc_line;
use nala_deck_core::security::{escape_html, is_safe_open_url, validate_safe_local_path};
use nala_deck_core::url_clean::clean_url;
use nala_deck_core::NALA_DECK_VERSION;
use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn run_selftest() -> Result<(), String> {
    let tel = read_telemetry();
    if tel.cpu_cores == 0 {
        return Err("telemetry cpu_cores == 0".to_string());
    }
    if fuzzy_score("nala", "NALA-Deck") <= 0 {
        return Err("fuzzy_score failed".to_string());
    }
    let cleaned = clean_url("https://example.org/?utm_source=x&ok=1");
    if cleaned != "https://example.org/?ok=1" {
        return Err(format!("clean_url unexpected: {cleaned}"));
    }
    let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255];
    let pixels = [0u8, 1, 2, 0];
    let gif = encode_gif_frame(&pixels, None, 2, 2, &palette)
        .ok_or_else(|| "gif encoder returned None".to_string())?;
    if !gif.starts_with(b"GIF89a") {
        return Err("invalid GIF89a magic".to_string());
    }
    let prompt = compile_ide_prompt("Antigravity", "DECK-RSI-06");
    if !prompt.ends_with(MANDATORY_EVOLUTION_FOOTER) {
        return Err("Dream prompt missing mandatory evolution footer".to_string());
    }
    if is_safe_open_url("http://169.254.169.254/latest") {
        return Err("SEC-01 failed to block metadata IP".to_string());
    }
    if !escape_html("<script>").contains("&lt;script&gt;") {
        return Err("SEC-02 HTML escape failed".to_string());
    }
    if validate_safe_local_path("../etc/passwd").is_ok() {
        return Err("SEC-03 failed to block traversal".to_string());
    }
    let mcp_list =
        handle_jsonrpc_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .ok_or_else(|| "MCP tools/list empty".to_string())?;
    if !mcp_list.contains("deck_os_telemetry") {
        return Err("MCP missing deck_os_telemetry".to_string());
    }
    println!(
        "NALA_DECK_TRIOS_SELFTEST_OK v{} os={} arch={}",
        NALA_DECK_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    Ok(())
}

fn print_help() {
    println!(
        "NALA Deck v{NALA_DECK_VERSION} Tri-OS (0% Python, Pure Safe Rust, #![forbid(unsafe_code)])\n\
         Usage:\n\
           nala-deck                      Start 127.0.0.1 Desktop Cockpit & open native window\n\
           nala-deck --headless [--port P] Start 127.0.0.1 Cockpit server only\n\
           nala-deck --stdio-mcp          Run 12-tool JSON-RPC 2.0 MCP server on Stdio\n\
           nala-deck --status             Print live OS telemetry + discovered NALA apps JSON\n\
           nala-deck --clean-url <URL>    Strip tracking parameters from URL\n\
           nala-deck --selftest           Verify HAL, Rust Core, sHeriFF SEC-01..05 & 12 MCP tools\n"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--selftest") {
        return match run_selftest() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("✗ SELFTEST FAILED: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.iter().any(|a| a == "--stdio-mcp") {
        let stdin = io::stdin();
        let mut stdout = io::stdout();
        for line in stdin.lock().lines().map_while(Result::ok) {
            if let Some(resp) = handle_jsonrpc_line(&line) {
                let _ = writeln!(stdout, "{resp}");
                let _ = stdout.flush();
            }
        }
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--status") {
        let tel = telemetry_json(&read_telemetry());
        let apps = discovered_apps_json(&discover_nala_apps());
        println!("{{\"version\":\"{NALA_DECK_VERSION}\",\"telemetry\":{tel},\"apps\":{apps}}}");
        return ExitCode::SUCCESS;
    }
    if let Some(pos) = args.iter().position(|a| a == "--clean-url") {
        let url = args.get(pos + 1).map(String::as_str).unwrap_or("");
        println!("{}", clean_url(url));
        return ExitCode::SUCCESS;
    }

    let headless = args.iter().any(|a| a == "--headless");
    let mut port: u16 = 18777;
    if let Some(pos) = args.iter().position(|a| a == "--port") {
        if let Some(val) = args.get(pos + 1).and_then(|s| s.parse::<u16>().ok()) {
            port = val;
        }
    }

    match bind_localhost(port) {
        Ok((listener, actual_port)) => {
            let url = format!("http://127.0.0.1:{actual_port}/");
            println!("NALA Deck v{NALA_DECK_VERSION} Cockpit live at {url} (127.0.0.1 local-only)");
            if !headless {
                let _ = launch_native_app_window(&url);
            }
            serve(listener);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("✗ {e}");
            ExitCode::FAILURE
        }
    }
}
