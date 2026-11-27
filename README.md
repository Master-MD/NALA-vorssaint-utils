# 🦀🍎 NALA Deck — 100% Python-Free Rust + Swift 6 macOS Menu Bar Toolkit

> **Independent GPL-3.0-or-later Fork of `vorssaint/vorssaint-utils` (v3.4.5 base → NALA Deck v3.5.0)**
> **0.0% Python** · **Pure Safe Rust Core (`#![forbid(unsafe_code)]`, Edition 2024, 0 External Crates)** · **Native Swift 6 macOS UI** · **100% Local-First (`sHeriFF` Zero-PII & Zero-Cloud)**

One native macOS menu bar icon doing the job of a dozen paid Mac apps — **plus** a unified **NALA Hub** for your local NALA apps, local AI agents/LLMs, MCP tools, and 2-Click Dream/REA/RSI evolution.

---

## ✨ What’s New in the NALA Python-Free Rust + Swift Edition (`v3.5.0`)

1. **🚫 0.0% Python Across the Entire Repository**
   - All Python build, contract-codegen, mutation-testing, and lyrics-probe scripts (`5,082 LOC`) have been replaced by **`rust/nala-deck-dev`** (Edition 2024, `#![forbid(unsafe_code)]`, **0 external crates**) with verified **100% byte-for-byte parity** across all 219 live test contracts and 349 mutation checks (~25× faster!).
2. **🦀 Statically Linked Pure Safe Rust Core (`libnala_deck_ffi.a`)**
   - **`rust/nala-deck-core`** (`#![forbid(unsafe_code)]`, 0 external crates):
     - Zero-alloc subsequence **Fuzzy Ranker** + **64-bit FNV-1a** deduplication hasher
     - Single-pass $O(N)$ **URL Privacy Sanitizer** (zero regex backtracking)
     - Clean-room **GIF89a LZW Frame Encoder**
     - Native **NALA App Discovery** (`/Applications/NALA*.app`)
     - **Dream / REA / RSI Proposal Matrix & Multi-IDE Prompt Studio** (`Antigravity`, `OpenAI Codex`, `ZCode`, `OpenCode`)
3. **🚀 NALA Hub (`NALA Quick-Open`, Local AI & LLMs, 2-Click Dream/RSI Cockpit)**
   - **Quick-Open Launcher**: Instant Rust-fuzzy-filtered start/focus/quit for all installed `NALA*.app` bundles plus user-local WebGUI & Local-LLM bookmarks (`~/.config/nala-deck/launchers.toml` — never committed to Git).
   - **Local AI Agents Monitor**: Live presence & 1-click launch for `Antigravity`, `ZCode`, `OpenCode`, `Ollama`, `LM Studio`, `NALA-RAG`, `NALA-dicTaTE`, and `NALA-MCP-cORe` (alongside Vorssaint's Dynamic Island tracking for Claude, Codex, OpenCode, Copilot, and Cursor).
   - **🐾 Nala Quiet/Eco-Thermal Fan Preset**: Gentle 4-point acoustic hysteresis curve (`45°C → 0%`, `60°C → 25%`, `72°C → 55%`, `82°C → 90%`) for quiet living/sleeping environments.
   - **🎨 Anti-AI-Slop Skins**: Switch cleanly between *macOS Native*, *NALA Emerald*, *Porsche v4 Acid*, and *Stealth Obsidian*.
4. **🔌 Local-Only Stdio MCP Server (`nala-deck-mcp`)**
   - Bundled right inside `NALA Deck.app/Contents/Helpers/nala-deck-mcp` (381 KB Pure Safe Rust binary, 0 crates, 0 cloud) exposing 7 safe local MCP tools for Antigravity, ZCode, Codex, OpenCode, and NALA-MCP-cORe.
5. **🛡️ `sHeriFF` Local-First & `TRADEMARKS.md` Compliance**
   - Full independent identity (`NALA Deck`, `ch.nofocus.nala-deck`, custom NALA icon, update feed pointing strictly to `Master-MD/NALA-vorssaint-utils`).
   - All external third-party cloud upload/feedback endpoints (`screenshots.vorssaint.com`) severed; feedback drafts save locally to `~/.config/nala-deck/feedback/`.
   - Built-in `nala-deck-dev sheriff-audit --strict` enforces `0` `.py` files, `VERSION` SSOT, `0` cloud leaks, and `0` PII on every build.

---

## 🛠️ All Upstream Toolkit Features Preserved (0% Feature Loss)

- **Sound:** Per-app volume mixer & >100% boost (no audio driver), per-app output & AirPlay routing, output switcher, mic mute, Music app blocker
- **System Monitor:** CPU, GPU, memory pressure, temperatures, battery health, power watts, Fan Control, menu bar readouts, network traffic & speed test, sustained alerts
- **Windows & Dock:** Live-preview App Switcher, Window Layout snapping & multi-display move, Dock Preview, Dock Click actions, green-button Maximize, Fixed Space Order, Auto Quit, Quit/Close Protection
- **Keyboard & Mouse:** Text Snippets, Smooth/Linear Scrolling, Pointer Acceleration toggle, Focus Follows Mouse, Side Buttons, Mouse Button Shortcuts, Three-Finger Middle Click, Click/Key Debounce, Super Key
- **Clipboard, Files & Links:** Local Clipboard History, Auto-Clear, Paste as Plain Text, File Shelf, Finder ⌘X/⌘V & F2, Clean URL, DMG Installer
- **Dynamic Island, Command Bar, Capture & Apps:** Dynamic Island (music, equalizer, calendar, timers, notifications, downloads, AI agents), Command Bar, Quick Panel, Radial Menu, Scratchpad, Cleaning Mode, Screenshot & Screen Recording editor, Offline Vision OCR & QR, Color Picker, Media Tools, Cleaner, Uninstaller, Homebrew Manager, Port Manager, Keep Awake, Display Brightness & XDR headroom

---

## 🚀 Build & Verify (Apple Silicon, macOS 14+, Swift + Rust)

Requirements: **Xcode Command Line Tools** and **Rust (`rustc` / `cargo`)**. **Zero Python required.**

```zsh
git clone https://github.com/Master-MD/NALA-vorssaint-utils.git
cd NALA-vorssaint-utils

# Run sHeriFF Zero-Python / Zero-PII / VERSION-SSOT Audit
cargo run --release --manifest-path rust/nala-deck-dev/Cargo.toml -- sheriff-audit --strict

# Build Developer variant & run Selftest
./build.sh --dev
./build/NALADeckDeveloper --selftest

# Build & run full Rust + Swift test suite (0% Python!)
cargo test --manifest-path rust/nala-deck-core/Cargo.toml
./build.sh --test

# Build optimized Release .app & signed .dmg
./build.sh
./Tools/make-dmg.sh
```

---

## 📜 License & Attribution

Licensed under **[GPL-3.0-or-later](LICENSE)**.
NALA Deck is an independent community fork built on top of the open-source Swift codebase of `vorssaint/vorssaint-utils` (© 2026 Vorssaint, GPL-3.0-or-later), with an independent identity, icon, bundle identifier, signing identity, and Pure Safe Rust extensions in compliance with [TRADEMARKS.md](TRADEMARKS.md).
