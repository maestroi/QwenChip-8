# ARCHITECTURE — qwenchip-8: Rust workspace, chip8-core (lib) + chip8-cli (lib+bin). Phase 0 skeleton landed 2026-12-11 (see NOTES.md).
Existing: roms/+LICENSES.md keep (fixtures = source of truth); verify.sh keep (gate); .gitignore has /target/; scripts/evidence.sh + evidence.min exist (minimal ratchet; M4 extends).
Root Cargo.toml: members ["chip8-core","chip8-cli"], resolver 2, edition 2021, zero deps (offline build). Cargo.lock committed.

Modules — one job each:
- chip8-core (cpu.rs, quirks.rs): pure emulation — CPU state (V, 4K mem, stack, I, PC, timers, keys[16], beep flag), all opcodes, configurable quirks whose defaults make the roms/ games play correctly. No I/O.
- chip8-cli (lib.rs, main.rs, render.rs, tui.rs, input.rs): frontend only — args; headless --frames/--screenshot PPM + --input keys.txt scripted key events; --tui half-block render, raw-mode keys (via stty), Esc restores terminal. Exposed as lib + bin so integration tests can import render/input/tui (added 2026-12-11; boundary unchanged otherwise).

Interfaces (the only cross-module surface):
```rust
pub struct Quirks { pub shift: bool, pub load_store_inc: bool, pub jump_offset: bool, pub vf_reset: bool, pub wrap: bool, pub clip: bool } // fields pub (2026-12-11) so callers can vary them; defaults documented in quirks.rs
impl Quirks { pub fn game_defaults() -> Quirks }
pub struct Cpu; // private fields
impl Cpu {
    pub fn new(rom: &[u8], quirks: Quirks) -> Cpu;
    pub fn step(&mut self);                    // one instruction
    pub fn tick(&mut self, dt_ms: u32);        // ~60 Hz timers (+step)
    pub fn framebuffer(&self) -> [[bool; 64]; 32];
    pub fn set_key(&mut self, key: u8, pressed: bool);
    pub fn beep(&self) -> bool;
    // read-only state getters, added 2026-12-11: tests and future checks need
    // to observe registers/timers without side channels (ARCHITECTURE owner:
    // skeleton increment; rationale in NOTES.md)
    pub fn regs(&self) -> [u8; 16];
    pub fn i(&self) -> u16;
    pub fn pc(&self) -> u16;
    pub fn delay_timer(&self) -> u8;
    pub fn sound_timer(&self) -> u8;
}
pub struct KeyScript { events: Vec<(u32 /*frame*/, u8 /*key*/, bool /*pressed*/)> }
impl KeyScript { pub fn events(&self) -> &[(u32, u8, bool)]; } // added 2026-12-11, same reason
pub fn parse_key_script(p: &Path) -> io::Result<KeyScript>; // format fixed 2026-12-11: lines "<frame> <hex key 0-F> <press|release>", '#' comments/blank ignored
pub fn write_ppm(p: &Path, fb: &[[bool; 64]; 32]) -> io::Result<()>;
pub fn run_headless(rom: &[u8], frames: u32, s: Option<&KeyScript>, ppm: &Path) -> io::Result<()>;
pub fn run_tui(rom: &[u8], q: Quirks) -> io::Result<()>; // Esc exits, terminal restored
```
Dependency rule: chip8-cli → chip8-core only; chip8-core depends on nothing (std-only, no unsafe).
Tests: opcode/quirk units in chip8-core/tests/ (synthetic ROM arrays); PPM/keys.txt integration in chip8-cli/tests/.
Reference data + checks: roms/ + LICENSES.md; evidence ratchet scripts/evidence.sh + evidence.min → .git/openloop-evidence/ (raise-only), run from verify.sh.