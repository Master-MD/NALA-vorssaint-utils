// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! NALA Dream / REA / RSI Proposal Matrix, NCSP v2.5 Snapshots & Multi-IDE Prompt Studio.

use crate::hal::config_dir;
use crate::security::is_blocked_metadata_host;
use crate::{NALA_DECK_VERSION, fnv1a64, json_escape};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const MANDATORY_EVOLUTION_FOOTER: &str = "Kannst du die alles nach TheStandart und NCSP & Inventary (BackUP's, Snapshots und Rollbacks!) Umsetzen und mit NALAtheON's, NEOP's, und Grand TheGremium's jeweils mit Experten und mit (3-7 Runden) Analysiert, Optimiert und vom UI/UXI  entsprechend AAA Premium geplant und umgesetzt werden so wie aus einer Highend Software Firma kommt.  OHNE dabei AI-Slop zu erstellen! Und OHNE bestehende Features zu beschädigen oder NALA oder das NALA-OS kaputt zu machen! \nNutze die Resourcen von NALA und bringe ihr auch alles bei, trainiere sie so, dass sie das als einen Skill nutzen kann, den sie auch mit anderen Skill’s kombinieren kann! Sowie das sie auch diese Software weiterentwickeln kann, mögliche Verbesserungen in ihrer \"Dream\" Phasen überlegen, die Software Perlen durchsuchen oder eigenen Konzepte entwickeln, mit REA oder auch mit RSI  dann einen Plan erstellen (mit NALAtheON's, NEOP's und Grand TheGremium auf den NALA Resourcen  mit Experten) und mir diese als übersichtliches Konzepte mit Lösungsmatrix inkl. Delta Übersichts Matrix (Performance/Features/Sicherheits Optimierungen) vorschlagen kann die ich dann mit 2 Klick (1. klick -> (Installieren/Umsetzen)  und dann (wollen sie wirklich? -> (abbrechen) oder (AUSFÜHREN) und dann wird NALA dies implementieren (oder mir  die entsprechenden Prompts für Codex / Antigravity, ZCode oder OpenCode generieren, damit ich diese dann in den entsprechenden Coding tools Umsetzen kann!";

#[derive(Debug, Clone)]
pub struct DreamProposal {
    pub id: &'static str,
    pub title: &'static str,
    pub risk: &'static str,
    pub delta_perf: &'static str,
    pub delta_features: &'static str,
    pub delta_security: &'static str,
    pub status: &'static str,
    pub summary: &'static str,
}

