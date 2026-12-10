#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#
# Tri-OS Release Factory for NALA Deck (0.0% Python, Pure Safe Rust + Swift 6):
#   1. macOS Apple Silicon (arm64): NALA-Deck-<VERSION>.dmg
#   2. Ubuntu / Debian amd64 (static musl): nala-deck_<VERSION>_amd64.deb
#   3. Ubuntu / Debian arm64 (static musl): nala-deck_<VERSION>_arm64.deb
#   4. Windows 10/11 x86_64 (PE32+): nala-deck-<VERSION>-windows-x86_64.exe + NALA-Deck-<VERSION>-Windows-x64.zip
#   5. SHA256SUMS.txt + SBOM-v<VERSION>.json + sHeriFF --check-binaries Gate

set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

VERSION="$(tr -d '[:space:]' < VERSION)"
ROOT_DIR="$PWD"
LLD_WRAPPER_DIR="$(mktemp -d)"
WIN_STAGE_DIR="$(mktemp -d)"
cleanup() {
    rm -rf "$LLD_WRAPPER_DIR" "$WIN_STAGE_DIR"
}
trap cleanup EXIT

RUST_LLD="$(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
if [[ ! -x "$RUST_LLD" ]]; then
    echo "✗ rust-lld not found at $RUST_LLD" >&2
    exit 1
fi
ln -sf "$RUST_LLD" "$LLD_WRAPPER_DIR/ld.lld"

export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${ROOT_DIR}=/nala-deck"$'\x1f'"-D"$'\x1f'"warnings"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$LLD_WRAPPER_DIR/ld.lld"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="$LLD_WRAPPER_DIR/ld.lld"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="/opt/homebrew/bin/x86_64-w64-mingw32-gcc"

DEV_BIN="rust/nala-deck-dev/target/release/nala-deck-dev"
echo "▸ Building nala-deck-dev v$VERSION (0% Python)…"
cargo build --release --quiet --manifest-path rust/nala-deck-dev/Cargo.toml
"$DEV_BIN" sheriff-audit --strict

rm -rf dist && mkdir -p dist

echo "▸ [1/4] Building macOS Apple Silicon (arm64) NALA Deck.app + .dmg…"
./build.sh
./build/NALADeck --selftest
./Tools/make-dmg.sh
hdiutil verify "dist/NALA-Deck-${VERSION}.dmg"

echo "▸ [2/4] Building Ubuntu/Debian amd64 (static musl ELF) .deb…"
cargo build --release --manifest-path rust/nala-deck-core/Cargo.toml --target x86_64-unknown-linux-musl
"$DEV_BIN" pack-deb --arch amd64 \
    --bin rust/nala-deck-core/target/x86_64-unknown-linux-musl/release/nala-deck \
    --mcp rust/nala-deck-core/target/x86_64-unknown-linux-musl/release/nala-deck-mcp \
    --icon Resources/Brand/AppIcon-Default.png \
    --out "dist/nala-deck_${VERSION}_amd64.deb"

echo "▸ [3/4] Building Ubuntu/Debian arm64 (static musl ELF) .deb…"
cargo build --release --manifest-path rust/nala-deck-core/Cargo.toml --target aarch64-unknown-linux-musl
"$DEV_BIN" pack-deb --arch arm64 \
    --bin rust/nala-deck-core/target/aarch64-unknown-linux-musl/release/nala-deck \
    --mcp rust/nala-deck-core/target/aarch64-unknown-linux-musl/release/nala-deck-mcp \
    --icon Resources/Brand/AppIcon-Default.png \
    --out "dist/nala-deck_${VERSION}_arm64.deb"

echo "▸ [4/4] Building Windows 10/11 x86_64 (native PE32+) .exe & .zip…"
cargo build --release --manifest-path rust/nala-deck-core/Cargo.toml --target x86_64-pc-windows-gnu
WIN_TARGET_DIR="rust/nala-deck-core/target/x86_64-pc-windows-gnu/release"
cp "$WIN_TARGET_DIR/nala-deck.exe" "dist/nala-deck-${VERSION}-windows-x86_64.exe"

