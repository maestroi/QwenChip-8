# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

- **milestones**: `scripts/check-milestones.sh`
- **cli-usage**: `cargo test --workspace` (chip8-cli/tests/cli.rs: --help exits 0 with usage, bare call fails)
- **core-initial-state**: `cargo test -p chip8-core --test initial_state` (chip8-core/tests/initial_state.rs: Emulator::new() spec state — pc 0x200, zeroed regs/memory/display, VIP-behaviour Quirks defaults)