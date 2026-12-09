# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

- **milestones**: `scripts/check-milestones.sh`
- **cli-usage**: `cargo test --workspace` (chip8-cli/tests/cli.rs: --help exits 0 with usage, bare call fails)
- **core-initial-state**: `cargo test -p chip8-core --test initial_state` (chip8-core/tests/initial_state.rs: Emulator::new() spec state — pc 0x200, zeroed regs/memory/display, VIP-behaviour Quirks defaults)
- **load-rom**: `cargo test -p chip8-core --test load_rom` (chip8-core/tests/load_rom.rs: bytes copied at 0x200, pc=0x200 per CHIP-8 spec; >3584-byte ROM rejected with state untouched)
- **fontset**: `cargo test -p chip8-core --test fontset` (chip8-core/tests/fontset.rs: standard 4x5 font 0..F at 0x050..0x0A0 per Cowgod spec; first/last glyph bytes checked)
- **cls**: `cargo test -p chip8-core --test cls` (chip8-core/tests/cls.rs: CLS 00E0 blanks all 64*32 display pixels per Cowgod spec)
- **step-run-frame**: `cargo test -p chip8-core --test wiring` (chip8-core/tests/wiring.rs: step() executes 00E0 + advances pc by 2, unknown opcodes ignored, pc wraps at 0xFFF, run_frame() = OPS_PER_FRAME=10 ops)
- **control-flow**: `cargo test -p chip8-core --test control_flow` (chip8-core/tests/control_flow.rs: 1NNN jump sets pc=NNN; 2NNN pushes next-instr address then jumps; 00EE pops pc from stack — Cowgod spec)
- **draw**: `cargo test -p chip8-core --test draw` (chip8-core/tests/draw.rs: DxyN XORs sprite at I onto screen at (Vx,Vy), VF=1 on collision (pixel flips 1->0), clips at screen edges — Cowgod spec)
- **headless-cli**: `cargo test -p chip8-cli --test headless` (chip8-cli/tests/headless.rs: --frames/--screenshot exits 0 writing a 64x32 P6 PPM — exact 13-byte header + 6144 RGB bytes; missing rom exits nonzero)
- **headless-logo-run**: `cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8` (exit 0, 6157-byte PPM; frame stays blank until draw 1.8 lands; needs local roms/)
- **evidence-ratchet**: `scripts/evidence.sh` (runs roms/1-chip8-logo.ch8 60 frames headless, saves frame.ppm + evidence.txt under .git/openloop-evidence/, exit 1 when non-blank pixel-byte count < evidence.min ratchet; needs local roms/)