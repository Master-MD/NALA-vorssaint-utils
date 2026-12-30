# 🦀🍎🐧🪟 NALA Deck (`v3.7.0`) — 100% Python-Free Tri-OS Rust + Swift 6 Edition

> **Independent GPL-3.0-or-later Fork of `vorssaint/vorssaint-utils` (`v3.4.7` base → NALA Deck `v3.7.0` Tri-OS)**
> **0.0% Python** · **Pure Safe Rust Core (`#![forbid(unsafe_code)]`, Edition 2024, 0 External Crates)** · **Native Swift 6 macOS UI (18 Locales + Finder New File)** · **Ubuntu `amd64`/`arm64` `.deb` + Windows `x86_64` `.exe`/`.zip`** · **`sHeriFF v2` + Gate-7 Zero-PII**

---

## 🏗️ How Tri-OS Works (Zero-Regression Hybrid Architecture)

Why can't the 332k LOC macOS Swift 6 UI simply be compiled on Linux or Windows? Because it directly drives Apple-only frameworks (`AppKit`, `SwiftUI`, `CoreAudio Process Taps`, `IOKit/SMC`, `ScreenCaptureKit`, `Vision OCR`, `AXUIElement`, `CGEventTap`).

Instead of compromising macOS or spinning up bloated Electron/Python runtimes, **NALA Deck v3.7.0** uses an **Asymmetric Native-Shell + Unified Pure-Safe-Rust Core & HAL**:

| Platform | Package / Artifact | Architecture & Runtime |
| :--- | :--- | :--- |
| **🍎 macOS (Apple Silicon)** | `NALA-Deck-3.7.0.dmg` | **100% Native Swift 6** (all `v3.4.7` features incl. Finder New File Extension, 18 locales, Audio-Only Recorder, Dynamic Island Glass & Calendar Join) + statically linked **`libnala_deck_ffi.a`** + bundled **`nala-deck-mcp`** |
| **🐧 Ubuntu / Debian (`x86_64` & `arm64`)** | `nala-deck_3.7.0_amd64.deb`<br>`nala-deck_3.7.0_arm64.deb` | **100% Static-Musl Pure Safe Rust** (`nala-deck` + `nala-deck-mcp`, **0% Python**, **0% Node/Electron**, **0 external crates**) reading `/proc`, `/sys`, TCP+UDP sockets, PipeWire/PulseAudio, `xdg-open`, plus `127.0.0.1` App-Mode Desktop Cockpit |
| **🪟 Windows 10/11 (`x86_64`)** | `nala-deck-3.7.0-windows-x86_64.exe`<br>`NALA-Deck-3.7.0-Windows-x64.zip` | **Native PE32+ Pure Safe Rust** (`nala-deck.exe` + `nala-deck-mcp.exe` + 1-click `Install-NALA-Deck.cmd`) with Win32/WMI HAL, TCP+UDP `netstat` port inspector, URL privacy sanitizer, and `127.0.0.1` App-Mode Desktop Cockpit |

---

## ✨ Key Capabilities (`v3.7.0`)

1. **🚫 0.0% Python Across the Entire Repository & All 3 Platforms (GitHub Linguist Verified)**
   - Build, **228 live contract tests** (`727` extractors, incl. `DECL_OVERLOADS`), **379 mutation checks**, Debian `.deb` packaging, and `sHeriFF` binary Zero-PII verification all run natively in **`rust/nala-deck-dev`** (`0` external crates, `#![forbid(unsafe_code)]`).
