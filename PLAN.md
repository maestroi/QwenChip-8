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

Ruling on shape: the old single "bootstrap to the first real end-to-end run" increment spanned the
workspace, three core modules, the CLI and the evidence script — far more than one focused change.
It is split into the five increments below, which together are the thinnest path through every
module. They subsume the Phase 1 scaffold + headless-CLI + evidence-v0 increments, so those items
are not repeated in Phase 1; the per-module unit tests still follow there.

- [x] [wire] Workspace scaffold — today no ROM can run because nothing is built. Create root
  `Cargo.toml` (workspace members `chip8-core` + `chip8-cli`, version 0.1.0),
  `chip8-core/src/lib.rs` (module declarations only) and `chip8-cli/src/main.rs` (placeholder).
  Command that must pass: `cargo build --workspace && ls target/debug/chip8-cli` exits 0, and
  `sh verify.sh` exits 0 with real build/test output (the bootstrap pass becomes a real gate);
  commit `Cargo.lock`. `scripts/checks/m1.sh` then reports PASS on its own once the runner exists.
  Paste the real output into NOTES.md.

- [x] [wire] chip8-core state — `chip8-core/src/memory.rs` (4 KB RAM, fontset at 0x050, ROM loaded
  at 0x200) and `chip8-core/src/screen.rs` (64x32 framebuffer: `pixel`, `set`, `clear`), plus the
  `Quirks` struct fields from ARCHITECTURE.md in `chip8-core/src/quirks.rs`. Thin slice only: the
  per-module unit tests and the rest of each module's API are the Phase 1 increments. Command that
  must pass: `cargo build --workspace` exits 0 and `sh verify.sh` exits 0.

- [x] [wire] chip8-core executes `00E0` — `chip8-core/src/emulator.rs`: `Emulator::new(rom, quirks)`
  wiring memory/screen and `step()` decoding `00E0` (CLS) and `0000` (nop), returning cycles
  consumed. Command that must pass: `cargo build --workspace` exits 0; the CLS ROM run in the next
  increment is what proves it end to end.

- [x] [wire] chip8-cli headless + PPM — `chip8-cli/src/main.rs` flags `--frames N`,
  `--screenshot out.ppm`, positional ROM path; `chip8-cli/src/headless.rs` runs N frames with a
  fixed instruction budget per frame and writes PPM P6. Command that must then pass:
  `printf '\x00\xe0' > /tmp/opencode/cls.ch8 && target/debug/chip8-cli --frames 60 --screenshot
  /tmp/opencode/cls.ppm /tmp/opencode/cls.ch8` exits 0 and writes a 64x32 P6, all black; then
  `sh verify.sh` exits 0. Paste the real output into NOTES.md. (First end-to-end: input → what the
  user sees.)

- [x] [wire] `scripts/evidence.sh` v0 — headless run saves the per-check files `<check>.ppm` /
  `<check>.ref.ppm` / `<check>.txt` plus the aggregate `frame.ppm`/`evidence.txt` GOAL.md names into
  `$(git rev-parse --git-dir)/openloop-evidence/`, compares against the recorded reference when one
  exists, and ratchets `evidence.min` (raise, never lower); verify.sh already invokes it when
  present. Command that must pass: `sh scripts/evidence.sh` exits 0 and `sh verify.sh` exits 0 with
  the evidence output. Paste the real output into NOTES.md.

## Phase 0 — Measurement and pipeline (before any feature work)

- [x] [checks] `scripts/checks/run.sh` — runner: executes every `scripts/checks/m*.sh`, prints
  `Mn: PASS|FAIL`, keeps a `known-open.txt` of milestones not yet met; exits 0 iff no
  non-known-open check fails. This is where progress gets measured. (Done 2026-12-10;
  TDD test `scripts/test_run_checks.sh`; empty checks dir → exit 0 "nothing to measure yet".)
