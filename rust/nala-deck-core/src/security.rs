// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! sHeriFF 5-Layer Security Guard (SEC-01..05) — 100% Pure Safe Rust, 0 Crates.

use crate::NALA_DECK_VERSION;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_BODY_BYTES: usize = 262_144; // 256 KiB cap (SEC-04)

/// SEC-01: Validates user-supplied URLs for safe local/web launching (blocks metadata SSRF & non-http schemes).
pub fn is_safe_open_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return false;
    }
    let after_scheme = if lower.starts_with("https://") {
        &lower[8..]
    } else {
        &lower[7..]
    };
    let host_port = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if host_port.is_empty() || host_port.contains('@') {
        return false;
    }
    let host = if host_port.starts_with('[') {
        host_port.trim_start_matches('[').split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    // Block cloud metadata SSRF endpoints
    if host == "169.254.169.254" || host == "metadata.google.internal" || host == "0.0.0.0" {
        return false;
    }
    true
}

/// SEC-02: HTML/SVG/Attribute injection escaper.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// SEC-03: Blocks `..` path traversal and shell metacharacters before launching local apps/paths.
pub fn validate_safe_local_path(raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty path".to_string());
    }
    if trimmed.contains('\0')
        || trimmed.contains("..")
        || trimmed.chars().any(|c| matches!(c, ';' | '&' | '|' | '`' | '$' | '\n' | '\r'))
    {
        return Err("blocked unsafe path characters".to_string());
    }
    if !Path::new(trimmed).exists() {
        return Err("target path does not exist".to_string());
    }
    Ok(())
}

/// SEC-04: Generates an ephemeral per-session hex CSRF token from process PID + monotonic/epoch time + FNV-1a.
pub fn generate_session_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let seed = format!("nala-deck-sec-{pid}-{nanos}-v{NALA_DECK_VERSION}");
    let h1 = crate::fnv1a64(seed.as_bytes());
    let h2 = crate::fnv1a64(format!("{h1:016x}:{nanos}").as_bytes());
    format!("{h1:016x}{h2:016x}")
}

/// Constant-time string comparison for X-NALA-Token verification.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// SEC-05: Standard sHeriFF HTTP Security Headers.
pub fn security_headers_block() -> String {
    format!(
        "X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: SAMEORIGIN\r\n\
         Referrer-Policy: no-referrer\r\n\
         Cache-Control: no-store\r\n\
         X-NALA-Version: {NALA_DECK_VERSION}\r\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheriff_blocks_ssrf_and_traversal_and_xss() {
        assert!(!is_safe_open_url("http://169.254.169.254/latest/meta-data"));
        assert!(!is_safe_open_url("file:///etc/passwd"));
        assert!(is_safe_open_url("http://127.0.0.1:11434/api/tags"));
        assert_eq!(
            escape_html("</style><script>alert(1)</script>"),
            "&lt;/style&gt;&lt;script&gt;alert(1)&lt;/script&gt;"
        );
        assert!(validate_safe_local_path("../etc/passwd").is_err());
        assert!(validate_safe_local_path("/tmp;rm -rf").is_err());
        let tok = generate_session_token();
        assert_eq!(tok.len(), 32);
        assert!(constant_time_eq(&tok, &tok));
        assert!(!constant_time_eq(&tok, "0000"));
    }
}
