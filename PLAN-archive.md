# Plan archive (finished increments moved out of PLAN.md)

## Phase 0 — Walking skeleton (thinnest path through every module)

- [x] Skeleton: every module in ARCHITECTURE.md exists and the thinnest
  end-to-end path runs — a ROM goes input → core → framebuffer → user-visible
  output both headless (PPM) and in the TUI. Files: root `Cargo.toml`
  (members `chip8-core`, `chip8-cli`), `chip8-core/src/cpu.rs` +
  `chip8-core/src/quirks.rs`, `chip8-cli/src/main.rs` + `render.rs` +
  `input.rs` + `tui.rs`, `scripts/evidence.sh`. (check: `cargo build
  --workspace && ./target/debug/chip8-cli --frames 30 --screenshot
  /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test -s
  /tmp/opencode/skeleton.ppm && sh scripts/evidence.sh`)