- [x] [checks] `scripts/checks/m1.sh` per ACCEPTANCE (M1: `cargo build` + binary exists). Must
  currently report FAIL — that is the honest baseline. (Done 2026-12-10; the baseline assumption
  is stale — the binary already exists from Phase 0a, so the honest report is PASS, not FAIL.
  TDD test `scripts/test_m1.sh`; can-fail proven in a no-Cargo.toml sandbox → exit 1.)
- [x] [checks] `scripts/checks/m2.sh` per ACCEPTANCE (M2: IBM-logo frame is 64x32, non-blank,
  matches the recorded reference). Currently FAIL. (Done 2026-12-10; honest baseline: the check
  exists and reports FAIL "blank" — the emulator cannot draw sprites yet and no reference exists.
  TDD test `scripts/test_m2.sh`: passes only on a non-blank frame matching its reference (sandbox),
  fails on the real blank frame; M2 listed in known-open.txt so run.sh stays green.)
- [ ] [checks] `scripts/checks/m3.sh` per ACCEPTANCE (M3: CHIP-8-logo frame matches golden).
  Currently FAIL.
- [ ] [checks] `scripts/checks/m4.sh` (M4: corax+/flags/quirks final frames 100% pixel-match vs
  reference). Currently FAIL.
- [ ] [checks] `scripts/checks/m5.sh` (M5: keypad frame with scripted presses differs from without
  and matches reference). Currently FAIL.
- [ ] [checks] `scripts/checks/m6.sh` (M6: beep-ROM pass screen matches reference). Currently FAIL.
- [ ] [checks] `scripts/checks/m7.sh` (M7: game headless golden match + proof of life via
  `--input`). Currently FAIL.
- [ ] [checks] `scripts/checks/m8.sh` (M8: `--tui` timed run exits cleanly, no crash). Currently
  FAIL.
- [ ] [checks] `scripts/checks/m9.sh` (M9: `sh verify.sh` exits 0 with evidence output). Currently
  FAIL.

## Phase 1 — Walking skeleton (end-to-end through every module)

