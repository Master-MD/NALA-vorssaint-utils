# Contributing to NALA Deck

**NALA Deck** (`Master-MD/NALA-vorssaint-utils`) is an independent GPL-3.0-or-later fork based on `vorssaint/vorssaint-utils`. Contributions are accepted under `GPL-3.0-or-later` unless stated otherwise.

## Core Engineering Rules (TheStandart & Zero-Python)

- **0% Python, 0 external Rust crates**: Do not add `.py` or `.spec` files anywhere in the repository (`nala-deck-dev sheriff-audit --strict` enforces this).
- **Pure Safe Rust**: All crates under `rust/nala-deck-core` and `rust/nala-deck-dev` forbid `unsafe` (`#![forbid(unsafe_code)]`); only the thin C-ABI bridge in `rust/nala-deck-ffi` interfaces with Swift.
- **Zero-PII & Zero-Cloud**: Never commit hardcoded personal home directories, internal cluster IPs, tokens, or cloud telemetry endpoints.

## Getting Started

### macOS (Apple Silicon, Swift 6 + Rust FFI)

Requires macOS 14+, Xcode Command Line Tools, and stable Rust (`rustup`).

```sh
git clone https://github.com/Master-MD/NALA-vorssaint-utils.git
cd NALA-vorssaint-utils
./build.sh
./build/NALADeck --selftest
./build.sh --test-suite=switcher-model
./build.sh --test-suite=localization
```

To build the developer variant: `./build.sh --dev` (`./build/NALADeckDeveloper --selftest`).
To package all Tri-OS targets (`macOS .dmg`, `Ubuntu .deb` amd64/arm64, `Windows .exe/.zip`, `SHA256SUMS.txt`, `SBOM`):

```sh
./Tools/build-tri-os.sh
```

### Ubuntu / Debian & Windows (Pure Safe Rust Core)

```sh
cargo run --release --manifest-path rust/nala-deck-dev/Cargo.toml -- sheriff-audit --strict
RUSTFLAGS="-D warnings" cargo test --manifest-path rust/nala-deck-core/Cargo.toml
cargo run --release --manifest-path rust/nala-deck-core/Cargo.toml --bin nala-deck -- --selftest
```

## Validation & Pull Requests

1. Run `cargo run --release --manifest-path rust/nala-deck-dev/Cargo.toml -- sheriff-audit --strict`.
2. Run `RUSTFLAGS="-D warnings" cargo test --manifest-path rust/nala-deck-core/Cargo.toml`.
3. On macOS, verify `./build.sh`, `./build/NALADeck --selftest`, and contract tests (`./build.sh --test-suite=switcher-model`, `./build.sh --test-suite=localization`).
4. Never commit build outputs (`build/`, `dist/`, `target/`).
5. Preserve SPDX license headers and upstream GPL-3.0-or-later attribution where applicable.

For bug reports and feature requests, use the [issue forms](https://github.com/Master-MD/NALA-vorssaint-utils/issues/new/choose). For security issues, see [SECURITY.md](SECURITY.md).
