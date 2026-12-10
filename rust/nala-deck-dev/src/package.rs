// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Pure Safe Rust Debian `.deb` archive builder (standard 60-byte Unix `ar` format, 0 crates, 0% Python).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDirGuard(PathBuf);
impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn push_ar_member(archive: &mut Vec<u8>, name: &str, data: &[u8]) -> Result<(), String> {
    if name.len() > 16 {
        return Err(format!("ar member name too long: {name}"));
    }
    let header = format!(
        "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
        name,
        0,
        0,
        0,
        100644,
        data.len()
    );
    if header.len() != 60 {
        return Err(format!("invalid ar header len: {}", header.len()));
    }
    archive.extend_from_slice(header.as_bytes());
    archive.extend_from_slice(data);
    if data.len() % 2 == 1 {
        archive.push(b'\n');
    }
    Ok(())
}

fn run_clean_tar_gz(src_dir: &Path, out_tgz: &Path, entries: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new("/usr/bin/tar");
    cmd.env("COPYFILE_DISABLE", "1")
        .env("LC_ALL", "C")
        .current_dir(src_dir);
    // macOS bsdtar supports --no-xattrs / --no-mac-metadata; fall back cleanly if needed
    cmd.arg("--no-mac-metadata")
        .arg("--no-xattrs")
        .arg("--numeric-owner")
        .arg("--uid=0")
        .arg("--gid=0")
        .arg("-czf")
        .arg(out_tgz);
    for e in entries {
        cmd.arg(e);
    }
    let out = cmd.output().map_err(|e| format!("spawn tar: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    // Retry without macOS-specific flags on non-Apple tar
    let mut fallback = Command::new("/usr/bin/tar");
    fallback
        .env("COPYFILE_DISABLE", "1")
        .env("LC_ALL", "C")
        .current_dir(src_dir)
        .arg("-czf")
        .arg(out_tgz);
    for e in entries {
        fallback.arg(e);
    }
    let status = fallback.status().map_err(|e| format!("spawn fallback tar: {e}"))?;
    if !status.success() {
        return Err("tar -czf failed while building .deb payload".to_string());
    }
    Ok(())
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)
        .map_err(|e| format!("metadata {}: {e}", path.display()))?
        .permissions();
    perms.set_mode(mode);
    fs::set_permissions(path, perms).map_err(|e| format!("chmod {}: {e}", path.display()))
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> Result<(), String> {
    Ok(())
}

pub fn pack_deb(root: &Path, args: &[String]) -> Result<(), String> {
    let mut arch = String::new();
    let mut bin_path = PathBuf::new();
    let mut mcp_path = PathBuf::new();
    let mut icon_path = root.join("Resources/Brand/AppIcon-Default.png");
    let mut out_path = PathBuf::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--arch" if i + 1 < args.len() => {
                arch = args[i + 1].clone();
                i += 2;
            }
            "--bin" if i + 1 < args.len() => {
                bin_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--mcp" if i + 1 < args.len() => {
                mcp_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--icon" if i + 1 < args.len() => {
                icon_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            other => return Err(format!("unknown pack-deb option: {other}")),
        }
    }

    if !matches!(arch.as_str(), "amd64" | "arm64") {
        return Err("pack-deb requires --arch amd64 or --arch arm64".to_string());
    }
    if !bin_path.is_file() || !mcp_path.is_file() {
        return Err("pack-deb --bin and --mcp must point to compiled binaries".to_string());
    }
    if out_path.as_os_str().is_empty() {
        return Err("pack-deb requires --out <path.deb>".to_string());
    }

    let version = fs::read_to_string(root.join("VERSION"))
        .map(|s| s.trim().to_string())
        .map_err(|_| "missing VERSION file".to_string())?;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = TempDirGuard(std::env::temp_dir().join(format!("nala-deck-deb-{stamp}")));
    let data_root = tmp.0.join("data");
    let ctrl_root = tmp.0.join("control");
    fs::create_dir_all(data_root.join("usr/bin")).map_err(|e| e.to_string())?;
    fs::create_dir_all(data_root.join("usr/share/applications")).map_err(|e| e.to_string())?;
    fs::create_dir_all(data_root.join("usr/share/icons/hicolor/256x256/apps"))
        .map_err(|e| e.to_string())?;
    fs::create_dir_all(data_root.join("usr/share/doc/nala-deck")).map_err(|e| e.to_string())?;
    fs::create_dir_all(&ctrl_root).map_err(|e| e.to_string())?;

    let dst_bin = data_root.join("usr/bin/nala-deck");
    let dst_mcp = data_root.join("usr/bin/nala-deck-mcp");
    fs::copy(&bin_path, &dst_bin).map_err(|e| format!("copy bin: {e}"))?;
    fs::copy(&mcp_path, &dst_mcp).map_err(|e| format!("copy mcp: {e}"))?;
    set_mode(&dst_bin, 0o755)?;
    set_mode(&dst_mcp, 0o755)?;

    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=NALA Deck\n\
         Comment=Zero-Python Pure Safe Rust System Monitor, Quick-Open, sHeriFF & MCP Toolkit\n\
         Exec=/usr/bin/nala-deck\n\
         Icon=nala-deck\n\
         Terminal=false\n\
         Categories=Utility;System;Development;\n\
         StartupNotify=true\n\
         X-NALA-Version={version}\n"
    );
    let desktop_file = data_root.join("usr/share/applications/nala-deck.desktop");
    fs::write(&desktop_file, desktop).map_err(|e| e.to_string())?;
    set_mode(&desktop_file, 0o644)?;

    if icon_path.is_file() {
        let dst_icon = data_root.join("usr/share/icons/hicolor/256x256/apps/nala-deck.png");
        fs::copy(&icon_path, &dst_icon).map_err(|e| format!("copy icon: {e}"))?;
        set_mode(&dst_icon, 0o644)?;
    }

    let doc_copy = data_root.join("usr/share/doc/nala-deck/copyright");
    let lic_txt = fs::read_to_string(root.join("LICENSE"))
        .unwrap_or_else(|_| "GPL-3.0-or-later\n".to_string());
    fs::write(&doc_copy, lic_txt).map_err(|e| e.to_string())?;
    set_mode(&doc_copy, 0o644)?;

    let installed_bytes = fs::metadata(&dst_bin).map(|m| m.len()).unwrap_or(0)
        + fs::metadata(&dst_mcp).map(|m| m.len()).unwrap_or(0)
        + 1024;
    let installed_kb = (installed_bytes / 1024).max(1);

    let control_txt = format!(
        "Package: nala-deck\n\
         Version: {version}\n\
         Section: utils\n\
         Priority: optional\n\
         Architecture: {arch}\n\
         Installed-Size: {installed_kb}\n\
         Maintainer: NALA / NoFoCuS Digital Works <noreply@nala.local>\n\
         Homepage: https://github.com/Master-MD/NALA-vorssaint-utils\n\
         Description: NALA Deck Zero-Python Pure Safe Rust Toolkit & Desktop Cockpit\n \
         Native static-musl Linux edition with OS/HW HAL, listening port inspector,\n \
         O(N) URL privacy sanitizer, NALA Quick-Open, 12-tool MCP server, and\n \
         2-Click Dream/REA/RSI Cockpit (0% Python, 0% Node/Electron).\n"
    );
    let ctrl_file = ctrl_root.join("control");
    fs::write(&ctrl_file, control_txt).map_err(|e| e.to_string())?;
    set_mode(&ctrl_file, 0o644)?;

    let control_tgz = tmp.0.join("control.tar.gz");
    let data_tgz = tmp.0.join("data.tar.gz");
    run_clean_tar_gz(&ctrl_root, &control_tgz, &["./control"])?;
    run_clean_tar_gz(&data_root, &data_tgz, &["./usr"])?;

    let ctrl_bytes = fs::read(&control_tgz).map_err(|e| e.to_string())?;
    let data_bytes = fs::read(&data_tgz).map_err(|e| e.to_string())?;

    let mut deb = Vec::with_capacity(64 + ctrl_bytes.len() + data_bytes.len());
    deb.extend_from_slice(b"!<arch>\n");
    push_ar_member(&mut deb, "debian-binary", b"2.0\n")?;
    push_ar_member(&mut deb, "control.tar.gz", &ctrl_bytes)?;
    push_ar_member(&mut deb, "data.tar.gz", &data_bytes)?;

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, &deb).map_err(|e| format!("write deb {}: {e}", out_path.display()))?;
    println!(
        "✓ Packed {} ({} KB, arch={arch}, 0% Python)",
        out_path.display(),
        deb.len() / 1024
    );
    Ok(())
}
