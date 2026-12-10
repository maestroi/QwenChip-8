# ARCHITECTURE.md — CHIP-8 emulator (simplest structure that reaches the goal)
## Layout (code exists — bootstrap done; workspace = chip8-core + chip8-cli, std-only, ed. 2021)
- `chip8-core/src/lib.rs` (450 lines): emulation state, opcode dispatch, quirk flags, scripted-input parser. No I/O, no deps.
- `chip8-cli/src/main.rs` (95 lines): args, ROM load, headless loop writing a 64x32 P6 PPM, `--input` playback; `--tui` is a stub returning Err.
- Tests: `chip8-core/tests/*.rs` (36 files, libtest, opcode-level) + `chip8-cli/tests/*.rs` (run the real binary).
- Checks: `verify.sh`, `scripts/check-milestones.sh` (M1–M9), `scripts/evidence.sh`, `scripts/ci.sh`. Reference data: `roms/*.ch8` (git-ignored), `roms/ref/*.ppm` goldens, `roms/inputs/*.txt`, ratchets `evidence.min`/`goldens.min`/`quirks-ratchet.min`.
## What should change (one line each)
- `chip8-core/src/lib.rs`: fix 5-quirks result screen (rows y16-19, x50-57 differ from quirks.png by 24 px; PLAN 2.12c-iii-d-5d) and re-verify stale 4-flags golden (PLAN 2.12a).
- `chip8-cli/src/main.rs`: implement `--tui` (half-blocks, 1234/QWER/ASDF/ZXCV, Esc, ~60 Hz — M8) and wire `--input` into game runs (M7).
- `scripts/evidence.sh`: pixel-byte count alone is not proof per GOAL — add a golden/reference frame comparison plus a liveness (frame-after-input ≠ frame-before) check.
- `.gitignore`: add `roms/` (GOAL says git-ignored; ACCEPTANCE notes the entry is missing).

## Interfaces (only these cross module boundaries; chip8-cli uses only these, core never depends on the frontend)
```rust
// chip8-core (depends on nothing)
pub const OPS_PER_FRAME: usize = 10;
pub struct Quirks { pub wrap, shift_vf_reset, load_store_inc_i, jump_offset,
                    logical_vf_reset, shift_vy_into_vx: bool }
pub struct Emulator { pub memory: [u8; 4096], pub display: [bool; 64*32], pub v: [u8; 16],
                      pub i: u16, pub pc: u16, pub stack: [u16; 16], pub sp: usize,
                      pub dt: u8, pub st: u8, pub keys: [bool; 16], pub sound: bool,
                      pub quirks: Quirks /* + private rng */ }
impl Emulator { pub fn new() -> Self;
    pub fn load_rom(&mut self, bytes: &[u8]) -> Result<(), String>;
    pub fn step(&mut self);            // one opcode
    pub fn run_frame(&mut self);       // OPS_PER_FRAME opcodes + timer tick
    pub fn clear_display(&mut self); }
pub struct ScriptEvent { pub frame: u64, pub key: u8, pub press: bool }
pub fn parse_key_script(input: &str) -> Result<Vec<ScriptEvent>, String>;
```
