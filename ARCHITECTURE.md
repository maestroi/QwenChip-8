# ARCHITECTURE — qwenchip-8: Rust workspace, chip8-core (lib) + chip8-cli (bin). No code exists yet (bootstrap); all below to be created.
Existing: roms/+LICENSES.md keep (fixtures = source of truth); verify.sh keep (gate); .gitignore change: add /target/; scripts/evidence.sh create before feature work.
Root Cargo.toml: members ["chip8-core","chip8-cli"], resolver 2, edition 2021, zero deps (offline build).

Modules — one job each:
- chip8-core (cpu.rs, quirks.rs): pure emulation — CPU state (V, 4K mem, stack, I, PC, timers, keys[16], beep flag), all opcodes, configurable quirks whose defaults make the roms/ games play correctly. No I/O.
- chip8-cli (main.rs, render.rs, tui.rs, input.rs): frontend only — args; headless --frames/--screenshot PPM + --input keys.txt scripted key events; --tui half-block render, raw-mode keys, Esc restores terminal.

Interfaces (the only cross-module surface):
```rust
pub struct Quirks { shift: bool, load_store_inc: bool, jump_offset: bool, vf_reset: bool, wrap: bool, clip: bool }
impl Quirks { pub fn game_defaults() -> Quirks }
pub struct Cpu; // private fields
impl Cpu {
    pub fn new(rom: &[u8], quirks: Quirks) -> Cpu;
    pub fn step(&mut self);                    // one instruction
    pub fn tick(&mut self, dt_ms: u32);        // ~60 Hz timers (+step)
    pub fn framebuffer(&self) -> [[bool; 64]; 32];
    pub fn set_key(&mut self, key: u8, pressed: bool);
    pub fn beep(&self) -> bool;
}
pub struct KeyScript { events: Vec<(u32 /*frame*/, u8 /*key*/, bool /*pressed*/)> }
pub fn parse_key_script(p: &Path) -> io::Result<KeyScript>;
pub fn write_ppm(p: &Path, fb: &[[bool; 64]; 32]) -> io::Result<()>;
pub fn run_headless(rom: &[u8], frames: u32, s: Option<&KeyScript>, ppm: &Path) -> io::Result<()>;
pub fn run_tui(rom: &[u8], q: Quirks) -> io::Result<()>; // Esc exits, terminal restored
```
Dependency rule: chip8-cli → chip8-core only; chip8-core depends on nothing (std-only, no unsafe).
Tests: opcode/quirk units in chip8-core/tests/ (synthetic ROM arrays); PPM/keys.txt integration in chip8-cli/tests/.
Reference data + checks: roms/ + LICENSES.md; evidence ratchet scripts/evidence.sh + evidence.min → .git/openloop-evidence/ (raise-only), run from verify.sh.