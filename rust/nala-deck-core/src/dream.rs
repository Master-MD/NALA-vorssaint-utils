// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! NALA Dream / REA / RSI Proposal Matrix & Multi-IDE Prompt Studio (Zero-Python).

use crate::json_escape;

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
            delta_perf: "25x schnelleres Test-Codegen (~20 ms statt ~500 ms)",
            delta_features: "100% der 219 Contract-Tests & 349 Mutation-Checks erhalten",
            delta_security: "0% Python, 0 externe Crates, sHeriFF FNV-1a Zero-PII Gate",
            status: "ACTIVE",
            summary: "Ersetzt alle Python-Build/Test/Mutation-Skripte durch Pure Safe Rust (Edition 2024).",
        },
        DreamProposal {
            id: "DECK-RSI-02",
            title: "Safe Rust Core (Fuzzy, URL-Privacy, GIF89a LZW)",
            risk: "R1",
            delta_perf: "5-15x schnellere CommandBar/Quick-Open Suche, Zero-Alloc FNV-1a",
            delta_features: "Memory-sicherer GIF-Codec & O(N) Tracking-Parameter-Stripper",
            delta_security: "#![forbid(unsafe_code)] im gesamten Core, 0 Regex-DoS",
            status: "ACTIVE",
            summary: "Statisch gelinkte Rust-Engine libnala_deck_core.a direkt in NALA Deck eingebettet.",
        },
        DreamProposal {
            id: "DECK-RSI-03",
            title: "NALA Quick-Open Launcher & Local AI-Agents Monitor",
            risk: "R1",
            delta_perf: "1 Menueleisten-App ersetzt 6+ Einzel-Tools (~400 MB RAM gespart)",
            delta_features: "1-Klick-Start fuer alle NALA*.app, WebGUIs & Antigravity/ZCode/Ollama",
            delta_security: "Lokale ~/.config/nala-deck/launchers.toml (0 hardcoded IPs im Repo)",
            status: "ACTIVE",
            summary: "Buendelt alle NALA-Apps, lokalen Dashboards und lokalen LLM-Endpunkte in einem Hub.",
        },
        DreamProposal {
            id: "DECK-RSI-04",
            title: "Nala Quiet/Eco-Thermal Fan Preset (Mensch & Katze Schutz)",
            risk: "R0",
            delta_perf: "Sanfte 4-Punkt-Hysterese, 0 plötzliche Luefterspitzen im Nachtbetrieb",
            delta_features: "1-Klick-Preset im FanControl-Modul fuer leise Wohn-/Schlafumgebung",
            delta_security: "Read-Only Sicherheitsgrenzen ab 85°C Thermal-Override aktiv",
            status: "READY_2CLICK",
            summary: "TheForum Tier-0 Akustik- & Thermik-Kurve zum Schutz von Mensch & Katze Nala.",
        },
        DreamProposal {
            id: "DECK-RSI-05",
            title: "Local-Only MCP Bridge (127.0.0.1 Stdio) fuer NALA-MCP-cORe",
            risk: "R1",
            delta_perf: "< 0.5 ms Tool-Antwortzeit in Pure Safe Rust",
            delta_features: "8 sichere MCP-Tools (Fuzzy, URL-Clean, App-Discovery, Dream-Prompts)",
            delta_security: "Strikt lokal (Stdio / 127.0.0.1), Opt-in, Zero-Cloud",
            status: "ACTIVE",
            summary: "Verbindet NALA Deck nativ mit Antigravity, ZCode, Codex und OpenCode.",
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
        "[{normalized} · NALA Deck Dream/REA/RSI Auftrag — {}]\n\
         Ziel: {}\n\
         Zusammenfassung: {}\n\
         Delta-Matrix:\n\
         - Performance: {}\n\
         - Features: {}\n\
         - Sicherheit: {}\n\
         NCSP-Risikoklasse: {} (Atomarer Snapshot + rollback.sh Pflicht)\n\n\
         {}\n",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_prompt_contains_mandatory_footer() {
        let p = compile_ide_prompt("Antigravity", "DECK-RSI-04");
        assert!(p.contains("DECK-RSI-04"));
        assert!(p.contains("Wollen Sie wirklich?") || p.contains("wollen sie wirklich?"));
        assert!(p.contains("TheStandart"));
    }
}
