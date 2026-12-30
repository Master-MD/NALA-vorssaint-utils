// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Pure Safe Rust Localhost-Only (127.0.0.1) HTTP Server for the Tri-OS Desktop Cockpit.
//! Enforces sHeriFF SEC-01..05 (413 body cap, X-NALA-Token CSRF check, strict security headers).

use crate::agents::{discover_nala_apps, discovered_apps_json, launchers_json, load_or_init_launchers};
use crate::cockpit_ui::render_cockpit_html;
use crate::dream::{
    compile_ide_prompt, create_ncsp_snapshot, proposals_json, run_local_council_probe,
};
use crate::hal::{
    audio_state_json, audio_status_and_mic_mute, list_listening_ports, open_target, ports_json,
    read_telemetry, telemetry_json, tri_os_capabilities_json,
};
use crate::mcp_tools::{extract_json_str, handle_jsonrpc_line};
use crate::security::{
    MAX_BODY_BYTES, constant_time_eq, generate_session_token, is_allowed_localhost_host,
    security_headers_block,
};
use crate::url_clean::clean_url;
use crate::{NALA_DECK_VERSION, json_escape};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const MAX_HEADERS: usize = 64;
const MAX_HEADER_BYTES: usize = 16_384;

pub fn bind_localhost(preferred_port: u16) -> Result<(TcpListener, u16), String> {
    if let Ok(l) = TcpListener::bind(("127.0.0.1", preferred_port)) {
        return Ok((l, preferred_port));
    }
    let l = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|e| format!("failed to bind 127.0.0.1: {e}"))?;
    let port = l
        .local_addr()
        .map_err(|e| format!("local_addr: {e}"))?
        .port();
    Ok((l, port))
}

pub fn serve(listener: TcpListener) {
    let token = generate_session_token();
    for stream in listener.incoming().flatten() {
        let tok = token.clone();
        std::thread::spawn(move || {
            handle_connection(stream, &tok);
        });
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) {
    let sec_headers = security_headers_block();
    let header = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         {sec_headers}\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn handle_connection(mut stream: TcpStream, session_token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let Ok(cloned) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(cloned);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        write_response(&mut stream, "400 Bad Request", "text/plain", b"Bad Request");
        return;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or(parts[1]);

    let mut content_length: usize = 0;
    let mut req_token = String::new();
    let mut req_host = String::new();
    let mut header_count = 0usize;
    let mut header_bytes = 0usize;
    loop {
        let mut hline = String::new();
        let read_n = reader.read_line(&mut hline).unwrap_or(0);
        if read_n == 0 {
            break;
        }
        header_count += 1;
        header_bytes += read_n;
        if header_count > MAX_HEADERS || header_bytes > MAX_HEADER_BYTES {
            write_response(
                &mut stream,
                "431 Request Header Fields Too Large",
                "application/json; charset=utf-8",
                b"{\"error\":\"HTTP 431 Header limit exceeded\"}",
            );
            return;
        }
        let trimmed = hline.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("x-nala-token") {
                req_token = v.trim().to_string();
            } else if k.eq_ignore_ascii_case("host") {
                req_host = v.trim().to_string();
            }
        }
    }

    if !req_host.is_empty() && !is_allowed_localhost_host(&req_host) {
        write_response(
            &mut stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            b"{\"error\":\"Blocked non-localhost Host header (DNS-Rebinding guard)\"}",
        );
        return;
    }

    if content_length > MAX_BODY_BYTES {
        write_response(
            &mut stream,
            "413 Payload Too Large",
            "application/json; charset=utf-8",
            b"{\"error\":\"HTTP 413 Payload exceeds 256 KiB limit\"}",
        );
        return;
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 && reader.read_exact(&mut body).is_err() {
        write_response(&mut stream, "400 Bad Request", "text/plain", b"Incomplete body");
        return;
    }
    let body_str = String::from_utf8_lossy(&body).into_owned();

    if method == "POST" && path.starts_with("/api/") && !constant_time_eq(&req_token, session_token)
    {
        write_response(
            &mut stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            b"{\"error\":\"Missing or invalid X-NALA-Token\"}",
        );
        return;
    }

    match (method, path) {
        ("GET", "/") => {
            let html = render_cockpit_html(session_token);
            write_response(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes());
        }
        ("GET", "/api/health") => {
            let j = format!(
                "{{\"ok\":true,\"name\":\"NALA Deck\",\"version\":\"{NALA_DECK_VERSION}\",\"os\":{},\"arch\":{},\"python_percent\":0.0}}",
                json_escape(std::env::consts::OS),
                json_escape(std::env::consts::ARCH)
            );
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/telemetry") => {
            let j = telemetry_json(&read_telemetry());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/capabilities") => {
            let j = tri_os_capabilities_json();
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/ports") => {
            let j = ports_json(&list_listening_ports());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/audio") => {
            let j = audio_state_json(&audio_status_and_mic_mute(false));
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/audio/mic-toggle") => {
            let j = audio_state_json(&audio_status_and_mic_mute(true));
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/apps") => {
            let apps = discovered_apps_json(&discover_nala_apps());
            let launchers = launchers_json(&load_or_init_launchers());
            let j = format!("{{\"apps\":{apps},\"launchers\":{launchers}}}");
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/clean-url") => {
            let u = extract_json_str(&body_str, "url").unwrap_or_default();
            let j = format!("{{\"cleaned\":{}}}", json_escape(&clean_url(&u)));
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/open") => {
            let target = extract_json_str(&body_str, "target").unwrap_or_default();
            let j = match open_target(&target) {
                Ok(()) => "{\"ok\":true}".to_string(),
                Err(e) => format!("{{\"ok\":false,\"error\":{}}}", json_escape(&e)),
            };
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/dream/proposals") => {
            let j = proposals_json();
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("GET", "/api/dream/council-probe") => {
            let j = run_local_council_probe(None);
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/dream/apply") => {
            let pid = extract_json_str(&body_str, "proposal_id")
                .unwrap_or_else(|| "DECK-RSI-01".to_string());
            let j = match create_ncsp_snapshot(&pid) {
                Ok(s) => s,
                Err(e) => format!("{{\"ok\":false,\"error\":{}}}", json_escape(&e)),
            };
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/dream/compile-prompt") => {
            let tool = extract_json_str(&body_str, "tool").unwrap_or_else(|| "Antigravity".to_string());
            let pid = extract_json_str(&body_str, "proposal_id")
                .unwrap_or_else(|| "DECK-RSI-01".to_string());
            let j = format!("{{\"prompt\":{}}}", json_escape(&compile_ide_prompt(&tool, &pid)));
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        ("POST", "/api/mcp") => {
            let j = handle_jsonrpc_line(&body_str)
                .unwrap_or_else(|| "{\"jsonrpc\":\"2.0\",\"id\":null,\"result\":{}}".to_string());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", j.as_bytes());
        }
        _ => write_response(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            b"{\"error\":\"Not found\"}",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cockpit_html_has_no_cdn_and_contains_token() {
        let html = render_cockpit_html("abc123token");
        assert!(html.contains("abc123token"));
        assert!(!html.contains("cdn."));
        assert!(html.contains("Wollen Sie wirklich?"));
        assert!(security_headers_block().contains("Content-Security-Policy:"));
        assert!(is_allowed_localhost_host("127.0.0.1:18745"));
        assert!(!is_allowed_localhost_host("attacker.example:18745"));
    }
}
