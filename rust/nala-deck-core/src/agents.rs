// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Local NALA App Discovery & User-Local Cluster Config Parser (0 hardcoded IPs, 0 PII).

use crate::json_escape;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DiscoveredApp {
    pub name: String,
    pub path: String,
    pub is_nala: bool,
}

/// Discovers installed NALA*.app bundles under `/Applications` without shelling out.
pub fn discover_nala_apps() -> Vec<DiscoveredApp> {
    discover_apps_in(Path::new("/Applications"))
}

pub fn discover_apps_in(dir: &Path) -> Vec<DiscoveredApp> {
    let mut apps = Vec::new();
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
        if is_nala {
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