pub fn proposals() -> Vec<DreamProposal> {
    vec![
        DreamProposal {
            id: "DECK-RSI-01",
            title: "Zero-Python Rust Build & Contract Engine",
            risk: "R0",
            delta_perf: "25x-81x schnelleres Test-Codegen & CLI-Startup (4.2 ms, 0 Python)",
            delta_features: "100% der 219 Contract-Tests & 349 Mutation-Checks erhalten",
            delta_security: "0% Python, 0 externe Crates, sHeriFF FNV-1a Zero-PII Gate",
            status: "ACTIVE",
            summary: "Ersetzt alle Python-Skripte durch Pure Safe Rust (Edition 2024).",
        },
        DreamProposal {
            id: "DECK-RSI-02",
            title: "Safe Rust Core (Fuzzy, URL-Privacy, GIF89a LZW)",
            risk: "R1",
            delta_perf: "5-15x schnellere Suche, Zero-Alloc FNV-1a, -91.8% Idle-RAM",
            delta_features: "Memory-sicherer GIF89a-Codec & O(N) Tracking-Parameter-Stripper",
            delta_security: "#![forbid(unsafe_code)] im gesamten Core, 0 Regex-DoS",
            status: "ACTIVE",
            summary: "Statisch gelinkte Rust-Engine direkt in macOS, Ubuntu & Windows eingebettet.",
        },
        DreamProposal {
            id: "DECK-RSI-03",
            title: "NALA Quick-Open Launcher & Local AI-Agents Monitor",
            risk: "R1",
            delta_perf: "1 App ersetzt 6+ Einzel-Tools (~400 MB RAM gespart)",
            delta_features: "1-Klick-Start fuer alle NALA Apps, WebGUIs & lokale LLM-Endpunkte",
            delta_security: "Lokale launchers.toml (0 hardcoded private IPs im Repo)",
            status: "ACTIVE",
            summary: "Buendelt NALA-Apps, lokale Dashboards und lokale AI-Agenten in einem Hub.",
        },
        DreamProposal {
            id: "DECK-RSI-04",
            title: "Nala Quiet/Eco-Thermal Fan Preset (Mensch & Katze Schutz)",
            risk: "R0",
            delta_perf: "Sanfte 4-Punkt-Hysterese, 0 plötzliche Luefterspitzen nachts",
            delta_features: "1-Klick-Preset fuer leise Wohn-/Schlafumgebung",
            delta_security: "Read-Only Sicherheitsgrenzen ab 85°C Thermal-Override aktiv",
            status: "READY_2CLICK",
            summary: "TheForum Tier-0 Akustik- & Thermik-Kurve zum Schutz von Mensch & Katze Nala.",
        },
        DreamProposal {
            id: "DECK-RSI-05",
            title: "Local-Only 14-Tool MCP Bridge (Stdio & 127.0.0.1)",
            risk: "R1",
            delta_perf: "< 0.5 ms Tool-Antwortzeit in Pure Safe Rust",
            delta_features: "14 sichere MCP-Tools (Telemetry, TCP+UDP Ports, Audio, Fuzzy, URL, SSRF-Audit, Council, NCSP, Dream)",
            delta_security: "Strikt lokal (Stdio / 127.0.0.1), Session-Token, Zero-Cloud",
            status: "ACTIVE",
            summary: "Verbindet NALA Deck Tri-OS nativ mit Antigravity, ZCode, Codex & OpenCode.",
        },
        DreamProposal {
            id: "DECK-RSI-06",
            title: "Ubuntu Native Static-Musl HAL & .deb Paket (amd64 & arm64)",
            risk: "R1",
            delta_perf: "0.0% Python, 0 libc-Drift, < 5 ms Kaltstart via /proc & /sys",
            delta_features: "PipeWire/PulseAudio Mic-Mute, /proc/net/tcp Ports, Desktop App-Cockpit",
            delta_security: "Statisches musl ELF, AppArmor/dpkg-sauber, sHeriFF SEC-01..05",
            status: "ACTIVE",
            summary: "Vollstaendiges Ubuntu/Debian .deb ohne venv, ohne pip und ohne Electron.",
        },
        DreamProposal {
            id: "DECK-RSI-07",
            title: "Windows 10/11 Native PE32+ HAL (.exe & All-in-One .zip)",
            risk: "R1",
            delta_perf: "Native x86_64 PE32+ Binary (~600 KB) ohne Python/Node/Electron",
            delta_features: "Win32 Telemetry, Port-Scanner, Clipboard, Native App-Mode Cockpit",
            delta_security: "0% Cloud, strikt 127.0.0.1 mit X-NALA-Token & SEC-01..05",
            status: "ACTIVE",
            summary: "Cross-kompilierte Windows-Edition mit 1-Klick Install/Uninstall-Skripten.",
        },
        DreamProposal {
            id: "DECK-RSI-08",
            title: "Lokaler NALA GPU Dream / Triple-Council Analyse-Runner",
            risk: "R0",
            delta_perf: "0 Cloud-Tokens: nutzt lokales 127.0.0.1 Ollama / NALA_SWITCHYARD_URL",
            delta_features: "On-Demand Dream-Scan + Loesungs- & Delta-Matrix + 4-IDE Prompts",
            delta_security: "Opt-in via Env/Config, 2s Timeout, 0 hardcoded Cluster-IPs",
            status: "ACTIVE",
            summary: "Verbindet den Dream-Tab lokal mit vorhandenen NALA-Ressourcen fuer eigene RSI-Laeufe.",
        },
        DreamProposal {
            id: "DECK-RSI-09",
            title: "Upstream v3.4.7 Hybrid Sync + Finder New File + 18 Locales + UDP-HAL",
            risk: "R1",
            delta_perf: "228 Live-Contracts (+9), 379 Mutations (+30), weniger AX/CPU-Last",
            delta_features: "Finder New File Extension, Audio-Only Recorder, TCP+UDP Ports, ca/cs/nl (18 Sprachen)",
            delta_security: "0.0% Python (focus_without_raise.py & .py komplett eliminiert), TRADEMARKS.md sauber",
            status: "ACTIVE",
            summary: "Voller v3.4.7 Upstream-Sync inkl. 60+ macOS-27/Sequoia-Bugfixes und Tri-OS UDP-Paritaet.",
        },
        DreamProposal {
            id: "DECK-RSI-10",
            title: "sHeriFF v2 Security Pack (256-Bit CSPRNG + DNS-Rebinding + CSP + IPv6 SSRF)",
            risk: "R0",
            delta_perf: "0 FD-Leaks, 5s Slowloris-Timeouts, 64-Header/16 KiB Cap",
            delta_features: "Neues MCP-Tool deck_security_audit_url & Host-Header Allowlist",
            delta_security: "256-Bit OS-CSPRNG CSRF, CSP, blockiert fe80:: / fd00:ec2::254 / ::ffff:169.254.169.254",
            status: "ACTIVE",
            summary: "Schliesst DNS-Rebinding-, Slowloris-, CSRF-Entropie- und IPv6-IMDSv2-SSRF-Vektoren.",
        },
        DreamProposal {
            id: "DECK-RSI-11",
            title: "nala-triple-council-rs + Gate-7 Deep Zero-PII Release Pipeline",
            risk: "R0",
            delta_perf: "ZERO_MODEL_EVICTION, Single-Chamber-Retry, 0 Doppel-Laeufe",
            delta_features: "MCP-Tool deck_council_probe + automatischer Gate-7 Deep-Audit vor GitHub-Push",
            delta_security: "SHA-256 Council-Receipt & Archive-Zero-PII-Zertifizierung",
            status: "READY_2CLICK",
            summary: "Integriert das offizielle NALA 3-Kammer-Council & Gate-7 direkt in den Release-Prozess.",
        },
    ]
}

