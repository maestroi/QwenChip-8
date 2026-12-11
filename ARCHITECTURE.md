# ARCHITECTURE

No code exists yet (fresh bootstrap: only `roms/`, `verify.sh`, docs). Planned structure:

## Modules (cargo workspace: `chip8-core` + `chip8-cli`)
- `chip8-core` (lib, zero I/O, zero deps): the CHIP-8 emulator — CPU, memory, display, timers, keypad state.
- `chip8-cli` (bin, depends on chip8-core): argument parsing, headless runner + PPM writer, TUI (ROM list, game view, terminal restore), ROM metadata (title/keys/speed).
- Terminal handling: one small crate (crossterm) or std-only; core stays pure.

## Interfaces (chip8-core → chip8-cli)
```rust
// chip8-core
pub struct Chip8 { /* pc, mem, v[16], stack, i, delay, sound, screen[64][32] */ }
impl Chip8 {
    pub fn new(rom: &[u8]) -> Result<Chip8, RomError>;
    pub fn step(&mut self) -> Result<(), RomError>;      // one instruction
    pub fn screen(&self) -> &[[bool; 64]; 32];           // framebuffer
    pub fn set_key(&mut self, key: u8, pressed: bool);   // hex 0..F
    pub fn delay_timer(&self) -> u8;
    pub fn sound_timer(&self) -> u8;
}
pub enum RomError { TooShort, Invalid }                  // Display: one line, no panic

// chip8-cli
pub struct KeyInput { pub frame: u32, pub key: char, pub pressed: bool } // parsed from --keys file
```

## Dependencies (one way only)
- `chip8-cli` → `chip8-core`. Core never sees the terminal, files, or CLI args; ROM bytes come in as `&[u8]`.
- Core logic never depends on the frontend; the frontend never reimplements emulation.

## Tests / checks / reference data
- `chip8-core/tests/`: opcode unit tests (opcodes, timers, quirks off by default).
- `chip8-cli/tests/`: headless integration tests — run a fixture N frames, assert screenshot pixels (IBM logo, checkmarks, keypad grid, paddle motion).
- `chip8-cli` unit tests: arg parsing, keys.txt parsing, ROM metadata table (Br8kout 7 inst/frame, Danm8ku 1000, default 15).
- Reference data: ROMs in `roms/` (provenance `roms/LICENSES.md`); expected screens per `REFERENCES.md` (fetched URLs, not vendored).
- Checks: `./verify.sh` → fmt check, build, test, clippy `-D warnings`; CI on push/PR; release on `v*` tag.
