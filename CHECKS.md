# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

- **milestones**: `scripts/check-milestones.sh`
- **cli-usage**: `cargo test --workspace` (chip8-cli/tests/cli.rs: --help exits 0 with usage, bare call fails)
- **core-initial-state**: `cargo test -p chip8-core --test initial_state` (chip8-core/tests/initial_state.rs: Emulator::new() spec state — pc 0x200, zeroed regs/memory/display, VIP-behaviour Quirks defaults)
- **load-rom**: `cargo test -p chip8-core --test load_rom` (chip8-core/tests/load_rom.rs: bytes copied at 0x200, pc=0x200 per CHIP-8 spec; >3584-byte ROM rejected with state untouched)
- **fontset**: `cargo test -p chip8-core --test fontset` (chip8-core/tests/fontset.rs: standard 4x5 font 0..F at 0x050..0x0A0 per Cowgod spec; first/last glyph bytes checked)
- **cls**: `cargo test -p chip8-core --test cls` (chip8-core/tests/cls.rs: CLS 00E0 blanks all 64*32 display pixels per Cowgod spec)