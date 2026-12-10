# ARCHITECTURE.md — CHIP-8 emulator (Rust cargo workspace)

State (2026-12-10, A3): workspace exists with chip8-core (lib/machine/cpu/quirks
stubs; `Machine::frame()` wires the CPU in via `run_cycles(CYCLES_PER_FRAME=10)` —
B2 chose 10 (= 600 IPS at ~60 Hz, GOAL's ~500-700 window; deterministic loop:
one frame = one `tick()` + the fixed budget, observable via `cycles()`) — and cpu executes `00E0`/`0000` plus the A1
group `6XNN`/`7XNN`/`8XY0`/`ANNN`, the A2 flow-control group `1NNN`/`2NNN`/
`00EE`/`BNNN` (BNNN default V0-based, documented in `quirks.rs`) and the A3
conditionals `3XNN`/`4XNN`/`5XY0`/`9XY0` (skip-one-instruction; a 16-level call
stack lives in `Machine`; V0–VF and I registers live in `Machine`, accessors
`v()`/`i()`); remaining opcodes land in Group A) and chip8-cli
(main/headless: `--frames N --screenshot out.ppm`), plus
`scripts/evidence.sh`, `evidence.min` and `tests/refs/{ibm-logo,corax+}.png`. Module
boundaries below unchanged; the interface block lists a subset of the accessors Machine
currently exposes (see NOTES.md).

## Modules

```
Cargo.toml            # workspace: members = chip8-core, chip8-cli; no external deps
chip8-core/src/       # library crate (emulator core)
  lib.rs              # re-exports; #![deny(unsafe_code)]
  cpu.rs              # opcode execution, V/VF registers, memory, stack, PC
  quirks.rs           # Quirks bitflags + documented defaults (games play correctly)
  machine.rs          # 64x32 framebuffer, timers (~60Hz), keypad, beep flag; step/tick loop
chip8-cli/src/
  lib.rs              # pub mods headless/tui so tests/ can call them (B1 1/2); bin stays main.rs
  main.rs             # arg parsing, deterministic frame/tick model for --frames
  tui.rs              # --tui: unicode half-block render, raw terminal, Esc restore;
                      #   pub fn key_to_chip8(b: u8) -> Option<u8> (QWERTY->VIP grid);
                      #   run() wires stdin bytes -> set_key + auto-release (B1 2/2)
  headless.rs         # --frames/--screenshot PPM writer, --input keys.txt parser
scripts/evidence.sh   # ratchet: writes .git/openloop-evidence/{frame.ppm,evidence.txt}
evidence.min          # single number, only ever raised
```

One job each: `cpu` executes one opcode; `quirks` holds the toggle flags; `machine` owns
state, timers, input and advances one frame; `tui`/`headless` only render or drive.

## Interfaces (core <-> cli)

```rust
// chip8-core
pub struct Machine { /* vram, stack, regs, keypad, timers, quirks */ }
impl Machine {
    pub fn new(rom: &[u8], quirks: Quirks) -> Self;
    pub fn run_cycles(&mut self, cycles: u32);      // execute up to `cycles` (FX0A may block)
    pub fn tick(&mut self);                         // timers + keypad decay (~60 Hz)
    pub fn frame(&mut self);                        // tick + fixed CYCLES_PER_FRAME budget (B2)
    pub fn cycles(&self) -> u64;                    // instructions actually executed (B2)
    pub fn screen(&self) -> &[[bool; 64]; 32];      // pixels
    pub fn set_key(&mut self, key: u8, pressed: bool);
    pub fn beep(&self) -> bool;                     // flag only, no sound
}
#[derive(Default)] pub struct Quirks { pub shift: bool, pub load_store_inc: bool, /* ... */ }
// chip8-cli: reads Machine::screen/set_key/frame only; core never imports cli.
// chip8-cli/src/tui.rs: pub fn key_to_chip8(b: u8) -> Option<u8>
//   (QWERTY-left -> VIP grid: 1234->123C, QWER->456D, ASDF->789E, ZXCV->A0BF;
//    br8kout paddles 'a'->7/'d'->9; Esc/other bytes -> None). run() wires it:
//    each byte -> set_key(k,true); per-key hold counters auto-release after
//    KEY_HOLD_FRAMES=30 frames (stuck-key guard; auto-repeat keeps held keys).
```

## Dependency direction

`chip8-cli` -> `chip8-core` only. Core is std-only, no terminal/IO, fully testable headless.

## Tests, checks, reference data

- Unit tests: `chip8-core/src` (`#[cfg(test)]`) and `chip8-core/tests/`; opcode tests vs
  hand-computed cases; integration test in `chip8-cli/tests/` for --frames/PPM output.
- `keys.txt`: documented in README; lines `<frame> <key> <press|release>`; example committed
  at `tests/keys/br8kout.txt` (paddle A/D) for the alive-check evidence.
- Checks: `./verify.sh` (fmt, build, test, clippy, then scripts/evidence.sh); evidence ratchet
  in `evidence.min` + `scripts/evidence.sh`; real output pasted into `NOTES.md`.
- Reference data: `roms/` fixtures (test ROMs 2/3/4 must show pass screens; 5 is a non-goal).
  Upstream reference images live in `tests/refs/` (ibm-logo, corax+; GPL-3.0,
  upstream-only, licence note in `tests/refs/README.md`); flags reference still to come.