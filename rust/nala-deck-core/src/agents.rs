// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Tri-OS NALA App Discovery & User-Local Config Parser (0 hardcoded IPs, 0 PII).

use crate::hal::config_dir;
use crate::json_escape;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DiscoveredApp {
    pub name: String,
    pub path: String,
    pub is_nala: bool,
}

#[derive(Debug, Clone)]
pub struct WebLauncher {
    pub name: String,
    pub url: String,
    pub category: String,
}

pub fn discover_nala_apps() -> Vec<DiscoveredApp> {
    #[cfg(target_os = "macos")]
    {
        return discover_apps_in(Path::new("/Applications"));
    }
    #[cfg(target_os = "linux")]
    {
        let mut apps = Vec::new();
        let mut seen = HashSet::new();
        let mut dirs = vec![
            PathBuf::from("/usr/bin"),
            PathBuf::from("/usr/local/bin"),
            PathBuf::from("/opt/nala"),
            PathBuf::from("/usr/share/applications"),
        ];
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(&home).join(".local/share/applications"));
            dirs.push(PathBuf::from(&home).join(".local/bin"));
        }
        for dir in dirs {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let fname = entry.file_name().to_string_lossy().into_owned();
                    let lower = fname.to_ascii_lowercase();
                    if lower.starts_with("nala") {
                        let stem = fname
                            .trim_end_matches(".desktop")
                            .trim_end_matches(".AppImage")
                            .to_string();
                        if seen.insert(stem.to_lowercase()) {
                            apps.push(DiscoveredApp {
                                name: stem,
                                path: path.to_string_lossy().into_owned(),
                                is_nala: true,
                            });
                        }
                    }
                }
            }
        }
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        return apps;
    }
    #[cfg(target_os = "windows")]
    {
        let mut apps = Vec::new();
        let mut seen = HashSet::new();
        let mut dirs = Vec::new();
        for var in ["ProgramFiles", "LOCALAPPDATA", "USERPROFILE"] {
            if let Ok(v) = std::env::var(var) {
                dirs.push(PathBuf::from(&v));
                dirs.push(PathBuf::from(&v).join("Programs"));
                dirs.push(PathBuf::from(&v).join("NALA"));
            }
        }
        for dir in dirs {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let fname = entry.file_name().to_string_lossy().into_owned();
                    let lower = fname.to_ascii_lowercase();
                    if lower.starts_with("nala") && (lower.ends_with(".exe") || path.is_dir()) {
                        let stem = fname.trim_end_matches(".exe").to_string();
                        if seen.insert(stem.to_lowercase()) {
                            apps.push(DiscoveredApp {
                                name: stem,
                                path: path.to_string_lossy().into_owned(),
                                is_nala: true,
                            });
                        }
                    }
                }
            }
        }
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        return apps;
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Vec::new()
    }
}

#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;

pub fn discover_apps_in(dir: &Path) -> Vec<DiscoveredApp> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return apps;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".app") {
            continue;
        }
        let stem = name.trim_end_matches(".app").to_string();
        let upper = stem.to_ascii_uppercase();
        let is_nala = upper.starts_with("NALA") || upper.contains("NALA-");
        if is_nala && seen.insert(stem.to_lowercase()) {
            apps.push(DiscoveredApp {
                name: stem,
                path: path.to_string_lossy().into_owned(),
                is_nala: true,
            });
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

pub fn discovered_apps_json(apps: &[DiscoveredApp]) -> String {
    let mut out = String::from("[");
    for (i, app) in apps.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":{},\"path\":{},\"is_nala\":{}}}",
            json_escape(&app.name),
            json_escape(&app.path),
            app.is_nala
        ));
    }
    out.push(']');
    out
}

pub fn load_or_init_launchers() -> Vec<WebLauncher> {
    let dir = config_dir();
    let file = dir.join("launchers.toml");
    if !file.is_file() {
        let _ = fs::create_dir_all(&dir);
        let template = "\
# NALA Deck Local-Only Quick-Open Bookmarks & Local LLM Endpoints
# This file stays strictly on your machine (never committed to Git).
# Format: name | url | category

Ollama Local API | http://127.0.0.1:11434/api/tags | Local LLM
NALA Local Dashboard | http://127.0.0.1:8090/ | NALA WebGUI
NALA Local RAG | http://127.0.0.1:18700/health | NALA RAG
";
        let _ = fs::write(&file, template);
    }
    let Ok(text) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, '|').map(|s| s.trim()).collect();
        if parts.len() >= 2 && !parts[0].is_empty() && !parts[1].is_empty() {
            let category = if parts.len() >= 3 && !parts[2].is_empty() {
                parts[2]
            } else {
                "WebGUI"
            };
            out.push(WebLauncher {
                name: parts[0].to_string(),
                url: parts[1].to_string(),
                category: category.to_string(),
            });
        }
    }
    out
}

pub fn launchers_json(items: &[WebLauncher]) -> String {
    let mut out = String::from("[");
    for (i, w) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":{},\"url\":{},\"category\":{}}}",
            json_escape(&w.name),
            json_escape(&w.url),
            json_escape(&w.category)
        ));
    }
    out.push(']');
    out
}
