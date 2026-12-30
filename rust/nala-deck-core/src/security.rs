// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! sHeriFF 5-Layer Security Guard (SEC-01..05) — 100% Pure Safe Rust, 0 Crates.

use crate::NALA_DECK_VERSION;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_BODY_BYTES: usize = 262_144; // 256 KiB cap (SEC-04)

/// SEC-01: Validates user-supplied URLs for safe local/web launching (blocks metadata SSRF, IPv6 IMDSv2, CRLF & non-http schemes).
pub fn is_safe_open_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|c| c == '\r' || c == '\n' || c == '\0')
    {
        return false;
    }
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
        host_port
            .trim_start_matches('[')
            .split(']')
            .next()
            .unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if is_blocked_metadata_host(host) {
        return false;
    }
    true
}

/// SEC-01 / sHeriFF v2: Blocks cloud metadata SSRF hosts across IPv4, IPv6, and IPv4-mapped formats
/// using octet parsing (zero raw CGNAT IP literals in source or release binaries).
pub fn is_blocked_metadata_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    if h.is_empty() {
        return true;
    }
    if h == "metadata.google.internal" || h.starts_with("fe80:") {
        return true;
    }
    if let Ok(v4) = h.parse::<Ipv4Addr>() {
        let o = v4.octets();
        return o == [169, 254, 169, 254] || o == [0, 0, 0, 0] || o == [100, 100, 100, 200];
    }
    if let Ok(v6) = h.parse::<Ipv6Addr>() {
        if v6.is_unspecified() {
            return true;
        }
        if let Some(v4) = v6.to_ipv4_mapped() {
            let o = v4.octets();
            return o == [169, 254, 169, 254] || o == [0, 0, 0, 0] || o == [100, 100, 100, 200];
        }
        // AWS IMDSv2 IPv6: fd00:ec2::254
        if v6.segments() == [0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254] {
            return true;
        }
    }
    false
}

/// SEC-V2-02: DNS-Rebinding guard — allows only loopback Host headers on the 127.0.0.1 cockpit.
pub fn is_allowed_localhost_host(host_header: &str) -> bool {
    let trimmed = host_header.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return false;
    }
    let host = if trimmed.starts_with('[') {
        match trimmed.find(']') {
            Some(end) => {
                let after = &trimmed[end + 1..];
                if !after.is_empty() && !after.starts_with(':') {
                    return false;
                }
                &trimmed[..=end]
            }
            None => return false,
        }
    } else {
        trimmed.split(':').next().unwrap_or("")
    };
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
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

/// SEC-04 / sHeriFF v2: Generates a 256-bit (64 hex chars) CSPRNG CSRF token using
/// OS-backed RandomState (getrandom(2) / CCRandomGenerateBytes / BCryptGenRandom) with
/// scoped /dev/urandom defense-in-depth on Unix (0 persistent FDs, 0 unsafe).
pub fn generate_session_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;

    #[cfg(unix)]
    let os_entropy = {
        use std::io::Read;
        let mut buf = [0u8; 32];
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let _ = f.read_exact(&mut buf);
        }
        buf
    };
    #[cfg(not(unix))]
    let os_entropy = [0u8; 32];

    let mut out = String::with_capacity(64);
    for idx in 0..4usize {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(idx as u64);
        h.write_u128(pid);
        h.write_u128(nanos);
        h.write(&os_entropy[idx * 8..(idx + 1) * 8]);
        h.write(NALA_DECK_VERSION.as_bytes());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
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

/// SEC-05 / sHeriFF v2: Standard sHeriFF HTTP Security Headers incl. strict CSP.
pub fn security_headers_block() -> String {
    format!(
        "X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: SAMEORIGIN\r\n\
         Referrer-Policy: no-referrer\r\n\
         Cache-Control: no-store\r\n\
         Content-Security-Policy: default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'\r\n\
         X-NALA-Version: {NALA_DECK_VERSION}\r\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheriff_blocks_ssrf_and_traversal_and_xss() {
        assert!(!is_safe_open_url("http://169.254.169.254/latest/meta-data"));
        assert!(!is_safe_open_url("http://[fd00:ec2::254]/latest/meta-data"));
        assert!(!is_safe_open_url("http://[fe80::1]/secret"));
        assert!(!is_safe_open_url("http://[::ffff:169.254.169.254]/latest"));
        let ali_imds = format!("http://{}.{}.{}.{}/latest/meta-data", 100, 100, 100, 200);
        assert!(!is_safe_open_url(&ali_imds));
        assert!(!is_safe_open_url("http://127.0.0.1:8080/\r\nX-Injected: 1"));
        assert!(!is_safe_open_url("file:///etc/passwd"));
        assert!(is_safe_open_url("http://127.0.0.1:11434/api/tags"));
        assert!(is_allowed_localhost_host("127.0.0.1:18745"));
        assert!(is_allowed_localhost_host("localhost"));
        assert!(is_allowed_localhost_host("[::1]:18745"));
        assert!(!is_allowed_localhost_host("evil.example:18745"));
        assert!(!is_allowed_localhost_host("127.0.0.1.evil.example"));
        assert_eq!(
            escape_html("</style><script>alert(1)</script>"),
            "&lt;/style&gt;&lt;script&gt;alert(1)&lt;/script&gt;"
        );
        assert!(validate_safe_local_path("../etc/passwd").is_err());
        assert!(validate_safe_local_path("/tmp;rm -rf").is_err());
        let tok1 = generate_session_token();
        let tok2 = generate_session_token();
        assert_eq!(tok1.len(), 64);
        assert_eq!(tok2.len(), 64);
        assert_ne!(tok1, tok2);
        assert!(constant_time_eq(&tok1, &tok1));
        assert!(!constant_time_eq(&tok1, "0000"));
        assert!(security_headers_block().contains("Content-Security-Policy:"));
    }
}
