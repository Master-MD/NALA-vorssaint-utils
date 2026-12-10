# Security Policy

Thanks for helping keep **NALA Deck** and its users safe.

## Reporting a vulnerability

Please report security vulnerabilities privately. Do not open a public issue, pull request, or discussion for them.

Use GitHub's private vulnerability reporting for this repository:

- **[Report a vulnerability privately](https://github.com/Master-MD/NALA-vorssaint-utils/security/advisories/new)**

When reporting, please include:

- A description of the issue and potential impact.
- Reproduction steps or a minimal proof of concept.
- Your NALA Deck version and operating system (macOS / Ubuntu / Windows).

## Security architecture & supported versions

- Security fixes land on the latest released version on `main`.
- **sHeriFF & TheStandart Gates**: Pure Safe Rust (`#![forbid(unsafe_code)]`, 0 external crates), `0% Python`, strict SSRF/localhost binding (`127.0.0.1`), `X-NALA-Token` CSRF protection, and Zero-PII binary verification.

## Scope

NALA Deck runs 100% locally without cloud telemetry across macOS (Swift 6 + `libnala_deck_ffi.a`), Ubuntu/Debian (static musl `.deb`), and Windows (`PE32+` `.exe`/`.zip`). Reports affecting local privilege boundaries, HTTP cockpit (`127.0.0.1`), MCP stdio/JSON-RPC handling, or release artifact integrity are highest priority.
