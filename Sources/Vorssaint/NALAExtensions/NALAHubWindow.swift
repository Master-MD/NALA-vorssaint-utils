// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint

import AppKit
import SwiftUI

@MainActor
final class NALAHubWindowController {
    static let shared = NALAHubWindowController()
    private var window: NSWindow?

    private init() {}

    func show() {
        NALAQuickOpenService.shared.refresh()
        if let existing = window {
            existing.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            return
        }
        let hosting = NSHostingController(rootView: NALAHubView())
        let win = NSWindow(contentViewController: hosting)
        win.title = "NALA Deck Hub · Rust v\(NALARustCore.version)"
        win.styleMask = [.titled, .closable, .miniaturizable, .resizable]
        win.setContentSize(NSSize(width: 760, height: 540))
        win.minSize = NSSize(width: 640, height: 460)
        win.center()
        win.isReleasedWhenClosed = false
        win.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        window = win
    }
}

private enum NALAHubTab: String, CaseIterable, Identifiable {
    case quickOpen = "Quick-Open"
    case aiAgents = "AI & LLMs"
    case dreamRSI = "Dream / RSI"
    case sheriffMCP = "sHeriFF & MCP"

    var id: String { rawValue }

    var symbol: String {
        switch self {
        case .quickOpen: return "bolt.circle.fill"
        case .aiAgents: return "cpu.fill"
        case .dreamRSI: return "sparkles"
        case .sheriffMCP: return "shield.checkered"
        }
    }
}

struct NALAHubView: View {
    @ObservedObject private var service = NALAQuickOpenService.shared
    @State private var selectedTab: NALAHubTab = .quickOpen
    @State private var query = ""
    @State private var pendingProposal: NALADreamProposal?
    @State private var selectedIDETool = "Antigravity"

    private let ideTools = ["Antigravity", "OpenAI Codex", "ZCode", "OpenCode"]

