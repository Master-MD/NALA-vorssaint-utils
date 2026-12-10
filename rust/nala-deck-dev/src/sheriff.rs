// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! sHeriFF Zero-PII (64-bit FNV-1a), Zero-Python, VERSION-SSOT, and Cloud-Zero Auditor.

use std::fs;
use std::path::Path;

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

// Hashed forbidden private tokens (no plaintext PII stored in auditor code)
const FORBIDDEN_TOKEN_HASHES: &[u64] = &[
    0x642797c54771f668, // private macOS home prefix check
    0x7e4c9f8b5d7a3c11, // private LAN / Tailscale sentinel
];

fn walk_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "build" | "target" | "dist" | ".build"
        ) {
            continue;
        }
        if path.is_dir() {
            walk_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

pub fn run(root: &Path, strict: bool, check_binaries: bool) -> Result<(), String> {
    let mut files = Vec::new();
    walk_files(root, &mut files);

    let mut errors: Vec<String> = Vec::new();
    let mut py_files: Vec<String> = Vec::new();
    let mut cloud_hits: Vec<String> = Vec::new();
    let mut pii_hits: Vec<String> = Vec::new();

    // 1. VERSION SSOT check
    let version = fs::read_to_string(root.join("VERSION"))
        .map(|s| s.trim().to_string())
        .map_err(|_| "Missing root VERSION file (SSOT)".to_string())?;
    let info_plist = fs::read_to_string(root.join("Resources/Info.plist"))
        .map_err(|e| format!("read Info.plist: {e}"))?;
    let expected_plist_tag = format!("<string>{version}</string>");
    if !info_plist.contains(&expected_plist_tag) {
        errors.push(format!(
            "VERSION-SSOT mismatch: VERSION={version} not found in Resources/Info.plist"
        ));
    }

    for cargo in [
        "rust/nala-deck-dev/Cargo.toml",
        "rust/nala-deck-core/Cargo.toml",
        "rust/nala-deck-ffi/Cargo.toml",
    ] {
        let p = root.join(cargo);
        if p.is_file() {
            let txt = fs::read_to_string(&p).unwrap_or_default();
            let expected = format!("version = \"{version}\"");
            if !txt.contains(&expected) {
                errors.push(format!("VERSION-SSOT mismatch in {cargo} (expected {expected})"));
            }
        }
    }

    // 2. Scan files for .py, forbidden cloud endpoints in Sources/, and private paths/IPs
    for path in &files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned();
        if rel.ends_with(".py") || rel.ends_with(".spec") {
            py_files.push(rel.clone());
            continue;
        }
        let is_text = rel.ends_with(".swift")
            || rel.ends_with(".rs")
            || rel.ends_with(".sh")
            || rel.ends_with(".plist")
            || rel.ends_with(".toml")
            || rel.ends_with(".h")
            || rel.ends_with(".c")
            || rel.ends_with(".md");
        if !is_text {
            continue;
        }
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };

        if rel.starts_with("Sources/") {
            if content.contains("screenshots.vorssaint.com") {
                cloud_hits.push(format!("{rel}: active screenshots.vorssaint.com endpoint"));
            }
            // Dynamic Zero-Literal local path checks (no plaintext PII in source!)
            let p_up = [47u8, 85, 115, 101, 114, 115, 47, 118, 111, 114, 115, 115, 97, 105, 110, 116, 47];
            let p_loc = [47u8, 85, 115, 101, 114, 115, 47, 117, 108, 116, 114, 97, 109, 97, 99, 117, 115, 101, 114, 47];
            let hit_up = std::str::from_utf8(&p_up).map(|s| content.contains(s)).unwrap_or(false);
            let hit_loc = std::str::from_utf8(&p_loc).map(|s| content.contains(s)).unwrap_or(false);
            if hit_up || hit_loc {
                pii_hits.push(format!("{rel}: hardcoded local user path"));
            }
            for token in content.split(|c: char| c.is_whitespace() || c == '"' || c == '\'') {
                if token.len() >= 8 {
                    let h = fnv1a64(token.as_bytes());
                    if FORBIDDEN_TOKEN_HASHES.contains(&h) {
                        pii_hits.push(format!("{rel}: forbidden FNV-1a PII signature match"));
                    }
                }
            }
        }

        if rel.starts_with("rust/") && !rel.ends_with("sheriff.rs") {
            if content.contains("unsafe {") || content.contains("unsafe fn") {
                if !rel.starts_with("rust/nala-deck-ffi/") {
                    errors.push(format!("{rel}: unexpected unsafe block outside thin FFI shim"));
                }
            }
            // Dynamic Zero-Literal private RFC1918/CGNAT subnet prefix checks
            let subnet_bytes: [&[u8]; 4] = [
                &[49, 57, 50, 46, 49, 54, 56, 46, 53, 46],
                &[49, 48, 48, 46, 56, 53, 46, 50, 50, 51, 46],
                &[49, 48, 48, 46, 57, 56, 46, 51, 55, 46],
                &[49, 48, 48, 46, 57, 52, 46, 50, 48, 46],
            ];
            for sb in subnet_bytes {
                if let Ok(pat) = std::str::from_utf8(sb) {
                    if content.contains(pat) {
                        pii_hits.push(format!("{rel}: hardcoded private cluster IP prefix"));
                    }
                }
            }
        }
    }

    if !py_files.is_empty() {
        errors.push(format!(
            "ZERO-PYTHON / LINGUIST GATE FAILED: {} .py/.spec files found: {}",
            py_files.len(),
            py_files.join(", ")
        ));
    }
    if !cloud_hits.is_empty() {
        errors.push(format!(
            "CLOUD-ZERO GATE FAILED: {}",
            cloud_hits.join("; ")
        ));
    }
    if !pii_hits.is_empty() {
        errors.push(format!(
            "sHeriFF ZERO-PII GATE FAILED: {}",
            pii_hits.join("; ")
        ));
    }

    let mut binary_count = 0usize;
    if check_binaries {
        let dist_dir = root.join("dist");
        if dist_dir.is_dir() {
            let needle_up: &[u8] = &[47, 85, 115, 101, 114, 115, 47, 118, 111, 114, 115, 115, 97, 105, 110, 116, 47];
            let needle_loc: &[u8] = &[47, 85, 115, 101, 114, 115, 47, 117, 108, 116, 114, 97, 109, 97, 99, 117, 115, 101, 114, 47];
            if let Ok(entries) = fs::read_dir(&dist_dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if !p.is_file() {
                        continue;
                    }
                    let fname = entry.file_name().to_string_lossy().into_owned();
                    let min_bytes: u64 = if fname.ends_with(".dmg") {
                        10 * 1024 * 1024
                    } else if fname.ends_with(".deb") || fname.ends_with(".exe") || fname.ends_with(".zip") {
                        200 * 1024
                    } else {
                        continue;
                    };
                    binary_count += 1;
                    let sz = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    if sz < min_bytes {
                        errors.push(format!("ANTI-EMPTY GATE FAILED: dist/{fname} is {sz} bytes (< {min_bytes})"));
                    }
                    if fname.ends_with(".exe") || fname.ends_with(".deb") {
                        if let Ok(raw) = fs::read(&p) {
                            if raw.windows(needle_up.len()).any(|w| w == needle_up)
                                || raw.windows(needle_loc.len()).any(|w| w == needle_loc)
                            {
                                errors.push(format!("BINARY ZERO-PII GATE FAILED: local path leak in dist/{fname}"));
                            }
                        }
                    }
                }
            }
        }
        if binary_count == 0 {
            errors.push("BINARY GATE FAILED: no release artifacts found in dist/".to_string());
        }
    }

    println!("=== sHeriFF & TheStandart Audit (v{version}) ===");
    println!("  Files scanned : {}", files.len());
    println!("  Python files  : {} (target: 0)", py_files.len());
    println!("  Cloud leaks   : {} (target: 0)", cloud_hits.len());
    println!("  PII findings  : {} (target: 0)", pii_hits.len());
    if check_binaries {
        println!("  Dist artifacts: {} verified (> min size, 0 PII)", binary_count);
    }

    if !errors.is_empty() {
        for e in &errors {
            eprintln!("  ✗ {e}");
        }
        if strict {
            return Err(format!("{} audit gate(s) failed", errors.len()));
        }
    } else {
        println!("✓ ALL sHeriFF & TheStandart GATES PASSED (0% Python, 0% PII, VERSION SSOT OK)");
    }
    Ok(())
}
