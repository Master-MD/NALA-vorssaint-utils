// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint

import Foundation
import NALACoreBridge

struct NALADiscoveredApp: Identifiable, Codable, Equatable {
    let name: String
    let path: String
    let isNala: Bool

    var id: String { path }

    enum CodingKeys: String, CodingKey {
        case name
        case path
        case isNala = "is_nala"
    }
}

struct NALADreamProposal: Identifiable, Codable, Equatable {
    let id: String
    let title: String
    let risk: String
    let deltaPerf: String
    let deltaFeatures: String
    let deltaSecurity: String
    let status: String
    let summary: String

    enum CodingKeys: String, CodingKey {
        case id, title, risk, status, summary
        case deltaPerf = "delta_perf"
        case deltaFeatures = "delta_features"
        case deltaSecurity = "delta_security"
    }
}

/// Safe Swift 6 facade over the statically linked Pure Safe Rust `libnala_deck_ffi.a` core.
enum NALARustCore {
    private static func takeOwnedCString(_ ptr: UnsafeMutablePointer<CChar>?) -> String {
        guard let ptr else { return "" }
        defer { nala_deck_free_string(ptr) }
        return String(cString: ptr)
    }

    static var version: String {
        takeOwnedCString(nala_deck_core_version())
    }

    static func fuzzyScore(query: String, candidate: String) -> Int32 {
        query.withCString { q in
            candidate.withCString { c in
                nala_deck_fuzzy_score(q, c)
            }
        }
    }

    static func fnv1a64(_ text: String) -> UInt64 {
        let bytes = Array(text.utf8)
        return bytes.withUnsafeBufferPointer { buf in
            nala_deck_fnv1a64(buf.baseAddress, buf.count)
        }
    }

    static func cleanURL(_ url: String) -> String {
        url.withCString { u in
            takeOwnedCString(nala_deck_clean_url(u))
        }
    }

    static func discoverNALAApps() -> [NALADiscoveredApp] {
        let json = takeOwnedCString(nala_deck_discover_apps_json())
        guard let data = json.data(using: .utf8),
              let decoded = try? JSONDecoder().decode([NALADiscoveredApp].self, from: data)
        else { return [] }
        return decoded
    }

    static func dreamProposals() -> [NALADreamProposal] {
        let json = takeOwnedCString(nala_deck_dream_proposals_json())
        guard let data = json.data(using: .utf8),
              let decoded = try? JSONDecoder().decode([NALADreamProposal].self, from: data)
        else { return [] }
        return decoded
    }

    static func compileIDEPrompt(tool: String, proposalID: String) -> String {
        tool.withCString { t in
            proposalID.withCString { pid in
                takeOwnedCString(nala_deck_compile_ide_prompt(t, pid))
            }
        }
    }
}