BUNDLE_ROOT="$WIN_STAGE_DIR/NALA-Deck-${VERSION}-Windows-x64"
mkdir -p "$BUNDLE_ROOT"
cp "$WIN_TARGET_DIR/nala-deck.exe" "$BUNDLE_ROOT/nala-deck.exe"
cp "$WIN_TARGET_DIR/nala-deck-mcp.exe" "$BUNDLE_ROOT/nala-deck-mcp.exe"
cp LICENSE "$BUNDLE_ROOT/LICENSE.txt"
cat <<'WINCMD' > "$BUNDLE_ROOT/Install-NALA-Deck.cmd"
@echo off
setlocal
set "DEST=%LOCALAPPDATA%\Programs\NALA-Deck"
if not exist "%DEST%" mkdir "%DEST%"
copy /Y "%~dp0nala-deck.exe" "%DEST%\nala-deck.exe" >nul
copy /Y "%~dp0nala-deck-mcp.exe" "%DEST%\nala-deck-mcp.exe" >nul
powershell -NoProfile -Command "$ws=New-Object -ComObject WScript.Shell; $lnk=$ws.CreateShortcut([Environment]::GetFolderPath('Desktop')+'\NALA Deck.lnk'); $lnk.TargetPath='%DEST%\nala-deck.exe'; $lnk.WorkingDirectory='%DEST%'; $lnk.Save()"
echo Installed NALA Deck to %DEST% and created Desktop shortcut.
start "" "%DEST%\nala-deck.exe"
WINCMD

cat <<'WINUN' > "$BUNDLE_ROOT/Uninstall-NALA-Deck.cmd"
@echo off
setlocal
taskkill /IM nala-deck.exe /F >nul 2>&1
taskkill /IM nala-deck-mcp.exe /F >nul 2>&1
set "DEST=%LOCALAPPDATA%\Programs\NALA-Deck"
if exist "%DEST%" rmdir /S /Q "%DEST%"
del /F /Q "%USERPROFILE%\Desktop\NALA Deck.lnk" >nul 2>&1
echo Uninstalled NALA Deck cleanly.
WINUN

cat <<WINTXT > "$BUNDLE_ROOT/README-WINDOWS.txt"
NALA Deck v${VERSION} — Windows 10/11 x86_64 Native Rust Edition (0% Python)
1. Double-click Install-NALA-Deck.cmd (or run nala-deck.exe directly).
2. Self-test: nala-deck.exe --selftest
3. Stdio MCP (12 tools): nala-deck-mcp.exe (or nala-deck.exe --stdio-mcp)
WINTXT

ZIP_OUT="$ROOT_DIR/dist/NALA-Deck-${VERSION}-Windows-x64.zip"
rm -f "$ZIP_OUT"
(cd "$WIN_STAGE_DIR" && /usr/bin/zip -rq "$ZIP_OUT" "NALA-Deck-${VERSION}-Windows-x64")

echo "▸ Generating SHA256SUMS.txt & SBOM-v${VERSION}.json…"
(
    cd dist
    shasum -a 256 \
        "NALA-Deck-${VERSION}.dmg" \
        "nala-deck_${VERSION}_amd64.deb" \
        "nala-deck_${VERSION}_arm64.deb" \
        "nala-deck-${VERSION}-windows-x86_64.exe" \
        "NALA-Deck-${VERSION}-Windows-x64.zip" > SHA256SUMS.txt
)

cat <<SBOM > "dist/SBOM-v${VERSION}.json"
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.5",
  "version": 1,
  "metadata": {
    "component": {
      "name": "NALA-Deck",
      "version": "${VERSION}",
      "license": "GPL-3.0-or-later"
    }
  },
  "properties": [
    {"name": "nala:python_percent", "value": "0.0"},
    {"name": "nala:rust_unsafe_code", "value": "forbid (except thin C-ABI shim)"},
    {"name": "nala:external_rust_crates", "value": "0"},
    {"name": "nala:platforms", "value": "macos-arm64-dmg,ubuntu-amd64-deb,ubuntu-arm64-deb,windows-x64-exe-zip"}
  ]
}
SBOM

echo "▸ Running strict sHeriFF + Anti-Empty + Binary Zero-PII Gate…"
"$DEV_BIN" sheriff-audit --strict --check-binaries
ls -lh dist/
echo "✓ TRI-OS RELEASE FACTORY COMPLETE (v${VERSION})"
