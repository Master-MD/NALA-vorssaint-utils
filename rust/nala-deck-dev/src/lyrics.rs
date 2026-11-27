// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Pure Safe Rust live lyrics probe (replaces Tools/check-lyrics-live.py, 0% Python).

use crate::codegen::extract_declaration;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const STUBS: &str = r#"import Foundation
struct UserDefaults {
    static let standard = UserDefaults()
    func bool(forKey: String) -> Bool { true }
}
struct Track {
    var title: String?; var artist: String?; var album: String?
    var appBundleIdentifier: String? = nil; var appPID: Int32? = nil
}
struct NotchPlayback {
    var track: Track; var duration: Double; var itemIdentifier: String? = nil
    var isPlaying = false; var hasPosition = false; var rate = 1.0
    var elapsed = 0.0; var sampledAt = Date()
    func position(at: Date) -> Double { elapsed }
}
enum NotchModule { case music }
enum NotchSupport {
    static func isEnabled(in: UserDefaults) -> Bool { true }
    static func modules(in: UserDefaults) -> [NotchModule] { [.music] }
}
enum AppFeature {
    case notchLyrics
    func isAvailable(in: UserDefaults) -> Bool { true }
}
enum DefaultsKey {
    static let notchLyricsEnabled = "enabled"; static let notchLyricsOnline = "online"
}
"#;

const MAIN_SWIFT: &str = r#"import Foundation
let allMode = CommandLine.arguments.contains("--all")
let reportMetrics = CommandLine.arguments.contains("--metrics")
var titles: [String] = []
var idx = 2
while idx < CommandLine.arguments.count {
    if CommandLine.arguments[idx] == "--title", idx + 1 < CommandLine.arguments.count {
        titles.append(CommandLine.arguments[idx + 1]); idx += 2
    } else { idx += 1 }
}
let fixturesDir = URL(fileURLWithPath: CommandLine.arguments[1])
var rows: [[String: Any]] = []
for name in ["NotchLyricsCorpus.json", "NotchLyricsMultilingualCorpus.json", "NotchLyricsLessMainstreamCorpus.json"] {
    let data = try Data(contentsOf: fixturesDir.appendingPathComponent(name))
    if let parsed = try JSONSerialization.jsonObject(with: data) as? [[String: Any]] { rows.append(contentsOf: parsed) }
}
if !titles.isEmpty {
    rows = rows.filter { (($0["track"] as? [String: Any])?["title"] as? String).map { titles.contains($0) } ?? false }
} else if !allMode {
    let first87 = Array(rows.prefix(87))
    rows = Array(first87.suffix(7)) + Array(rows.prefix(13))
}
var failures = 0
let probe = Probe()
for row in rows {
    let song = row["track"] as! [String: Any]
    let track = NotchMusicIdentity(NotchPlayback(
        track: Track(title: song["title"] as? String, artist: song["artist"] as? String, album: song["album"] as? String),
        duration: song["duration"] as! Double))
    let requestStart = probeRequests.count
    probe.start(track)
    let deadline = Date().addingTimeInterval(150)
    while probe.state == .loading && Date() < deadline {
        _ = RunLoop.main.run(mode: .default, before: Date().addingTimeInterval(0.1))
    }
    let matched = probe.state == .ready
    let expected = row["expectedAfter"] as! Bool
    let ok = expected ? matched : probe.state == .unavailable
    let kind = matched ? ((probe.memory.lyrics?.lines.isEmpty ?? true) ? "plain" : "synced") : "\(probe.state)"
    print(track.title + ": " + kind + (ok ? " (PASS)" : " (CHANGED/FAILED)"))
    if reportMetrics {
        let requests = Array(probeRequests.dropFirst(requestStart))
        let metadata = requests.filter { $0.host == "musicbrainz.org" }.count
        print("  requests=\(requests.count) metadata=\(metadata)")
    }
    if !ok { failures += 1 }
}
exit(failures == 0 ? 0 : 1)
"#;

pub fn run(root: &Path, extra_args: &[String]) -> Result<(), String> {
    let service_rel = "Sources/Vorssaint/Services/Notch/NotchLyricsService.swift";
    let prefixes = [
        "    private func load(",
        "    private func acceptsResult(",
        "    private func finish(",
        "    private func search(",
        "    private func resolveArtist(",
        "    private func requestArtistMetadata(",
        "    private func cacheArtist(",
        "    private func searchArtist(",
    ];
    let mut bodies = String::new();
    for p in prefixes {
        bodies.push_str(&extract_declaration(root, service_rel, p, None, "}")?);
    }
    let full_src = fs::read_to_string(root.join(service_rel))
        .map_err(|e| format!("read {service_rel}: {e}"))?;
    let (_, rest) = full_src
        .split_once("private final class NotchLyricsDownload:")
        .ok_or_else(|| "NotchLyricsDownload not found".to_string())?;
    let downloader = rest.replacen(
        "        let configuration = URLSessionConfiguration.ephemeral",
        "        probeRequests.append(url)\n        let configuration = URLSessionConfiguration.ephemeral",
        1,
    );
    let probe = format!(
        "import Foundation\nvar probeRequests: [URL] = []\nfinal class Probe {{\n\
         enum State {{ case idle, consent, loading, unavailable, failed, ready }}\n\
         var state: State = .idle\nvar memory = NotchLyricsMemory()\n\
         var track: NotchMusicIdentity? {{ memory.track }}\nvar session: URLSession?\n\
         var generation = UUID()\nvar visible = true\n\
         var settledAttempt: (track: NotchMusicIdentity, failed: Bool, expires: Date)?\n\
         var artistCache: [String: (identity: NotchLyricsSupport.ArtistIdentity?, failed: Bool, expires: Date)] = [:]\n\
         var aliasWork: DispatchWorkItem?\nvar lastAliasRequest: TimeInterval = 0\n\
         func start(_ track: NotchMusicIdentity) {{ aliasWork?.cancel(); session?.invalidateAndCancel(); generation = UUID(); memory.select(track); load(track) }}\n\
         {bodies}}}\nprivate final class NotchLyricsDownload:{downloader}"
    );

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("nala-deck-lyrics-{stamp}"));
    fs::create_dir_all(&tmp).map_err(|e| format!("mkdir tmp: {e}"))?;
    fs::write(tmp.join("Stubs.swift"), STUBS).map_err(|e| format!("write Stubs: {e}"))?;
    fs::write(tmp.join("Probe.swift"), probe).map_err(|e| format!("write Probe: {e}"))?;
    fs::write(tmp.join("main.swift"), MAIN_SWIFT).map_err(|e| format!("write main: {e}"))?;

    let exe = tmp.join("probe");
    let compile = Command::new("swiftc")
        .arg(tmp.join("Stubs.swift"))
        .arg(root.join("Sources/Vorssaint/Services/Notch/NotchLyricsSupport.swift"))
        .arg(tmp.join("Probe.swift"))
        .arg(tmp.join("main.swift"))
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("swiftc: {e}"))?;
    if !compile.success() {
        let _ = fs::remove_dir_all(&tmp);
        return Err("failed to compile lyrics probe".to_string());
    }

    let status = Command::new(&exe)
        .arg(root.join("Tests/Fixtures"))
        .args(extra_args)
        .status()
        .map_err(|e| format!("run probe: {e}"))?;
    let _ = fs::remove_dir_all(&tmp);
    if status.success() {
        Ok(())
    } else {
        Err("lyrics live check reported failures".to_string())
    }
}
