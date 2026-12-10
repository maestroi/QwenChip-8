# ARCHITECTURE.md

Current state (verified): no Rust code — no Cargo.toml, no src/, no scripts/evidence.sh. Present: roms/ (7 test ROMs + br8kout + danm8ku + LICENSES.md), verify.sh (fail-closed gate: fmt→build→test→clippy→evidence), GOAL/ACCEPTANCE/TOOLS docs.
What should change: scaffold the workspace (M1); add `target/` to .gitignore (TOOLS.md gotcha); create scripts/evidence.sh + evidence.min ratchet (M3); core+cli are built from scratch (M2, M4–M6).

Simplest structure: cargo workspace, two crates, zero third-party deps (std-only, no unsafe).

chip8-core (lib) — emulation only, no I/O:
- quirks.rs — Quirks struct (shift, load/store inc, jump offset, vF reset, wrap/clip); test-suite defaults.
- mmu.rs — 4 KB memory, fontset, stack, keypad state, 60 Hz/1 kHz timers, beep flag.
- cpu.rs — fetch/decode/execute the 35 opcodes using mmu+quirks.
- lib.rs — Machine glue + frame access.

chip8-cli (bin) — I/O only:
- main.rs — arg parse: --frames N, --screenshot out.ppm, --input keys.txt, --tui, rom path.
- headless.rs — run N frames, write 64x32 PPM, exit 0.
- script.rs — parse keys.txt (frame number + key press/release), inject into keypad.
- tui.rs — unicode half-block render + keyboard (1234/QWER/ASDF/ZXCV), Esc exits; headless path never touches this.

Interfaces (the only seams):
```rust
// chip8-core
pub struct Quirks { shift: bool, load_inc: bool, store_inc: bool, jump_off: bool,
                     v0_reset: bool, clip: bool } // Default() = test-suite defaults
pub struct Machine { /* mmu, cpu, timers, keypad, beep */ }
impl Machine {
    pub fn new(rom: &[u8]) -> Self;
    pub fn set_quirks(&mut self, q: Quirks);
    pub fn key(&mut self, k: u8, pressed: bool);   // 0x0..0xF
    pub fn tick(&mut self, cycles: u32);           // advance timers, run CPU
    pub fn beep(&self) -> bool;
    pub fn framebuffer(&self) -> [u8; 2048];       // 64x32, one byte per pixel
}
// chip8-cli: fn write_ppm(path: &Path, fb: &[u8; 2048]) -> io::Result<()>
```

Dependencies: chip8-cli → chip8-core only. Core never depends on the CLI, terminal, files, or args.
Tests/checks: unit tests in chip8-core/src (opcodes, quirks) + chip8-core/tests integration (built-in mini ROMs, no roms/ files); gate is ./verify.sh + scripts/evidence.sh (POSIX sh/dash). Reference data: golden frame hashes/images under $(git rev-parse --git-dir)/openloop-evidence/, ratchet number in evidence.min (may only rise); ROM provenance in roms/LICENSES.md; ROMs git-ignored, never committed.
