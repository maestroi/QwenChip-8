# Changelog

Versions track the workspace manifest (0.1.0). Suggested release tag: `v0.1.0`.

## [0.1.0] — unreleased

### Added

- Cargo workspace `chip8-core` (lib) + `chip8-cli` (bin) at version 0.1.0.
- `chip8-cli` argument parsing with usage output (`--help` exits 0; bare call exits 2).
- `verify.sh` — build, test, clippy (`-D warnings`), fmt check.
- `scripts/check-milestones.sh` — M1–M9 milestone checker.
- `scripts/ci.sh` + `.github/workflows/ci.yml` — CI verifies on push/PR, proves a
  fresh clone builds/tests at version 0.1.0, builds release binaries.