    var body: some View {
        VStack(spacing: 0) {
            headerBar
            Divider()
            Group {
                switch selectedTab {
                case .quickOpen: quickOpenTab
                case .aiAgents: aiAgentsTab
                case .dreamRSI: dreamRSITab
                case .sheriffMCP: sheriffMCPTab
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            if let banner = service.statusBanner {
                Divider()
                HStack {
                    Text(banner)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                    Button("OK") { service.statusBanner = nil }
                        .buttonStyle(.borderless)
                        .font(.caption)
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 6)
                .background(.ultraThinMaterial)
            }
        }
        .tint(service.skin.accentColor)
        .sheet(item: $pendingProposal) { proposal in
            twoClickConfirmSheet(for: proposal)
        }
    }

    private var headerBar: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text("NALA Deck")
                    .font(.headline)
                Text("Rust Core v\(NALARustCore.version) · 0% Python · Local-First")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            Spacer()
            Picker("", selection: $selectedTab) {
                ForEach(NALAHubTab.allCases) { tab in
                    Label(tab.rawValue, systemImage: tab.symbol).tag(tab)
                }
            }
            .pickerStyle(.segmented)
            .frame(maxWidth: 460)

            Button {
                service.refresh()
            } label: {
                Image(systemName: "arrow.clockwise")
            }
            .help("Neu scannen")
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
    }

    private var quickOpenTab: some View {
        VStack(spacing: 12) {
            HStack {
                Image(systemName: "magnifyingglass")
                    .foregroundStyle(.secondary)
                TextField("NALA Apps & WebGUIs filtern (Rust Fuzzy Engine)…", text: $query)
                    .textFieldStyle(.plain)
                if !query.isEmpty {
                    Button { query = "" } label: {
                        Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(8)
            .background(RoundedRectangle(cornerRadius: 8).fill(Color.primary.opacity(0.06)))
            .padding(.horizontal, 16)
            .padding(.top, 12)

            ScrollView {
                VStack(alignment: .leading, spacing: 14) {
                    Text("Installierte NALA Apps (\(service.filteredApps(query: query).count))")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 210), spacing: 10)], spacing: 10) {
                        ForEach(service.filteredApps(query: query)) { item in
                            HStack(spacing: 10) {
                                Circle()
                                    .fill(item.isRunning ? service.skin.accentColor : Color.secondary.opacity(0.35))
                                    .frame(width: 8, height: 8)
                                Text(item.app.name)
                                    .font(.callout.weight(.medium))
                                    .lineLimit(1)
                                Spacer()
                                Button(item.isRunning ? "Fokus" : "Öffnen") {
                                    service.openApp(at: item.app.path)
                                }
                                .controlSize(.small)
                                if item.isRunning {
                                    Button {
                                        service.quitApp(at: item.app.path)
                                    } label: {
                                        Image(systemName: "stop.circle")
                                    }
                                    .buttonStyle(.borderless)
                                    .help("Beenden")
                                }
                            }
                            .padding(10)
                            .background(RoundedRectangle(cornerRadius: 8).fill(Color.primary.opacity(0.045)))
                        }
                    }

                    HStack {
                        Text("Lokale WebGUIs & Endpoints (~/.config/nala-deck/launchers.toml)")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)
                        Spacer()
                        Button("Konfig bearbeiten") {
                            service.openLaunchersConfigInEditor()
                        }
                        .controlSize(.small)
                    }

                    ForEach(service.webLaunchers) { launcher in
                        HStack {
                            Circle()
                                .fill(launcher.isReachable == true ? Color.green : (launcher.isReachable == false ? Color.red.opacity(0.6) : Color.gray))
                                .frame(width: 8, height: 8)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(launcher.name).font(.callout.weight(.medium))
                                Text("\(launcher.category) · \(launcher.urlString)")
                                    .font(.caption2)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                            Button("Öffnen") {
                                service.openWebLauncher(launcher)
                            }
                            .controlSize(.small)
                        }
                        .padding(8)
                        .background(RoundedRectangle(cornerRadius: 8).fill(Color.primary.opacity(0.04)))
                    }
                }
                .padding(.horizontal, 16)
                .padding(.bottom, 16)
            }
        }
    }

    private var aiAgentsTab: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 10) {
                Text("Lokale AI-Agenten & NALA-Tools")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                ForEach(service.aiAgents) { agent in
                    HStack(spacing: 12) {
                        Circle()
                            .fill(agent.isRunning ? Color.green : (agent.isInstalled ? Color.orange.opacity(0.7) : Color.gray.opacity(0.3)))
                            .frame(width: 9, height: 9)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(agent.name).font(.callout.weight(.semibold))
                            Text("\(agent.kind) · \(agent.isRunning ? "Aktiv" : (agent.isInstalled ? "Installiert" : "Nicht installiert"))")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        if let path = agent.appPath {
                            Button(agent.isRunning ? "Fokus" : "Starten") {
                                service.openApp(at: path)
                            }
                            .controlSize(.small)
                        }
                    }
                    .padding(10)
                    .background(RoundedRectangle(cornerRadius: 8).fill(Color.primary.opacity(0.045)))
                }
            }
            .padding(16)
        }
    }

    private var dreamRSITab: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Dream / REA / RSI Lösungs- & Delta-Matrix (2-Klick-Gate)")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                Spacer()
                Picker("IDE", selection: $selectedIDETool) {
                    ForEach(ideTools, id: \.self) { Text($0).tag($0) }
                }
                .frame(width: 150)
            }
            .padding(.horizontal, 16)
            .padding(.top, 12)

            ScrollView {
                VStack(spacing: 10) {
                    ForEach(service.proposals) { prop in
                        VStack(alignment: .leading, spacing: 6) {
                            HStack {
                                Text(prop.id)
                                    .font(.caption.monospaced().weight(.bold))
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(Capsule().fill(service.skin.accentColor.opacity(0.18)))
                                Text(prop.title).font(.callout.weight(.semibold))
                                Spacer()
                                Text("NCSP \(prop.risk)")
                                    .font(.caption2.monospaced())
                                    .foregroundStyle(.secondary)
                            }
                            Text(prop.summary)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                            VStack(alignment: .leading, spacing: 2) {
                                Text("⚡ Δ Performance: \(prop.deltaPerf)").font(.caption2)
                                Text("✨ Δ Features: \(prop.deltaFeatures)").font(.caption2)
                                Text("🛡️ Δ Sicherheit: \(prop.deltaSecurity)").font(.caption2)
                            }
                            HStack {
                                Button("🚀 1. Klick: Installieren / Umsetzen") {
                                    pendingProposal = prop
                                }
                                .buttonStyle(.borderedProminent)
                                .controlSize(.small)

                                Button("📋 Prompt für \(selectedIDETool)") {
                                    service.copyIDEPrompt(tool: selectedIDETool, proposalID: prop.id)
                                }
                                .controlSize(.small)
                                Spacer()
                                if service.appliedProposalIDs.contains(prop.id) || prop.status == "ACTIVE" {
                                    Label("Aktiv", systemImage: "checkmark.seal.fill")
                                        .font(.caption2)
                                        .foregroundStyle(.green)
                                }
                            }
                            .padding(.top, 4)
                        }
                        .padding(12)
                        .background(RoundedRectangle(cornerRadius: 10).fill(Color.primary.opacity(0.045)))
                    }
                }
                .padding(.horizontal, 16)
                .padding(.bottom, 16)
            }
        }
    }

    private func twoClickConfirmSheet(for proposal: NALADreamProposal) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Wollen Sie wirklich?")
                .font(.title3.bold())
            Text("\(proposal.id) — \(proposal.title)")
                .font(.headline)
            Text("Vor der Ausführung erstellt NALA Deck automatisch einen NCSP v2.5 Snapshot unter ~/.config/nala-deck/snapshots/.")
                .font(.caption)
                .foregroundStyle(.secondary)
            Divider()
            HStack {
                Button("Abbrechen") {
                    pendingProposal = nil
                }
                .keyboardShortcut(.cancelAction)
                Spacer()
                Button("✅ AUSFÜHREN") {
                    service.applyProposalWithSnapshot(proposal)
                    pendingProposal = nil
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(20)
        .frame(width: 420)
    }

    private var sheriffMCPTab: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                GroupBox("Theme / Skin (Anti-AI-Slop)") {
                    Picker("Akzent-Skin", selection: Binding(
                        get: { service.skin },
                        set: { service.skin = $0 }
                    )) {
                        ForEach(NALADeckSkin.allCases) { s in
                            Text(s.title).tag(s)
                        }
                    }
                    .pickerStyle(.segmented)
                    .padding(6)
                }

                GroupBox("🐾 Mensch & Katze „Nala“ Akustik-Profil (Fan Control)") {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Nala Quiet/Eco-Thermal Kurve")
                                .font(.callout.weight(.medium))
                            Text("45°C → 0% · 60°C → 25% · 72°C → 55% · 82°C → 90% (sanfte Hysterese)")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button("Kurve speichern") {
                            service.applyQuietCatFanPreset()
                        }
                        .controlSize(.small)
                    }
                    .padding(6)
                }

                GroupBox("🔌 Local-Only MCP Server (Pure Safe Rust Stdio)") {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("7 sichere lokale MCP-Tools ohne Python & ohne Cloud:")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        Text(service.mcpConfigSnippet())
                            .font(.caption.monospaced())
                            .textSelection(.enabled)
                            .padding(8)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(RoundedRectangle(cornerRadius: 6).fill(Color.primary.opacity(0.05)))
                        Button("MCP-Konfig kopieren") {
                            NSPasteboard.general.clearContents()
                            NSPasteboard.general.setString(service.mcpConfigSnippet(), forType: .string)
                            service.statusBanner = "✓ MCP-Konfiguration kopiert."
                        }
                        .controlSize(.small)
                    }
                    .padding(6)
                }
            }
            .padding(16)
        }
    }
}
