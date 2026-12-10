# ARCHITECTURE.md — qwenchip-8

Workspace scaffolded (`chip8-core` + `chip8-cli`, Cargo workspace); verify.sh gates
build/test/fmt/clippy and calls scripts/evidence.sh when it exists — no change needed there.

## Modules (cargo workspace, 2 crates)

- **chip8-core** (lib; std-only, no unsafe, zero I/O): `vm.rs` opcodes/V-regs/stack/timers/beep;
  `memory.rs` 4 KB RAM + fontset, ROM at 0x200; `screen.rs` 64x32 framebuffer + XOR sprites;
  `keypad.rs` 16 keys + wait-for-key; `quirks.rs` Quirks (test-suite defaults); `emulator.rs`
  owns them: step loop, scripted-input injection.
- **chip8-cli** (bin; the only I/O): `main.rs` flags `--frames/--screenshot/--input/--tui`;
  `headless.rs` N frames → PPM P6 + keys.txt loading; `tui.rs` half-block render,
  1234/QWER/ASDF/ZXCV keys, ~60 Hz, Esc quits. The crate also exposes a `lib` target
  (`src/lib.rs` → `pub mod headless`) so integration tests can call `headless::run_headless`;
  argv/file I/O stays in `main.rs` only (added with the headless increment; reason in NOTES.md).

## Interfaces

```rust
pub struct Quirks { shift, load_store_inc, jump_offset, vf_reset, wrap: bool }
pub struct Emulator { pub screen: Screen, pub beep_flag: bool }
impl Emulator {
    pub fn new(rom: &[u8], quirks: Quirks) -> Result<Self, MemoryError>;
    pub fn step(&mut self) -> u32;               // one instruction; cycles consumed
    pub fn timers_tick(&mut self, cycles: u32);
    pub fn press_key(&mut self, key: u8);        // 0..=0xF
    pub fn release_key(&mut self, key: u8);
    pub fn pixel(&self, x: u8, y: u8) -> bool;
}
```

chip8-cli → chip8-core only; core never touches files/terminal (ROMs are `&[u8]` in).
`Emulator::new` returns `Result<Self, MemoryError>` (updated with the emulator slice):
`Memory::load_rom` already rejects oversize ROMs, so the constructor must propagate that
failure rather than panic or ignore it.

## Tests, checks, reference data

Unit tests: `#[cfg(test)]` in chip8-core; ROM checks via headless CLI. `scripts/evidence.sh`:
headless run → frame.ppm + evidence.txt into `$(git rev-parse --git-dir)/openloop-evidence/`,
compare vs recorded reference, ratchet `evidence.min`; verify.sh already invokes it. Golden
frames recorded there, never committed. ROMs in `roms/` (git-ignored per GOAL.md but currently
tracked — treat as source of truth; new ROMs need `roms/LICENSES.md` entries). No external crates.
