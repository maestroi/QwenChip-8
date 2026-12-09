# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

- **milestones**: `scripts/check-milestones.sh`
- **cli-usage**: `cargo test --workspace` (chip8-cli/tests/cli.rs: --help exits 0 with usage, bare call fails)