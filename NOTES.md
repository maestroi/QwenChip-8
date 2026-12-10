- [openloop] attempt 1 on "[devops] CI workflow: add `.github/workflows/ci.yml` (checkout → `./verify.sh`:" failed: cargo 1.100.1 (3acc79c0c 2026-11-05) | rustc 1.100.1 (20ddd0171 2026-11-25) | FAIL: no Cargo.toml — the workspace (chip8-core + chip8-cli per GOAL.md) has not been bootstrapped yet
- [openloop] attempt 1 on "[core] Prerequisite for the CI increment below (this is WS1 from Phase 1, pulled up" failed: QA rejected the change: QA modified files, so the change is no longer the one that passed verify.sh

## WS1a — workspace bootstrap (2026-12-10)
- Created root Cargo.toml ([workspace], members=["chip8-core"], resolver="2"), chip8-core/Cargo.toml (lib 0.1.0, edition 2021, zero deps), chip8-core/src/lib.rs (#![deny(unsafe_code)], pub const VERSION). Added /target/ and *.ppm to .gitignore.
- TDD: chip8-core/tests/version.rs written first; before the crate existed `cargo test --workspace` → "error: could not find `Cargo.toml`". Proved the test can fail on a wrong value: with version temporarily 0.0.0 it panicked "left: \"0.0.0\" right: \"0.1.0\""; restored 0.1.0 → ok.
- `cargo test --workspace` tail: "test version_matches_documented_workspace_version ... ok / test result: ok. 1 passed; 0 failed".
- `./verify.sh` tail: "== PASS: format, build, tests, clippy" (exit=0). Note: clippy printed an environment warning about the incremental-compilation session lock dir (sandbox target dir), not a code warning; gate still exits 0.
- verify-gate in CHECKS.md is now actually green; no new CHECKS.md bullet added (no new ground-truth check beyond verify.sh itself).
