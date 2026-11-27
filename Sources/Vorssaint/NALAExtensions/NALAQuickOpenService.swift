// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint

import AppKit
import Combine
import Foundation
import SwiftUI

enum NALADeckSkin: String, CaseIterable, Identifiable {
    case native = "native"
    case emerald = "emerald"
    case porscheV4 = "porsche-v4"
    case obsidian = "obsidian"

    var id: String { rawValue }

    var title: String {
        switch self {
        case .native: return "macOS Native"
        case .emerald: return "NALA Emerald"
        case .porscheV4: return "Porsche v4 Acid"
        case .obsidian: return "Stealth Obsidian"
        }
    }

    var accentColor: Color {
        switch self {
        case .native: return .accentColor
        case .emerald: return Color(red: 0.06, green: 0.80, blue: 0.52)
        case .porscheV4: return Color(red: 0.68, green: 0.96, blue: 0.12)
        case .obsidian: return Color(red: 0.55, green: 0.66, blue: 0.96)
        }
    }
}

struct NALAWebLauncher: Identifiable, Equatable {
    let id: String
    let name: String
    let urlString: String
    let category: String
    var isReachable: Bool?
}

struct NALAInstalledAppStatus: Identifiable, Equatable {
    let app: NALADiscoveredApp
    let isRunning: Bool
    var id: String { app.id }
}

struct NALAAIAgentPresence: Identifiable, Equatable {
    let id: String
    let name: String
    let kind: String
    let isInstalled: Bool
    let isRunning: Bool
    let appPath: String?
}

@MainActor
final class NALAQuickOpenService: ObservableObject {
    static let shared = NALAQuickOpenService()

    @Published var nalaApps: [NALAInstalledAppStatus] = []
    @Published var webLaunchers: [NALAWebLauncher] = []
    @Published var aiAgents: [NALAAIAgentPresence] = []
    @Published var proposals: [NALADreamProposal] = []
    @Published var appliedProposalIDs: Set<String> = []
    @Published var statusBanner: String?

    @AppStorage("nalaDeckSkin") var skinRaw: String = NALADeckSkin.emerald.rawValue
    @AppStorage("nalaDeckQuietCatFanEnabled") var quietCatFanEnabled: Bool = false

    var skin: NALADeckSkin {
        get { NALADeckSkin(rawValue: skinRaw) ?? .emerald }
        set { skinRaw = newValue.rawValue; objectWillChange.send() }
    }

    /// TheForum Tier-0 Human & Cat ("Nala") acoustic/thermal gentle 4-point curve.
    static let quietCatFanCurve = FanControlCurve(
        sensor: .hottestSoC,
        points: [
            FanControlCurvePoint(temperature: 45, coolingLevel: 0),
            FanControlCurvePoint(temperature: 60, coolingLevel: 25),
            FanControlCurvePoint(temperature: 72, coolingLevel: 55),
            FanControlCurvePoint(temperature: 82, coolingLevel: 90),
        ]
    )

