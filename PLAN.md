# PLAN.md — qwenchip-8 (CHIP-8 emulator, Rust workspace `chip8-core` + `chip8-cli`)

## How to read this plan (rules that govern every increment)

1. **Order**: walking skeleton first (thinnest path through *every* module in ARCHITECTURE.md,
   input → what the user sees, end to end on day one) → MVP (real programs run headless and are
   playable in the intended frontend: the terminal over SSH) → deepen correctness and completeness
   milestone by milestone (ACCEPTANCE M2→M6) → polish and exact conformance last (M7 hardening,
   M8 conformance, M9 evidence ratchet).
2. **Measured, not claimed**: Phase 0 builds one check script per ACCEPTANCE milestone *before*
   feature work. Every milestone is PASS/FAIL by command output, never by assertion.
3. **Increment size**: each `- [ ]` is one focused change (~10 min for a small model): one file,
   one module, one opcode group, or one failing test — never a whole subsystem.
4. **Evidence rule (GOAL.md)**: an increment is done only when its verification command's real
   output is pasted into NOTES.md. `verify.sh` (build/test/fmt/clippy, plus `scripts/evidence.sh`
   once it exists) gates every increment; nothing is checked off without it.
5. **Bookkeeping**: finished items are checked and archived to PLAN-archive.md. ROMs in `roms/`
   are tracked and are the source of truth (TOOLS.md); golden/reference frames live under
   `.git/openloop-evidence/` and are never committed. No `unsafe`, no external crates, std-only.
6. **Stall rule** (run 2 burned ~17 h on one M4 quirks bug): if the same deepening increment fails
   3 times in a row, stop patching; write a failing unit test that isolates the exact opcode or
   quirk, record it in NOTES.md, and escalate per the lineage stall rule.

## Phase 0a — Wire the first end-to-end run (do this first; nothing exists yet)

Ruling (this session): no code, no scripts/evidence.sh, no NOTES.md exist (ls + `sh verify.sh`
exit 0 in bootstrap state only — a weak pass proving cargo is on PATH, nothing else). No ROM check
can run today, so there are no failing-check increments yet; the plan's first job is to make the
ROM runnable end to end at all.