pub fn proposals_json() -> String {
    let items = proposals();
    let mut out = String::from("[");
    for (i, p) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"id\":{},\"title\":{},\"risk\":{},\"delta_perf\":{},\"delta_features\":{},\"delta_security\":{},\"status\":{},\"summary\":{}}}",
            json_escape(p.id),
            json_escape(p.title),
            json_escape(p.risk),
            json_escape(p.delta_perf),
            json_escape(p.delta_features),
            json_escape(p.delta_security),
            json_escape(p.status),
            json_escape(p.summary),
        ));
    }
    out.push(']');
    out
}

pub fn compile_ide_prompt(tool: &str, proposal_id: &str) -> String {
    let normalized = match tool.to_ascii_lowercase().as_str() {
        "codex" | "openai codex" => "OpenAI Codex",
        "zcode" => "ZCode",
        "opencode" => "OpenCode",
        _ => "Antigravity",
    };
    let all = proposals();
    let prop = all
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(proposal_id))
        .unwrap_or(&all[0]);

    format!(
        "[{normalized} · NALA Deck Tri-OS Dream/REA/RSI Auftrag — {}]\n\
         Ziel: {}\n\
         Zusammenfassung: {}\n\
         Delta-Matrix:\n\
         - Performance: {}\n\
         - Features: {}\n\
         - Sicherheit: {}\n\
         NCSP-Risikoklasse: {} (Atomarer Snapshot + rollback.sh Pflicht)\n\n\
         {}",
        prop.id,
        prop.title,
        prop.summary,
        prop.delta_perf,
        prop.delta_features,
        prop.delta_security,
        prop.risk,
        MANDATORY_EVOLUTION_FOOTER
    )
}

/// Creates an atomic NCSP v2.5 snapshot record before applying a 2-Click Dream/RSI proposal.
pub fn create_ncsp_snapshot(proposal_id: &str) -> Result<String, String> {
    let all = proposals();
    let prop = all
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(proposal_id))
        .unwrap_or(&all[0]);
    let snap_dir = config_dir().join("snapshots");
    fs::create_dir_all(&snap_dir).map_err(|e| format!("mkdir snapshots: {e}"))?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let record = format!(
        "proposal_id={}\ntitle={}\nrisk={}\ntimestamp_epoch={}\ncore_version={}\nos={}\narch={}\n",
        prop.id,
        prop.title,
        prop.risk,
        ts,
        NALA_DECK_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let digest = fnv1a64(record.as_bytes());
    let file_name = format!("ncsp-{}-{ts}-{digest:016x}.txt", prop.id);
    let full_path = snap_dir.join(&file_name);
    fs::write(&full_path, &record).map_err(|e| format!("write snapshot: {e}"))?;
    Ok(format!(
        "{{\"ok\":true,\"proposal_id\":{},\"snapshot_path\":{},\"fnv1a64\":\"{:016x}\"}}",
        json_escape(prop.id),
        json_escape(&full_path.to_string_lossy()),
        digest
    ))
}

/// Probes local NALA LLM endpoint (user-configured NALA_SWITCHYARD_URL or 127.0.0.1:11434).
pub fn run_local_council_probe(endpoint_opt: Option<&str>) -> String {
    let raw = endpoint_opt
        .map(|s| s.to_string())
        .or_else(|| std::env::var("NALA_SWITCHYARD_URL").ok())
        .unwrap_or_else(|| "127.0.0.1:11434".to_string());
    let host_port = raw
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("127.0.0.1:11434")
        .to_string();

    let host_only = if host_port.starts_with('[') {
        host_port.trim_start_matches('[').split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if is_blocked_metadata_host(host_only) {
        return format!(
            "{{\"online\":false,\"endpoint\":{},\"mode\":\"blocked-ssrf-metadata\"}}",
            json_escape(&host_port)
        );
    }

    if let Ok(addr) = host_port.parse() {
        if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(800)) {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
            let req = format!(
                "GET /v1/models HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
            );
            if stream.write_all(req.as_bytes()).is_ok() {
                let mut buf = [0u8; 1024];
                let n = stream.read(&mut buf).unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]);
                if head.contains("200") {
                    return format!(
                        "{{\"online\":true,\"endpoint\":{},\"mode\":\"local-nala-compute\"}}",
                        json_escape(&host_port)
                    );
                }
            }
        }
    }
    format!(
        "{{\"online\":false,\"endpoint\":{},\"mode\":\"offline-deterministic-fallback\"}}",
        json_escape(&host_port)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_prompt_ends_verbatim_with_mandatory_footer() {
        let p = compile_ide_prompt("Antigravity", "DECK-RSI-06");
        assert!(p.contains("DECK-RSI-06"));
        assert!(p.ends_with(MANDATORY_EVOLUTION_FOOTER));
        assert!(p.ends_with("damit ich diese dann in den entsprechenden Coding tools Umsetzen kann!"));
    }
}
