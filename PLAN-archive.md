# Plan archive (finished increments moved out of PLAN.md)

## Top priority — wire the real ROM end to end (lead ruling 2026-12-10, re-run same day)

- [x] [core] Gate prerequisite 1 of 3 (chip8-cli package; = the WS1b item below — NOTES.md
  ground truth: "package(s) `chip8-cli` not found in workspace"): add `"chip8-cli"` to
  `members` in the root `Cargo.toml`; create `chip8-cli/Cargo.toml` (bin `chip8-cli` 0.1.0,
  path dep on `chip8-core`) and `chip8-cli/src/main.rs` whose `main()` prints
  `chip8-cli <CARGO_PKG_VERSION>`; add `chip8-cli/tests/version.rs` asserting the built
  binary's stdout contains `0.1.0` — it cannot pass before the crate exists, so it goes green
  only by this one change (answers the QA rejection: no test that passes on pre-change code).
  Verify: `cargo build --workspace && ./verify.sh` exits 0.
- [x] [core] Gate prerequisite 2 of 3 (emulation core; = the WS2/WS3/WS4 items below —
  NOTES.md: no emulation code exists yet): `chip8-core/src/machine.rs` — `Machine::new(rom,
  quirks)` loads the ROM at base 0x200 with a blank 64x32 `screen()` and `frame()`/`tick()`
  counters (one unit test); then `chip8-core/src/cpu.rs` — `run_cycles` advancing PC plus
  `00E0` clear and `0000` nop (one unit test with hand-computed bytes); then
  `chip8-core/src/quirks.rs` — `Quirks` with `Default` wired into `Machine::new` (one unit
  test). One file per change; `./verify.sh` exits 0 after each.
- [x] [cli] Gate prerequisite 3 of 3 (headless path + evidence; = the WS5 / ibm-logo
  reference / WS8 items below — NOTES.md: "cannot open scripts/evidence.sh"):
  `chip8-cli/src/headless.rs` + arg parsing in `chip8-cli/src/main.rs` for
  `--frames N --screenshot out.ppm` writing a P3 PPM from `Machine::screen()`; commit the
  upstream reference `tests/refs/ibm-logo.png` (Timendus suite, GPL-3.0 licence note per
  GOAL.md); `scripts/evidence.sh` runs the headless command, compares pixel-match against
  that reference, writes `.git/openloop-evidence/{frame.ppm,evidence.txt}` and ratchets
  `evidence.min`. Verify: `cargo run -p chip8-cli -- --frames 1 --screenshot
  /tmp/opencode/skel.ppm roms/1-chip8-logo.ch8` exits 0 with PPM magic and
  `sh scripts/evidence.sh && echo OK` prints OK.
- [x] [core] WS-WIRE gate (lead 2026-12-10): the real ROM cannot run end to end — the
  components are unbuilt/unwired (no `chip8-cli` package, no emulation code, no evidence
  script). Wire them with the one-change increments below, in this order: WS1b
  (`chip8-cli/Cargo.toml`, `chip8-cli/src/main.rs`) → WS2 (`chip8-core/src/machine.rs`) →
  WS3 (`chip8-core/src/cpu.rs`) → WS4 (`chip8-core/src/quirks.rs`) → WS5
  (`chip8-cli/src/headless.rs` + arg parsing in `main.rs`) → commit `tests/refs/ibm-logo.png`
  (the references item placed just before WS8) → WS8 (`scripts/evidence.sh` +
  `evidence.min`). Then run `cargo build --workspace && cargo run -p chip8-cli -- --frames 10
  --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` (exit 0, PPM magic) and
  `sh scripts/evidence.sh && echo OK`; paste both real outputs into NOTES.md. Until this
  passes, TUI (WS6/WS9), scripted input (WS7), CI, fresh-clone and all conformance work wait.

## Phase 0 — Devops near the start (so every later increment is measured)

- [x] [core] WS1a (first half of the failed WS1, pulled up because NOTES.md attempt 1
  failed with "no Cargo.toml"): create root `Cargo.toml` — `[workspace]` with
  `members = ["chip8-core"]`, `resolver = "2"` — plus `chip8-core/Cargo.toml`
  (lib, name `chip8-core`, version 0.1.0, edition 2021, zero dependencies) and
  `chip8-core/src/lib.rs` containing `#![deny(unsafe_code)]` and one minimal public
  item (e.g. `pub const VERSION: &str = env!("CARGO_PKG_VERSION");`; re-exports come
  with machine.rs/cpu.rs later). Verify: `./verify.sh` exits 0 ("PASS: format, build,
  tests, clippy"; evidence step skipped while `scripts/evidence.sh` is absent).
- [x] [core] WS1b (second half of the failed WS1): add `"chip8-cli"` to `members` in the
  root `Cargo.toml`, create `chip8-cli/Cargo.toml` (bin, name `chip8-cli`, version
  0.1.0, zero dependencies) and `chip8-cli/src/main.rs` whose `main` prints the version
  via `env!("CARGO_PKG_VERSION")`. Verify: `cargo build --workspace && ./verify.sh`
  exits 0 with both crates built.

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] WS2 machine state: `chip8-core/src/machine.rs` — `Machine::new(rom, quirks)`
  loads the ROM into memory (base address documented; confirm against the Timendus suite
  upstream docs and adjust if the ROMs expect another base), blank 64x32 `screen()`,
  `tick()`/`frame()` counters. Verify: one unit test (screen is 64x32 blank; ROM bytes are
  in memory at the documented base). (Done as Gate prereq 2, 2026-12-10 — duplicate item;
  base 0x200 confirmed against the ref CHIP-8 doc; verified in NOTES.md 2026-12-10.)
- [x] [core] WS3 cpu stub: `chip8-core/src/cpu.rs` — PC advance plus `00E0` (clear) and
  `0000` (nop) executed via `run_cycles`. Verify: one unit test with hand-computed bytes
  (a pixel is set, then cleared by `00E0`). (Done as Gate prereq 2, 2026-12-10 — duplicate
  item; `chip8-core/tests/cpu.rs` covers both opcodes + PC advance, verified in NOTES.md.)