    private var configDir: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent(".config/nala-deck", isDirectory: true)
    }

    var launchersConfigURL: URL {
        configDir.appendingPathComponent("launchers.toml", isDirectory: false)
    }

    private init() {
        ensureDefaultConfigExists()
        refresh()
    }

    func refresh() {
        let runningPaths = Set(
            NSWorkspace.shared.runningApplications
                .compactMap { $0.bundleURL?.standardizedFileURL.path }
        )
        let discovered = NALARustCore.discoverNALAApps()
        nalaApps = discovered.map { app in
            NALAInstalledAppStatus(
                app: app,
                isRunning: runningPaths.contains(URL(fileURLWithPath: app.path).standardizedFileURL.path)
            )
        }
        proposals = NALARustCore.dreamProposals()
        webLaunchers = loadLaunchersConfig()
        aiAgents = detectLocalAIAgents(runningPaths: runningPaths)
        probeWebLaunchers()
    }

    func filteredApps(query: String) -> [NALAInstalledAppStatus] {
        let q = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !q.isEmpty else { return nalaApps }
        return nalaApps
            .map { item in (item, NALARustCore.fuzzyScore(query: q, candidate: item.app.name)) }
            .filter { $0.1 > 0 }
            .sorted { lhs, rhs in
                if lhs.1 != rhs.1 { return lhs.1 > rhs.1 }
                return lhs.0.app.name.localizedCaseInsensitiveCompare(rhs.0.app.name) == .orderedAscending
            }
            .map(\.0)
    }

    func openApp(at path: String) {
        let url = URL(fileURLWithPath: path)
        let config = NSWorkspace.OpenConfiguration()
        config.activates = true
        NSWorkspace.shared.openApplication(at: url, configuration: config) { [weak self] _, _ in
            Task { @MainActor in
                self?.refresh()
            }
        }
    }

    func quitApp(at path: String) {
        let std = URL(fileURLWithPath: path).standardizedFileURL.path
        for app in NSWorkspace.shared.runningApplications where app.bundleURL?.standardizedFileURL.path == std {
            app.terminate()
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) { [weak self] in
            self?.refresh()
        }
    }

    func openWebLauncher(_ launcher: NALAWebLauncher) {
        guard let url = URL(string: launcher.urlString),
              let scheme = url.scheme?.lowercased(),
              scheme == "http" || scheme == "https"
        else { return }
        NSWorkspace.shared.open(url)
    }

    func openLaunchersConfigInEditor() {
        ensureDefaultConfigExists()
        NSWorkspace.shared.open(launchersConfigURL)
    }

    func applyQuietCatFanPreset() {
        if let encoded = FanControlConfiguration.encodeCurves([Self.quietCatFanCurve]) {
            UserDefaults.standard.set(encoded, forKey: DefaultsKey.fanControlCurves)
            quietCatFanEnabled = true
            statusBanner = "Nala Quiet/Eco-Thermal Kurve (45°C–82°C) gespeichert."
        }
    }

    func applyProposalWithSnapshot(_ proposal: NALADreamProposal) {
        do {
            let snapDir = configDir.appendingPathComponent("snapshots", isDirectory: true)
            try FileManager.default.createDirectory(at: snapDir, withIntermediateDirectories: true)
            let stamp = ISO8601DateFormatter().string(from: Date()).replacingOccurrences(of: ":", with: "-")
            let record = """
            proposal_id=\(proposal.id)
            title=\(proposal.title)
            risk=\(proposal.risk)
            timestamp=\(stamp)
            core_version=\(NALARustCore.version)
            """
            let snapFile = snapDir.appendingPathComponent("ncsp-\(proposal.id)-\(stamp).txt")
            try record.write(to: snapFile, atomically: true, encoding: .utf8)

            if proposal.id == "DECK-RSI-04" {
                applyQuietCatFanPreset()
            }
            appliedProposalIDs.insert(proposal.id)
            statusBanner = "✓ NCSP Snapshot erstellt & \(proposal.id) aktiviert."
        } catch {
            statusBanner = "⚠ Snapshot fehlgeschlagen: \(error.localizedDescription)"
        }
    }

    func copyIDEPrompt(tool: String, proposalID: String) {
        let prompt = NALARustCore.compileIDEPrompt(tool: tool, proposalID: proposalID)
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(prompt, forType: .string)
        statusBanner = "✓ \(tool)-Prompt für \(proposalID) in Zwischenablage kopiert."
    }

    func mcpConfigSnippet() -> String {
        let mcpPath = Bundle.main.bundleURL
            .appendingPathComponent("Contents/Helpers/nala-deck-mcp")
            .path
        return """
        {
          "mcpServers": {
            "nala-deck": {
              "command": "\(mcpPath)",
              "args": []
            }
          }
        }
        """
    }

    private func ensureDefaultConfigExists() {
        let fm = FileManager.default
        if fm.fileExists(atPath: launchersConfigURL.path) { return }
        try? fm.createDirectory(at: configDir, withIntermediateDirectories: true)
        let template = """
        # NALA Deck Local-Only Quick-Open Bookmarks & Local LLM Endpoints
        # This file stays strictly on your Mac (never committed to Git).
        # Format: name | url | category

        Ollama Local API | http://127.0.0.1:11434/api/tags | Local LLM
        NALA Local Dashboard | http://127.0.0.1:8090/ | NALA WebGUI
        NALA Local RAG | http://127.0.0.1:18700/health | NALA RAG
        """
        try? template.write(to: launchersConfigURL, atomically: true, encoding: .utf8)
    }

    private func loadLaunchersConfig() -> [NALAWebLauncher] {
        guard let text = try? String(contentsOf: launchersConfigURL, encoding: .utf8) else {
            return []
        }
        var out: [NALAWebLauncher] = []
        for rawLine in text.components(separatedBy: .newlines) {
            let line = rawLine.trimmingCharacters(in: .whitespaces)
            if line.isEmpty || line.hasPrefix("#") { continue }
            let parts = line.split(separator: "|", maxSplits: 2).map {
                $0.trimmingCharacters(in: .whitespaces)
            }
            guard parts.count >= 2 else { continue }
            let category = parts.count >= 3 ? parts[2] : "WebGUI"
            out.append(NALAWebLauncher(
                id: "\(parts[0])::\(parts[1])",
                name: parts[0],
                urlString: parts[1],
                category: category,
                isReachable: nil
            ))
        }
        return out
    }

    private func detectLocalAIAgents(runningPaths: Set<String>) -> [NALAAIAgentPresence] {
        let candidates: [(id: String, name: String, kind: String, path: String)] = [
            ("antigravity", "Antigravity IDE", "Agentic IDE", "/Applications/Antigravity.app"),
            ("zcode", "ZCode", "Coding Agent", "/Applications/ZCode.app"),
            ("opencode", "OpenCode", "Coding Agent", "/Applications/OpenCode.app"),
            ("ollama", "Ollama", "Local LLM", "/Applications/Ollama.app"),
            ("lmstudio", "LM Studio", "Local LLM", "/Applications/LM Studio.app"),
            ("nala-rag", "NALA-RAG", "Evidence RAG", "/Applications/NALA-RAG.app"),
            ("nala-dictate", "NALA-dicTaTE", "Voice Engine", "/Applications/NALA-dicTaTE.app"),
            ("nala-mcp", "NALA-MCP-cORe", "MCP Hub", "/Applications/NALA-MCP-cORe.app"),
        ]
        let fm = FileManager.default
        return candidates.map { item in
            let installed = fm.fileExists(atPath: item.path)
            let running = runningPaths.contains(URL(fileURLWithPath: item.path).standardizedFileURL.path)
            return NALAAIAgentPresence(
                id: item.id,
                name: item.name,
                kind: item.kind,
                isInstalled: installed,
                isRunning: running,
                appPath: installed ? item.path : nil
            )
        }
    }

    private func probeWebLaunchers() {
        let current = webLaunchers
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 1.5
        config.timeoutIntervalForResource = 2.0
        let session = URLSession(configuration: config)
        for item in current {
            guard let url = URL(string: item.urlString) else { continue }
            var req = URLRequest(url: url)
            req.httpMethod = "HEAD"
            session.dataTask(with: req) { [weak self] _, response, error in
                let ok = error == nil && ((response as? HTTPURLResponse)?.statusCode ?? 500) < 500
                Task { @MainActor in
                    guard let self,
                          let idx = self.webLaunchers.firstIndex(where: { $0.id == item.id })
                    else { return }
                    self.webLaunchers[idx].isReachable = ok
                }
            }.resume()
        }
    }
}
