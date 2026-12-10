# Plan archive (finished increments moved out of PLAN.md)

## Phase 0a — Wire the first end-to-end run (do this first; nothing exists yet)

- [x] [wire] Workspace scaffold — today no ROM can run because nothing is built. Create root
  `Cargo.toml` (workspace members `chip8-core` + `chip8-cli`, version 0.1.0),
  `chip8-core/src/lib.rs` (module declarations only) and `chip8-cli/src/main.rs` (placeholder).
  Command that must pass: `cargo build --workspace && ls target/debug/chip8-cli` exits 0, and
  `sh verify.sh` exits 0 with real build/test output (the bootstrap pass becomes a real gate);
  commit `Cargo.lock`. `scripts/checks/m1.sh` then reports PASS on its own once the runner exists.
  Paste the real output into NOTES.md.
- [x] [wire] chip8-core state — `chip8-core/src/memory.rs` (4 KB RAM, fontset at 0x050, ROM loaded
  at 0x200) and `chip8-core/src/screen.rs` (64x32 framebuffer: `pixel`, `set`, `clear`), plus the
  `Quirks` struct fields from ARCHITECTURE.md in `chip8-core/src/quirks.rs`. Thin slice only: the
  per-module unit tests and the rest of each module's API are the Phase 1 increments. Command that
  must pass: `cargo build --workspace` exits 0 and `sh verify.sh` exits 0.
- [x] [wire] chip8-core executes `00E0` — `chip8-core/src/emulator.rs`: `Emulator::new(rom, quirks)`
  wiring memory/screen and `step()` decoding `00E0` (CLS) and `0000` (nop), returning cycles
  consumed. Command that must pass: `cargo build --workspace` exits 0; the CLS ROM run in the next
  increment is what proves it end to end.