Target state: `chip8-cli --frames 60 --screenshot out.ppm <rom>` exits 0 and writes a 64x32 PPM P6;
`--tui` prints the screen once. One increment per ARCHITECTURE.md module, each with a unit test.
(The workspace scaffold, the headless-CLI/PPM increment and `scripts/evidence.sh` v0 are built in
Phase 0a — do not repeat them here; this phase adds the remaining modules and their unit tests.)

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
- [ ] [cli] `chip8-cli/src/tui.rs` minimal: `--tui` renders the framebuffer once as ASCII
  (#/space) and exits 0. Verify: run on the fixture, screen text appears. (Real TUI in Phase 2.)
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
- [ ] [cli] `tui.rs` key mapping: 1234/QWER/ASDF/ZXCV → keys 0x0..0xF as a pure table function.
  Test: mapping table unit test.
- [ ] [cli] `tui.rs` raw mode: std-only `stty raw -echo` subprocess around key reading, restored
  with `stty sane` on exit; no unsafe, no crates. Exercised by the Phase 4 [ux] run.
- [ ] [cli] `tui.rs` loop: ~60 Hz pacing via `std::time`, Esc exits cleanly, prints instruction
  rate. Verify: `--tui` on the fixture, Esc → exit code 0.
- [ ] [cli] MVP headless game frame: `chip8-cli --frames 600 --screenshot out.ppm roms/br8kout.ch8`
  exits 0 and gives a non-blank gameplay frame; record that frame as br8kout's golden under
  `.git/openloop-evidence/` (Phase 4 records danm8ku's too). Paste the real output into NOTES.md.
- [ ] [cli] MVP proof of life: a later frame of the same ROM with `--input keys.txt` (paddle moves +
  a shot) DIFFERS from the frame before it; `checks/m7.sh` flips to PASS; paste the real output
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
- [ ] M4c quirks — shift: the 8XY6/8XYE variant behind `Quirks::shift`, with a unit test
  reproducing it; rerun `roms/5-quirks.ch8` (mismatch may not grow).
- [ ] M4c quirks — load_store_inc: FX55/FX65 incrementing I behind `Quirks::load_store_inc`, with a
  unit test reproducing it; rerun `roms/5-quirks.ch8`.
- [ ] M4c quirks — jump_offset: the BNNN variant behind `Quirks::jump_offset`, with a unit test
  reproducing it; rerun `roms/5-quirks.ch8`.
- [ ] M4c quirks — vf_reset: behind `Quirks::vf_reset`, with a unit test reproducing it; rerun
  `roms/5-quirks.ch8`.
- [ ] M4c quirks — wrap/clip: DxyN clipping behind `Quirks::wrap`, with a unit test reproducing it;
  rerun `roms/5-quirks.ch8`.
- [ ] M4c quirks — defaults: set `Quirks::test_suite_defaults()` to the values the suite documents
  so the ROM reaches its documented all-pass screen; rerun `roms/5-quirks.ch8` and paste the real
  output into NOTES.md.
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

- [ ] M7 hardening: record the golden frames for `roms/danm8ku.ch8` too and confirm it is non-blank
  with proof of life via `keys.txt` (a frame after scripted input differs from the frame before it);
  paste the real output into NOTES.md.
- [ ] M7 check: `checks/m7.sh` PASS on both games (br8kout + danm8ku) against their golden frames;
  paste the real output into NOTES.md.
- [ ] M8 measure: run `chip8-cli --tui roms/br8kout.ch8` and record instructions/s (target
  500–700), the 60 Hz delay-timer accuracy and the Esc exit behaviour; document the measured numbers
  in NOTES.md.
- [ ] M8 check: `checks/m8.sh` (timed run, clean exit, no crash) PASS, including an over-SSH run;
  paste the real output into NOTES.md.
- [ ] [ux] Terminal-play report: a tester plays both games over SSH end to end and reports frame
  rate, key latency, and quit behaviour in NOTES.md.
- [ ] M9 evidence: `scripts/evidence.sh` compares every recorded reference (pixel-match percentage)
  and saves frame.ppm + evidence.txt into `$(git rev-parse --git-dir)/openloop-evidence/`; it raises
  `evidence.min` only, never lowers it. Verify: `sh scripts/evidence.sh` exits 0; paste the real
  output into NOTES.md.
- [ ] M9 check: `sh verify.sh` exits 0 with that evidence output (verify.sh already invokes
  evidence.sh) and `checks/m9.sh` PASS; paste the real output into NOTES.md.
- [ ] [devops] CI pipeline (moved here from the top of the plan: process overhead must not queue
  ahead of the product working — GOAL.md/MVP-first rule 1): create `.github/workflows/ci.yml`
  running `sh verify.sh` from a fresh checkout. Verify: the workflow file is committed and
  `sh verify.sh` exits 0 locally.
- [ ] [devops] Fresh-clone build: `scripts/fresh-clone.sh` clones the repo into /tmp/opencode and
  runs verify.sh there. Verify: `sh scripts/fresh-clone.sh` → verify.sh exits 0 with real
  build/test output; paste it into NOTES.md.
- [ ] [devops] Version pin: a check that both crates' `Cargo.toml` carry the same pinned `0.1.0`.
  Verify: the check exits 0 (and fails on a mismatch).
- [ ] Final measurement: `scripts/checks/run.sh` reports M1–M9 all PASS with nothing left in
  known-open.txt; paste the real output into NOTES.md.
- [ ] Final housekeeping: `git status` clean of `target/` and reference frames (ignored, never
  committed); finished PLAN items archived to PLAN-archive.md.
- [ ] [ux] Final acceptance walkthrough: a tester re-runs every ACCEPTANCE.md check like a user and
  signs off in NOTES.md.