2. **🦀 Unified Pure Safe Rust Core (`rust/nala-deck-core`, `#![forbid(unsafe_code)]`, 0 Crates)**
   - **Tri-OS OS/HW HAL (`hal.rs`)**: CPU, RAM, Swap, Thermals, Battery, Fan RPM, **TCP + UDP listening sockets**, Audio/Mic Mute toggle, Safe Launcher.
   - **Zero-Alloc Fuzzy Ranker** + **64-bit FNV-1a Dedupe** + **Single-Pass $O(N)$ URL Tracking Sanitizer** + **Clean-Room GIF89a LZW Encoder**.
   - **NALA Quick-Open & Local AI Discovery**: Finds installed `NALA` apps on macOS/Ubuntu/Windows plus user-local WebGUIs/LLMs in `launchers.toml` (strictly local, never committed to Git).
   - **Dream / REA / RSI 2-Click Cockpit + 4-IDE Prompt Studio (`DECK-RSI-01..11`)**: Full Solution & `Δ Performance / Δ Features / Δ Security` Matrix, mandatory 2-Click confirmation (*"Wollen Sie wirklich?"* + atomic NCSP v2.5 snapshot), and 1-Click Prompt Compiler for `Antigravity`, `OpenAI Codex`, `ZCode`, and `OpenCode`.
   - **🐾 Nala Quiet/Eco-Thermal Fan Preset**: Gentle 4-point curve (`45°C→0%`, `60°C→25%`, `72°C→55%`, `82°C→90%`).
3. **🔌 14-Tool Local-Only MCP Server (`nala-deck-mcp` / `nala-deck --stdio-mcp`)**
   - `deck_version_info`, `deck_tri_os_capabilities`, `deck_os_telemetry`, `deck_list_listening_ports`, `deck_audio_mic_status`, `deck_discover_nala_apps`, `deck_fuzzy_rank`, `deck_clean_url`, `deck_fnv1a_hash`, `deck_dream_proposals`, `deck_compile_ide_prompt`, `deck_ncsp_create_snapshot`, **`deck_security_audit_url`**, **`deck_council_probe`**.
4. **🛡️ `sHeriFF v2` Hardening & Gate-7 Zero-PII**
   - **256-bit OS-CSPRNG `X-NALA-Token`**, DNS-Rebinding `Host` allowlist (`127.0.0.1` / `localhost` / `[::1]`), `5s` Slowloris timeouts, `64`-header / `16 KiB` cap (`HTTP 431`), `HTTP 413` `256 KiB` body cap, strict `Content-Security-Policy`, IPv4+IPv6/IMDSv2 SSRF shield (`fe80::`, `fd00:ec2::254`, `::ffff:169.254.169.254`, Alibaba Cloud IMDS), and CRLF guard.

---

## 🚀 Quick Install (5-Language Guide: [CAVEMAN_GUIDE_5LANG.md](CAVEMAN_GUIDE_5LANG.md))

- **macOS:** Download `NALA-Deck-3.7.0.dmg` → drag `NALA Deck.app` to `/Applications` → open.
- **Ubuntu / Debian:**
  ```sh
  sudo dpkg -i nala-deck_3.7.0_amd64.deb   # or arm64
  nala-deck --selftest
  nala-deck                                # opens 127.0.0.1 App-Mode Cockpit
  ```
- **Windows 10/11:** Extract `NALA-Deck-3.7.0-Windows-x64.zip` and run `Install-NALA-Deck.cmd` (or run `nala-deck-3.7.0-windows-x86_64.exe` directly).

---

## 🛠️ Build All 3 Platforms from Source (on macOS, 0% Python)

```zsh
# Run Tri-OS Release Factory (builds .dmg, amd64/arm64 .deb, windows .exe/.zip, SHA256SUMS & SBOM)
./Tools/build-tri-os.sh

# Run full macOS Swift + Rust test suites (0% Python)
RUSTFLAGS="-D warnings" cargo test --manifest-path rust/nala-deck-core/Cargo.toml
./build.sh --test
```

---

## 📜 License & Attribution

Licensed under **[GPL-3.0-or-later](LICENSE)**.
NALA Deck is an independent community fork built on top of `vorssaint/vorssaint-utils` (© 2026 Vorssaint, GPL-3.0-or-later), with an independent identity, icon, bundle identifier, signing identity, and Pure Safe Rust Tri-OS extensions in compliance with [TRADEMARKS.md](TRADEMARKS.md).
