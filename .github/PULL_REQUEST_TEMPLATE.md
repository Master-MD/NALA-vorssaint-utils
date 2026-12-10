<!-- Keep only the sections that help explain this change. -->

## Summary

Describe what changes and why. For a fix, explain the behavior before and after.

## Verification

List checks actually run and their results, plus OS/architecture details (`macOS`, `Ubuntu`, `Windows`):

- [ ] `nala-deck-dev sheriff-audit --strict` passed (`0% Python`, `0% PII`, `VERSION` SSOT OK)
- [ ] `RUSTFLAGS="-D warnings" cargo test --manifest-path rust/nala-deck-core/Cargo.toml` passed
- [ ] `./build/NALADeck --selftest` or `nala-deck --selftest` passed

See [CONTRIBUTING.md](https://github.com/Master-MD/NALA-vorssaint-utils/blob/main/CONTRIBUTING.md) for full validation steps.

## Related issues

<!-- Use one `Refs #123` per line if applicable. -->