- [ ] [wire] Bootstrap to the first real end-to-end run — today no ROM can run because nothing is
  built. Create root `Cargo.toml` (workspace `chip8-core` + `chip8-cli`, version 0.1.0),
  `chip8-core/src/lib.rs` with the thin slice of `memory.rs` + `screen.rs` + `emulator.rs` needed
  to execute `00E0`, `chip8-cli/src/main.rs` + `headless.rs` (flags `--frames N`,
  `--screenshot out.ppm`, PPM P6 writer), and `scripts/evidence.sh` v0 (saves per-check files
  `<check>.ppm` / `<check>.ref.ppm` / `<check>.txt` plus the aggregate `frame.ppm`/`evidence.txt`
  GOAL.md names, into `$(git rev-parse --git-dir)/openloop-evidence/`, ratchet `evidence.min`,
  raise never lower). Command that must then pass:
  `cargo build --workspace && printf '\x00\xe0' > /tmp/opencode/cls.ch8 && target/debug/chip8-cli
  --frames 60 --screenshot /tmp/opencode/cls.ppm /tmp/opencode/cls.ch8` exits 0 and writes a
  64x32 P6; then `sh scripts/evidence.sh` exits 0 and `sh verify.sh` exits 0 with the evidence
  output. Paste the real output into NOTES.md. (Subsumes the Phase 1 scaffold + headless-CLI +
  evidence-v0 increments' first pass; the per-module unit tests still follow in Phase 1.)

## Phase 0 — Measurement and pipeline (before any feature work)

- [ ] [checks] `scripts/checks/run.sh` — runner: executes every `scripts/checks/m*.sh`, prints
  `Mn: PASS|FAIL`, keeps a `known-open.txt` of milestones not yet met; exits 0 iff no
  non-known-open check fails. This is where progress gets measured.
- [ ] [checks] `scripts/checks/m1.sh`, `m2.sh`, `m3.sh` per ACCEPTANCE (M1: `cargo build` + binary
  exists; M2: IBM-logo frame is 64x32, non-blank, matches recorded reference; M3: CHIP-8-logo frame
  matches golden). All three must currently report FAIL — that is the honest baseline.
- [ ] [checks] `scripts/checks/m4.sh`, `m5.sh`, `m6.sh` (M4: corax+/flags/quirks final frames 100%
  pixel-match vs reference; M5: keypad frame with scripted presses differs from without and matches
  reference; M6: beep-ROM pass screen matches reference). Currently FAIL.
- [ ] [checks] `scripts/checks/m7.sh`, `m8.sh`, `m9.sh` (M7: game headless golden match + proof of
  life via `--input`; M8: `--tui` timed run exits cleanly, no crash; M9: `sh verify.sh` exits 0
  with evidence output). Currently FAIL.

## Phase 1 — Walking skeleton (end-to-end through every module)

Target state: `chip8-cli --frames 60 --screenshot out.ppm <rom>` exits 0 and writes a 64x32 PPM P6;
`--tui` prints the screen once. One increment per ARCHITECTURE.md module, each with a unit test.

- [ ] [core] Cargo workspace scaffold: root `Cargo.toml` (members `chip8-core`, `chip8-cli`,
  version 0.1.0), `chip8-core/src/lib.rs`, `chip8-cli/src/main.rs` (placeholder). Verify:
  `cargo build --workspace && ls target/debug/chip8-cli`; `checks/m1.sh` flips to PASS; commit
  `Cargo.lock`.
- [ ] [core] `chip8-core/src/memory.rs`: 4 KB RAM, fontset at 0x050, ROM loaded at 0x200. Test:
  ROM bytes readable from 0x200; oversize ROM rejected.
- [ ] [core] `chip8-core/src/screen.rs`: 64x32 framebuffer (`pixel`, `set`, `clear`). Test: set +
  read back; clear blanks all 2048 pixels.
- [ ] [core] `chip8-core/src/quirks.rs`: `Quirks { shift, load_store_inc, jump_offset, vf_reset,
  wrap }` + `test_suite_defaults()`. Test: defaults equal the documented Timendus-suite values
  (final values confirmed against 5-quirks.ch8 in Phase 3).
- [ ] [core] `chip8-core/src/keypad.rs`: 16-key state, `press_key`/`release_key`/`is_pressed` +
  wait-for-key pending flag. Test: press → true, release → false.
- [ ] [core] `chip8-core/src/vm.rs`: V0–VF, I, PC, stack/SP, delay/sound timers, beep_flag; PC
  starts at 0x200. Test: initial state correct.
- [ ] [core] `chip8-core/src/emulator.rs`: `Emulator::new(rom, quirks)` wiring memory/screen/keypad/
  vm; `step()` executing 00E0 (CLS) and 0000 (nop) and returning cycles consumed;
  `timers_tick`/`press_key`/`release_key`/`pixel` per the ARCHITECTURE interface. Test: a CLS step
  clears a set pixel.
- [ ] [cli] `chip8-cli/src/headless.rs` + `main.rs`: flags `--frames N`, `--screenshot out.ppm`,
  positional ROM path; PPM P6 writer; run N frames with a fixed instruction budget per frame.
  Verify: `printf '\x00\xe0' > /tmp/opencode/cls.ch8`;
  `target/debug/chip8-cli --frames 60 --screenshot /tmp/opencode/cls.ppm /tmp/opencode/cls.ch8`
  exits 0 and out.ppm is a 64x32 P6, all black. First end-to-end: input → what the user sees.
- [ ] [cli] `chip8-cli/src/tui.rs` minimal: `--tui` renders the framebuffer once as ASCII
  (#/space) and exits 0. Verify: run on the fixture, screen text appears. (Real TUI in Phase 2.)
- [ ] [core] `scripts/evidence.sh` v0 — GOAL.md requires it before feature work: headless run →
  save frame.ppm + evidence.txt into `$(git rev-parse --git-dir)/openloop-evidence/`, compare
  against the recorded reference when one exists, ratchet `evidence.min` (raise, never lower);
  verify.sh already invokes it when present. Verify: `sh scripts/evidence.sh` exits 0; paste the
  real output into NOTES.md.
- [ ] [ux] Baseline user report: a tester runs `chip8-cli --frames 60 --screenshot out.ppm
  roms/2-ibm-logo.ch8` and `--tui` on the same ROM like a user, and reports what they see (expected:
  blank screen, no crash) and what is missing; report pasted into NOTES.md.

## Phase 2 — MVP: real programs run and are playable

Full opcode set (each increment = one opcode group + unit tests in chip8-core), scripted input,
real timers, real TUI; then the M7-equivalent headless game and M8-equivalent play.

- [ ] [core] `vm.rs`: fetch/decode — big-endian 16-bit instruction at PC, PC += 2. Test.
- [ ] [core] Flow: 00E0, 00EE (RET with stack pop), 1NNN, 2NNN (CALL), BXXX (PC = NNN + V0).
  Tests incl. nested call/ret.
- [ ] [core] Conditional jumps: 3XNN, 4XNN, 5XY0, 9XY0. Tests.
- [ ] [core] Register moves: 6XNN, 7XNN (no carry), ANNN (I = NNN). Tests.
- [ ] [core] 8XY logic: 8XY0, 8XY1, 8XY2, 8XY3. Tests.
- [ ] [core] 8XY arithmetic: 8XY4 (VF = carry), 8XY5 (VF = no-borrow), 8XY7. Tests.
- [ ] [core] 8XY shifts: 8XY6, 8XYE (legacy form first; shift-quirk variant added in Phase 3).
  Tests.
- [ ] [core] Cxnn: deterministic RNG (xorshift32, fixed seed, no external crates). Test: values in
  0..=255 and sequence reproducible.
- [ ] [core] DxyN: XOR sprite draw from I, VF collision flag, wrap-around per test-suite default
  (clip variant in Phase 3). Tests: known sprite lands at known pixels; collision sets VF.
- [ ] [core] FX0A: wait-for-key — step blocks until a key is pressed and returns its code. Test via
  `press_key`.
- [ ] [core] FX15/FX18 (set delay/sound timers), FX1E (I += VX), FX29 (font sprite address). Tests.
- [ ] [core] FX33: BCD split. Test: 255 → 2,5,5 at I, I+1, I+2.
- [ ] [core] FX55/FX65: store/load V0..VX to/from RAM at I (non-incrementing first; increment is a
  Phase 3 quirk). Tests.
- [ ] [core] Timers: `timers_tick(cycles)` decrements delay/sound at 60 Hz; beep_flag raised when
  the sound timer hits 0. Test.
- [ ] [cli] `headless.rs`: frame loop with a cycle budget (~60 Hz); `--input keys.txt` (lines:
  frame number, key, press/release) injected at frame boundaries via `press_key`/`release_key`.
  Test: fixture ROM + script file, frame counter advances.
- [ ] [cli] `tui.rs` render: half-block glyphs (space/▄/▀/█) — pure pixel-pair→char function plus
  the 64x32 → 16x64-cell layout. Unit tests on the mapping.
- [ ] [cli] `tui.rs` input: 1234/QWER/ASDF/ZXCV → keys 0x0..0xF; raw mode via a std-only
  `stty raw -echo` subprocess (restore with `stty sane` on exit); no unsafe, no crates. Test:
  mapping table unit test; raw mode exercised by the Phase 4 [ux] run.
- [ ] [cli] `tui.rs` loop: ~60 Hz pacing via `std::time`, Esc exits cleanly, prints instruction
  rate. Verify: `--tui` on the fixture, Esc → exit code 0.
- [ ] [cli] MVP headless game: `chip8-cli --frames 600 --screenshot out.ppm roms/br8kout.ch8`
  gives a non-blank gameplay frame; a later frame with `--input keys.txt` (paddle moves + a shot)
  DIFFERS from the frame before it (proof of life). `checks/m7.sh` flips to PASS; paste real output
  into NOTES.md.
- [ ] [ux] MVP playtest: a tester plays `roms/br8kout.ch8` and `roms/danm8ku.ch8` in the terminal
  over SSH — keys move paddle/ball, ~60 Hz feel, Esc exits cleanly; keys/timing/bugs reported in
  NOTES.md.

## Phase 3 — Deepening correctness: the test ROMs (ACCEPTANCE M2–M6)

Per milestone: run the ROM headless, dump the frame as ASCII to judge it, record the reference frame
under `.git/openloop-evidence/` (never committed), flip the check.

- [ ] M2 IBM logo: run `roms/2-ibm-logo.ch8 --frames 60 --screenshot`; dump the frame as ASCII and
  confirm centered IBM letter shapes; confirm stability (frame at 30 == frame at 60); record the
  reference; `checks/m2.sh` PASS.
- [ ] M3 CHIP-8 logo: same procedure for `roms/1-chip8-logo.ch8`; `checks/m3.sh` PASS.
- [ ] M4a corax+: run `roms/3-corax+.ch8` to completion; diff the final frame vs reference; on
  mismatch, isolate the first failing opcode with a focused unit test reproducing it, fix, rerun.
  (Stall rule applies.)
- [ ] M4b flags: same procedure for `roms/4-flags.ch8`.
- [ ] M4c quirks — one increment per flag, each with a unit test plus a rerun of
  `roms/5-quirks.ch8`: shift (8XY6/8XYE variant), load_store_inc (FX55/FX65 I increment),
  jump_offset (BNNN variant), vf_reset, wrap/clip (DxyN clipping). Set
  `Quirks::test_suite_defaults()` so the ROM reaches its documented all-pass screen.
- [ ] M4 done: `checks/m4.sh` PASS on all three ROMs (100% pixel match vs reference).
- [ ] M5 keypad: `roms/6-keypad.ch8` with scripted key injection via `--input`; the frame with
  presses differs from the frame without them and matches the reference; record the reference;
  `checks/m5.sh` PASS.
- [ ] M6 beep: `roms/7-beep.ch8` runs to its pass screen vs reference; evidence.txt asserts
  `beep_flag` was raised; `checks/m6.sh` PASS.
- [ ] [ux] Test-suite report: a tester runs all 7 test ROMs headless, compares each final screen
  with the documented upstream pass message (Timendus README), and reports every mismatch in
  NOTES.md.

## Phase 4 — Polish and exact conformance (ACCEPTANCE M7–M9)

- [ ] M7 hardening: record golden frames for `roms/danm8ku.ch8` too; both games non-blank with
  proof of life via keys.txt; `checks/m7.sh` PASS on both.
- [ ] M8 TUI conformance: measure and document instructions/s in the 500–700 range, 60 Hz delay-
  timer accuracy, clean Esc exit, and an over-SSH run; `checks/m8.sh` (timed run, clean exit, no
  crash) PASS.
- [ ] [ux] Terminal-play report: a tester plays both games over SSH end to end and reports frame
  rate, key latency, and quit behaviour in NOTES.md.
- [ ] M9 evidence ratchet: `scripts/evidence.sh` compares every recorded reference (pixel-match
  percentage), raises `evidence.min` only, saves frame.ppm + evidence.txt; `sh verify.sh` exits 0
  with that output pasted into NOTES.md; `checks/m9.sh` PASS.
- [ ] [devops] CI pipeline, fresh-clone build, versioning (moved here from the top of the plan:
  process overhead must not queue ahead of the product working — GOAL.md/MVP-first rule 1):
  create `.github/workflows/ci.yml` (runs `sh verify.sh` from a fresh checkout),
  `scripts/fresh-clone.sh` (clones the repo into /tmp/opencode and runs verify.sh there), and a
  version check that both crates' Cargo.toml carry the same pinned `0.1.0`. Verify:
  `sh scripts/fresh-clone.sh` → verify.sh exits 0 with real build/test output.
- [ ] Final conformance pass: `scripts/checks/run.sh` reports M1–M9 all PASS with nothing in
  known-open.txt; version 0.1.0 pinned in both crates; `git status` clean of `target/` and
  reference frames; finished PLAN items archived to PLAN-archive.md.
- [ ] [ux] Final acceptance walkthrough: a tester re-runs every ACCEPTANCE.md check like a user and
  signs off in NOTES.md.
