# PLAN.md — CHIP-8 emulator (qwenchip-8)

Order of attack: **devops first → walking skeleton (every module, end to end) → milestone
checks built early (measured, not claimed) → MVP (real games playable in the TUI) →
deepen correctness/completeness milestone by milestone → polish and exact conformance last.**

Rules for every increment below:
- One focused change a small model can finish in ~10 minutes: one file, or one failing
  test that the change fixes. Never a whole subsystem.
- Done = a real command was run and its actual output pasted into NOTES.md (GOAL.md
  evidence rule). A colour count alone proves nothing; wherever a reference exists,
  compare against it and ratchet the match.
- `./verify.sh` stays green from M1 on. No `unsafe`, no external emulation crates,
  std-only, nothing built committed. Non-goals stay non-goals: no sound output (beep
  flag only), no quirks-ROM chase, no SUPER-CHIP, no GUI, no debugger UI.
- `evidence.min` is a ratchet: raise it, never lower it.

## Top priority — Group A opcodes A6a→A9c: the games' root cause (lead run 2026-12-10, third pass)

Wiring is DONE — do NOT re-wire: WS-WIRE2 (`Machine::frame()` → `cpu::run_cycles`,
`chip8-core/src/machine.rs`) is finished and archived (PLAN-archive.md). Ground truth
measured once today (outputs in CHECKS.md): `sh scripts/evidence.sh` exits 0 ("OK:
pixel-match 87.74% >= evidence.min 87.74%"). `1-chip8-logo.ch8` RENDERS (exit 0, P3,
520 lit px at 10 frames — M2's frame criterion met, weakly: pixel count only).
`2-ibm-logo.ch8` vs `tests/refs/ibm-logo.png`: ours 230 lit / ref 349, overlap 230,
extra 0 — the logo glyphs render, the text line is MISSING (119 ref px, rows 9–21;
needs FX29/A9a + whatever A1–A9 missed → A10a). `3-corax+.ch8` vs
`tests/refs/corax+.png` at 60 frames: ours 541 / ref 711, overlap 527 — partial
(D2 territory, after MVP). Games: `br8kout.ch8` 30 frames = 13 lit px (title not
drawn), `danm8ku.ch8` = 0 lit px (blank; C1 diagnoses). flags compare cannot run
(`tests/refs/flags.png` not committed); m5/m6 cannot run (no `scripts/checks/*.sh`,
no `tests/keys/*.txt`); loop checks m2–m7 fail only because the check scripts do not
exist yet (Phase 2 items). Root cause of the game failures: Group A opcodes A6a–A9c
are nops in `cpu.rs`. Order of attack: A6a→A9c, then A10a; TUI (WS6a/b), scripted
input (WS7), check scripts and conformance queue behind the first rendered GAME frame.


## Phase 0 — Devops near the start (so every later increment is measured)

(CI workflow + fresh-clone moved to Phase 5 by the lead ruling 2026-12-10: devops waits
behind the WS-WIRE gate and the MVP path — both had already failed before the workspace
existed.)


## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

Goal: `chip8-cli --frames N --screenshot out.ppm ROM` and `chip8-cli --tui ROM` run end to
end through Cargo.toml → core (lib/cpu/quirks/machine) → cli (main/tui/headless) → screen,
even though the ROM does not fully render yet. One module per increment.

(The WS1 bootstrap duplicate is removed — covered by WS1a [x] + WS1b; the old "ignore build
output" item is done: `.gitignore` already carries `/target/` and `*.ppm`, commit 8c10d0d.)


(Group A — the opcodes the test ROMs need — moved here from Phase 3 by the lead
2026-12-10: unimplemented opcodes are the root cause of every blank frame and of all six
failing checks m2–m7, so CPU work precedes TUI, check-script and conformance items. Note:
A5/A10a/A10b cite `scripts/checks/m2.sh`/`m3.sh`, which the Phase 2 items below create —
until then verify with the direct headless commands plus a pixel-match against
`tests/refs/`, never a colour/pixel count alone.)

### Group A — the opcodes the test ROMs need (IBM logo is the first real program)

- [x] [core] A4a drawing default: `DXYN` arm in `chip8-core/src/cpu.rs` implementing the
  chosen default — start coords wrap `&63`/`&31`, sprite body clips at the screen edge,
  XOR into video memory, VF=1 on any cleared pixel — with the default documented in the
  arm's doc comment; add the default-only tests (draw at edges, collision sets VF, no
  wrap_clip) to `chip8-core/tests/a4.rs`. Resume from the NOTES.md A4 handoff (drafted
  `tests/a4.rs` + DXYN arm, red: 1 passed/7 failed). Verify: unit tests. (Done 2026-12-10:
  `chip8-core/tests/a4.rs`, 6 tests — expected pixels read from the ROM's own sprite data
  per the `.8o` trace; red re-proven on old code "FAILED. 0 passed; 6 failed", green
  "ok. 6 passed; 0 failed". `2-ibm-logo.ch8` now renders: 230 lit px, overlap=230/extra=0
  vs `tests/refs/ibm-logo.png` (match 94.19% at 10 frames). Evidence stopgap re-paired to
  `2-ibm-logo.ch8` (was blank-contaminated `1-chip8-logo.ch8`); ratchet ROSE 82.96→87.74.
  See NOTES.md.)
- [x] [core] A4b drawing quirk: wire the already-declared `wrap_clip` quirk
  (`chip8-core/src/quirks.rs`) into the `DXYN` arm in `chip8-core/src/cpu.rs` so the body
  wraps instead of clipping when set — one edit there plus `pub(crate)` on the `Machine`
  quirks field in `chip8-core/src/machine.rs`; add the wrap_clip test to
  `chip8-core/tests/a4.rs`. Verify: unit tests. (Done 2026-12-10: `tests/a4.rs` +3 wrap_clip
  tests, red on old code "FAILED. 6 passed; 3 failed", green "ok. 9 passed; 0 failed". The
  DXYN arm reads the quirk via the existing public `Machine::quirks()` accessor — no
  `pub(crate)` field change needed, smaller diff than the plan wording. See NOTES.md.)
- [x] [core] A5a fontset bytes: in `Machine::new` (`chip8-core/src/machine.rs`) write the
  16-char 0–F font (5 bytes/char, 80 bytes) into memory 0x050–0x09F before the ROM loads at
  0x200 — base 0x050 and the exact glyph bytes are already confirmed in the NOTES.md A5
  handoff (do not re-investigate; no ROM-base adjustment needed). Write
  `chip8-core/tests/a5.rs` first (the aborted attempt left no file — git is clean):
  glyph-byte asserts '0' @0x050 = F0 90 90 90 F0, 'F' @0x09B = F0 80 F0 80 80, and that
  ROM bytes at 0x200 are untouched. Verify: `cargo test -q -p chip8-core --test a5` green
  and `./verify.sh` PASS (font is text infrastructure — `1-chip8-logo.ch8` still renders
  its own artwork at 0x250 per the NOTES.md A5 handoff; `scripts/checks/m2.sh` does not
  exist yet, so verify with direct commands per the Group A note above). (Done 2026-12-10:
  font const table in `Machine::new` before ROM copy; `tests/a5.rs` 3 tests red on old code
  "FAILED. 1 passed; 2 failed", green "ok. 3 passed; 0 failed". Re-recorded the stale WS2
  golden `machine.rs::rom_is_loaded_at_documented_base` (asserted all-below-0x200 blank —
  pre-font state) to exclude the font range; see NOTES.md. verify.sh PASS, logo 520 lit px
  unchanged.)
- [x] [core] A5b font drawable: add one integration test to `chip8-core/tests/a5.rs` that
  runs `A050` (ANNN → I=0x050) + `D005` (DXYN x=0 y=0 n=5) on a fresh `Machine` and
  asserts the drawn pixels equal glyph '0' (F0 90 90 90 F0) — proving the A5a font is
  usable for text. Verify: `cargo test -q -p chip8-core --test a5` green, `./verify.sh` PASS.
  (Done 2026-12-10: test-only increment, no source change — `font_glyph_zero_draws_at_origin_matches_reference`
  proves existing A5a+A4a behaviour; green "ok. 4 passed; 0 failed" immediately, red
  re-proven on deliberately corrupted glyph '0' byte in machine.rs — "FAILED ... pixel
  (x=0, y=4) must match glyph '0' byte 0xF0, left: false right: true", restored via git
  checkout. verify.sh PASS, ratchet 87.74% unchanged. See NOTES.md.)
- [x] [core] A6a bitwise logic: `8XY1`, `8XY2`, `8XY3` in `cpu.rs`. Verify: unit tests per opcode. (Done 2026-12-10: new arm in `chip8-core/src/cpu.rs` guarded `matches!(op & 0x000F, 1..=3)` — the selector is the LOW nibble of `8XY1/2/3`, first attempt matched literal `0x8001..0x8003` and stayed a nop, caught by the red test. `chip8-core/tests/a6.rs` 5 tests, expected values from the Timendus guide (loop cache): Vx = Vx OR/AND/XOR Vy, Vy unaffected, VF untouched. Red on old code "FAILED. 0 passed; 5 failed" (left: 12 = nop), green "ok. 5 passed; 0 failed". Stale golden re-recorded in the same increment: `tests/a1.rs::op_8xy1_is_still_a_nop_until_a6a` asserted 8XY1 was a nop (our own pre-A6a output) → `op_8xy1_or_after_a6a` with a discriminating case (0x08 OR 0x03 = 0x0B, not nop 0x08, not copy 0x03). verify.sh PASS, ratchet 87.74% unchanged. See NOTES.md.)
- [x] [core] A6b add/sub arithmetic: `8XY4`, `8XY5`, `8XY7` with the VF carry/borrow flags.
  Verify: unit tests per opcode. (Done 2026-12-10: new arm in `chip8-core/src/cpu.rs`
  guarded `matches!(op & 0x000F, 4 | 5 | 7)` — 8XY4 Vx+=Vy with VF=carry, 8XY5 Vx-=Vy and
  8XY7 Vx=Vy-Vx with VF=1 when no borrow (Timendus guide values, loop cache). New
  `chip8-core/tests/a6b.rs` 7 tests written FIRST: red on old code "FAILED. 1 passed;
  6 failed" (left: 12 = untouched nop), green "ok. 7 passed; 0 failed"; workspace 18 suites
  ok; verify.sh PASS, ratchet 87.74% unchanged (no ROM trace uses 8XY4/5/7 yet). No stale
  golden referenced these opcodes (grep clean). See NOTES.md.)
- [x] [core] A6c shifts: `8XY6`, `8XYE` with VF flags. Verify: unit tests. (Done 2026-12-10:
  new arm in `chip8-core/src/cpu.rs` guarded `matches!(op & 0x000F, 6 | 0xE)` — Vx >>= 1 /
  <<= 1, VF = the bit shifted out (LSB/MSB captured before the shift, flag written last so
  it wins when x==F); Y ignored — modern CHIP-48/SUPER-CHIP default per the Timendus guide
  in the loop cache; the VIP VX:=VY-then-shift variant is the `shift` quirk, left for D1.
  New `chip8-core/tests/a6c.rs` 7 tests written FIRST: red on old code "FAILED. 1 passed;
  6 failed" (the 1 passing = PC-advance, nops advance PC too), green "ok. 7 passed; 0
  failed"; workspace 19 suites ok, 0 failed; `./verify.sh` exit 0 → "== PASS: format,
  build, tests, clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged). No stale golden referenced 8XY6/8XYE (grep clean). See NOTES.md.)
- [x] [core] A6d random: `CXNN`. Verify: unit test. (Done 2026-12-10: new arm in
  `chip8-core/src/cpu.rs` `0xC000..=0xCFFF` → Vx = random & NN; random source is a
  deterministic xorshift32 in `Machine::next_rand()` (machine.rs, fixed seed
  0x2545F491 — documented: games need variety, not entropy; deterministic keeps
  headless/test runs reproducible). New `chip8-core/tests/a6d.rs` 5 tests written
  FIRST: red on old code "FAILED. 1 passed; 4 failed" (mask/zero/variation asserts
  fail on the nop, e.g. "left: 240 right: 0" — 0xF0 = untouched 0xFF pre-set; the 1
  passing = PC-advance, nops advance PC too), green "ok. 5 passed; 0 failed";
  workspace 20 suites ok, 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build,
  tests, clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged). No stale golden outside the new a6d.rs (grep clean per the
  LESSONS scoping rule). No CHECKS.md bullet (unit tests only). See NOTES.md.)
- [x] [core] A7a timers and beep flag registers: `FX15` (set delay), `FX18` (set
  sound/beep flag), `FX07` (read delay) in `cpu.rs`. Verify: unit test (delay set/read,
  `beep()` reflects FX18). (Done 2026-12-10: `delay_timer`/`sound_timer` fields + the
  ARCHITECTURE-declared `beep()` accessor (`sound_timer > 0`, flag only) in
  `chip8-core/src/machine.rs`; new `0xF000..=0xFFFF if matches!(op & 0x00FF, 0x07|0x15|0x18)`
  arm in `cpu.rs` (Timendus guide: FX07 reads delay into VX, FX15/FX18 store VX; no
  instruction reads the sound timer). New `chip8-core/tests/a7a.rs` 7 tests written FIRST:
  red on old code + state stub "FAILED. 2 passed; 5 failed" (e.g. "left: 0 right: 42",
  beep "left: false right: true"; the 2 passing are guards), green "ok. 7 passed; 0 failed";
  workspace 21 suites ok, 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests,
  clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%" (ratchet
  unchanged; no committed ROM trace exercises the timers yet). No stale golden (grep clean).
  See NOTES.md.)
- [x] [core] A7b timer decay: timer decay in `Machine::tick()` at ~60 Hz. Verify: unit
  test (frames tick the delay timer down). (Done 2026-12-10: `tick()` in
  `chip8-core/src/machine.rs` now does `delay_timer`/`sound_timer` =
  `saturating_sub(1)` (clamp at 0, never wrap — Timendus guide in the loop cache);
  `frame()` already calls `tick()` once, so one frame = one ~60 Hz decay step. New
  `chip8-core/tests/a7b.rs` 5 tests written FIRST: red on old code "FAILED. 0 passed;
  5 failed" (e.g. "decay must clamp at 0 ... left: 2 right: 0" — no decay), green "ok.
  5 passed; 0 failed"; workspace 22 suites "test result: ok", 0 FAILED; `./verify.sh`
  exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet" + "OK: pixel-match
  87.74% >= evidence.min 87.74%" (ratchet unchanged; no committed ROM trace exercises
  decay yet). No stale golden: machine.rs/wire.rs only assert tick/frame counters, a7a
  uses run_cycles (no tick) — grep clean. No CHECKS.md bullet (unit tests only). See
  NOTES.md.)
- [x] [core] A8a keypad polling: `EX9E`/`EXA1` polling the machine keypad in `cpu.rs`.
  Verify: unit test driving `set_key`. (Done 2026-12-10: `keypad: [bool; 16]` +
  `set_key` (out-of-range keys ignored) in `chip8-core/src/machine.rs`; new arm
  `0xE000..=0xEFFF if matches!(op & 0x00FF, 0x9E | 0xA1)` in `chip8-core/src/cpu.rs`
  — low-byte selector, low nibble of Vx picks the key, EX9E skips when pressed /
  EXA1 when not — Timendus guide in the loop cache. New `chip8-core/tests/a8a.rs`
  9 tests written FIRST: red on old code (parent + keypad stub, no cpu arm) "FAILED.
  5 passed; 4 failed" (e.g. "EX9E must skip ... left: 516 right: 518" — nop, and
  "nop: V0 = 255"), green "ok. 9 passed; 0 failed"; workspace 23 suites "test
  result: ok", 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests,
  clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged; no committed ROM trace exercises the keypad yet). No stale
  golden: grep E09E/E0A1/EX9E/EXA1/set_key across tests/cli/scripts/CHECKS.md was
  empty. No CHECKS.md bullet (unit tests only). See NOTES.md.)
- [x] [core] A8b wait-for-key: `FX0A` blocking wait-for-key. Verify: unit test driving
  `set_key`. (Done 2026-12-10: `waiting_key: bool` field in `chip8-core/src/machine.rs`;
  new arm `0xF000..=0xFFFF if op & 0x00FF == 0x0A` in `chip8-core/src/cpu.rs` — a key
  already held completes it immediately (lowest-numbered held key wins, documented
  tie-break), else PC rewinds over the FX0A and `run_cycles` halts until a key is held
  (timers keep decaying via `tick()`/`frame()`) — Timendus guide in the loop cache
  ("blocks ... unless a key is pressed ... timers still decreased while waiting"). New
  `chip8-core/tests/a8b.rs` 7 tests written FIRST: red on parent "FAILED. 0 passed;
  7 failed" (e.g. "must block ... left: 520 right: 512" — nop runs PC past, and
  "V1 = 0"), green "ok. 7 passed; 0 failed"; workspace 24 suites "test result: ok",
  0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence
  ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%" (ratchet unchanged; no
  committed ROM trace exercises FX0A yet). No stale golden: grep F00A/FX0A across
  tests/cli/scripts/CHECKS.md matched only this increment's a8b.rs. No CHECKS.md
  bullet (unit tests only). See NOTES.md.)
- [ ] [core] A9a I-register I/O: `FX1E` (I += VX), `FX29` (sprite point). Verify: unit tests.
- [ ] [core] A9b BCD: `FX33`. Verify: unit test.
- [ ] [core] A9c load/store: `FX55`/`FX65` with the documented increment default.
  Verify: unit tests.
- [ ] [core] A10a IBM logo and pass text: with A1–A9 in, `2-ibm-logo.ch8` shows the logo
  and its documented text line (fix whatever A1–A9 missed). Observed 2026-12-10: logo
  glyphs render (ours 230 / ref 349, overlap 230, extra 0) but the text line is missing
  (119 ref px, rows 9–21) — likely FX29 (A9a). Verify:
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/m3.ppm roms/2-ibm-logo.ch8`
  + binarized overlap compare vs `tests/refs/ibm-logo.png` (missed→0, extra stays 0);
  direct command until `scripts/checks/m3.sh` exists (Group A note).
- [ ] [core] A10b IBM-logo evidence: wire `m3.sh` to the committed upstream reference
  `tests/refs/ibm-logo.png` (never capture a golden from our own output — LESSONS.md) and
  raise `evidence.min` to the measured pixel-match. Verify:
  `sh scripts/checks/m3.sh && sh scripts/evidence.sh && echo OK`.
- [ ] [ux] UX after Group A: a tester reads the `2-ibm-logo.ch8` screenshot (logo + text
  line) in a terminal or viewer and confirms it matches the upstream-documented output;
  report pasted into NOTES.md.

- [ ] [check] Commit the upstream reference screen flags (same upstream-only rule as the
  ibm-logo item): Timendus suite `pictures/flags`, GPL-3.0, licence note per GOAL.md — as
  `tests/refs/flags.png`. Verify: `ls tests/refs/`; paste output.
- [x] [devops] WS8 evidence v0 (GOAL.md: create before any feature work, and BEFORE the TUI
  so the ratchet exists from the first frames): `scripts/evidence.sh` runs the WS5 command on
  `roms/1-chip8-logo.ch8`, writes `.git/openloop-evidence/{frame.ppm,evidence.txt}`, and
  fails when the measured number is worse than `evidence.min`. Metric: pixel-match against
  the committed upstream reference `tests/refs/ibm-logo.png` (Timendus suite picture,
  GPL-3.0, license note per GOAL.md) as soon as it exists; pixel count only as a labelled
  stopgap until then (GOAL.md: a pixel/colour count alone is never proof). Create
  `evidence.min` with the measured value. Verify: `sh scripts/evidence.sh && echo OK` prints
  OK, and `./verify.sh` picks it up automatically (verify.sh already runs it when present);
  paste real output.
- [ ] [cli] WS7 scripted input stub: `--input keys.txt` in headless mode — lines
  `<frame> <key> <press|release>` applied via `Machine::set_key` before that frame.
  Verify: a run with a keys file that presses a key exits 0 (diff check comes with M5).
- [ ] [cli] WS6a TUI rendering: `chip8-cli/src/tui.rs` — `--tui` renders the framebuffer as
  unicode half-block lines (` `/`▄`/`▀`/`█`) to stdout, one frame per tick. Verify: run
  `--tui` in a real terminal, the frame renders; paste the transcript.
- [ ] [cli] WS6b TUI raw mode and clean exit: raw terminal via `stty` subprocess in `tui.rs`
  (std-only, no crates), Esc exits cleanly and restores the terminal. Verify: run in a real
  terminal, Esc restores the prompt; paste the transcript.
- [ ] [ux] WS9 skeleton walkthrough: a tester runs `--tui roms/1-chip8-logo.ch8` in a real
  terminal over SSH, presses Esc, and reports whether the terminal is restored and what was
  drawn; report pasted into NOTES.md.

## Phase 2 — Milestone checks early (progress measured, not claimed)

One small check script per ACCEPTANCE.md milestone, built now; each fails until its
milestone lands. Each is `scripts/checks/mN.sh`: runs the acceptance command, asserts the
criterion, prints PASS/FAIL.

- [ ] [check] M1 check: `scripts/checks/m1.sh` — `cargo build --workspace` and
  `./verify.sh` both exit 0 ("PASS: format, build, tests, clippy"). Verify: `sh scripts/checks/m1.sh`.
- [ ] [check] M2 check: `scripts/checks/m2.sh` — headless run of `roms/1-chip8-logo.ch8`
  exits 0, PPM magic present, pixel count above a committed threshold (ratchet). Verify: run it.
- [ ] [check] M3 check: `scripts/checks/m3.sh` — headless screenshot of `roms/2-ibm-logo.ch8`
  compared against the committed upstream reference `tests/refs/ibm-logo.png` (Timendus
  suite, GPL-3.0; committed in Phase 1 ahead of WS8) or the upstream-documented pass text;
  prints a match percentage. Verify: run it (fails until M3).
- [ ] [check] M4 check: `scripts/checks/m4.sh` — headless screenshots of `roms/3-corax+.ch8`
  and `roms/4-flags.ch8` compared against the documented pass output from
  github.com/Timendus/chip8-test-suite. Verify: run it (fails until M4).
- [ ] [check] M5 check: `scripts/checks/m5.sh` — two headless `br8kout.ch8` runs with
  `tests/keys/br8kout.txt` pressing A or D between frames; the paddle region must differ
  (alive-check per GOAL.md); plus a printed prompt for the human `--tui` confirmation.
  Verify: run it (fails until M5).
- [ ] [check] M6 check: `scripts/checks/m6.sh` — same pattern for `danm8ku.ch8`: title
  frame non-blank, frame after a scripted key differs from the frame before it. Verify: run it.
- [ ] [check] M7 check: `scripts/checks/m7.sh` — `sh scripts/evidence.sh && echo OK` prints
  OK; then temporarily lower `evidence.min` and confirm the script FAILS (the ratchet is
  real), restore the value. Verify: run it; paste output.
- [ ] [check] Evidence naming (lead ruling 2026-12-10): every `scripts/checks/mN.sh` writes
  `.git/openloop-evidence/mN.ppm` (+ `mN.ref.ppm` when a reference exists, `mN.txt` for the
  text report) per LESSONS.md; `scripts/evidence.sh` keeps GOAL.md's `frame.ppm` /
  `evidence.txt` (GOAL.md outranks LESSONS.md). Verify: `sh scripts/checks/m2.sh` then
  `ls "$(git rev-parse --git-dir)/openloop-evidence/"`; paste output.

## Phase 3 — MVP: real programs run; the user can actually play both games

(Group A moved to the top of the plan by the lead 2026-12-10 — see the wiring increment and
Group A above Phase 1; opcodes are the root cause of every blank frame.)

### Group B — Br8kout plays (M5)

- [ ] [cli] B1 TUI key mapping: map terminal keys to the CHIP-8 0–F keypad (Br8kout paddle
  is A and D per `roms/LICENSES.md`), press/release via `set_key`, Esc reserved for exit.
  Verify: in `--tui`, a key visibly changes state; Esc restores the terminal.
- [ ] [core] B2 deterministic frame loop: one frame = one `tick()` (60 Hz timers) + a fixed
  number of `run_cycles` tuned toward GOAL's ~500–700 IPS; document the chosen value.
  Verify: unit test that N frames execute a predictable cycle count.
- [ ] [core] B3 scripted paddle input: commit `tests/keys/br8kout.txt` (A/D press/release
  frames); headless frames before/after input differ in the paddle region. Verify:
  `sh scripts/checks/m5.sh` prints PASS; paste output.
- [ ] [ux] UX after Group B: a tester plays Br8kout with `cargo run -p chip8-cli -- --tui
  roms/br8kout.ch8` over SSH: title screen, a key starts play, paddle slides with A/D, ball
  bounces, bricks disappear, score changes, Esc restores the terminal; report pasted in.

### Group C — Danm8ku plays (M6)

- [ ] [core] C1 opcode gaps Danm8ku hits: run it headless, find the one failing opcode or
  behaviour, fix it (one opcode per increment; repeat this item only if more than one gap).
  Observed 2026-12-10: `--frames 30` renders 0 lit px (fully blank — title never drawn;
  br8kout renders 13, so it is not a blank-frame wiring fault). Verify: unit test for the
  fixed behaviour + headless run showing title pixels.
- [ ] [core] C2 scripted input for Danm8ku: commit `tests/keys/danm8ku.txt` (start key +
  movement); title frame non-blank, frame after input differs. Verify:
  `sh scripts/checks/m6.sh` prints PASS; paste output.
- [ ] [ux] UX after Group C: a tester plays Danm8ku with `--tui roms/danm8ku.ch8`: title,
  starts on a key press, ship moves and shoots, bullets appear; Esc restores the terminal;
  report pasted in NOTES.md.

MVP is reached when both games are playable in the TUI and `m5.sh`/`m6.sh` pass with real
pasted output.

## Phase 4 — Deepen correctness and completeness, milestone by milestone

- [ ] [core] D1 quirks defaults chosen and documented (GOAL constraint): settle
  shift / load-store increment / jump-with-offset / vF-reset / wrap-clip defaults to a
  baseline that makes `roms/` play correctly (start: standard, all off; change only with
  evidence); document in `quirks.rs` doc comments. Verify: re-run `m2.sh`, `m3.sh`,
  `m5.sh`, `m6.sh` — all still PASS.
- [ ] [docs] D1b README section for the quirks defaults: state the settled defaults and
  their rationale (P1 expands this into the full README). Verify: the section matches the
  `quirks.rs` doc comments; paste the section.
- [ ] [core] D2 corax+ (3) passes: run `sh scripts/checks/m4.sh`, diff against the
  upstream-documented result, fix each opcode edge case it finds as its own increment
  (e.g. shift VF behaviour, `BNNN`, `FX55`/`FX65`). Verify: `m4.sh` reports corax+ PASS.
- [ ] [core] D3 flags (4) passes: with the D1 defaults, `4-flags.ch8` shows its documented
  pass screen; adjust defaults only if the games in `roms/` break (they win over the flags
  ROM's preference). Verify: `m4.sh` reports flags PASS.
- [ ] [core] D4 beep tracking: `7-beep.ch8` sets and clears the beep flag via `FX18`;
  flag only, no sound (GOAL non-goal). Verify: one unit test + headless run of `7-beep.ch8`.
- [ ] [core] D5 keypad ROM sanity (`6-keypad.ch8`, not required): key matrix polling works
  through `set_key`; one integration test. Verify: headless run with a keys file shows
  pressed-key output.
- [ ] [core] D6 timing measured: count executed instructions per wall-second in headless
  mode and tune the cycles-per-frame value into GOAL's ~500–700 IPS with ~60 Hz timers.
  Verify: paste the measured IPS numbers into NOTES.md.
- [ ] [check] Strengthen the weak checks — m2/m3/m4 pixel-match ratchet (moved below the MVP,
  lead 2026-12-10: exact conformance comes after a playable product): make each script assert
  a pixel-match percentage against its committed reference as a ratchet (mismatch may not
  grow; lower it as fixes land). Verify: `sh scripts/checks/m3.sh` prints a match percentage;
  paste output.
- [ ] [check] Strengthen the weak checks — m5/m6 regions (moved below the MVP, lead
  2026-12-10): m5/m6 keep the alive-check but assert the documented screen regions. Verify:
  `sh scripts/checks/m5.sh` runs the region assertion (fails until M5); paste output.
- [ ] [ux] UX after Phase 4: a tester runs `--tui` on every required ROM (`1`–`4`,
  `br8kout`, `danm8ku`), reads the pass screens, plays both games again, and reports any
  visual or input anomaly; report pasted into NOTES.md.

## Phase 5 — Polish and exact conformance (last)

- [ ] [docs] P1 README: usage (`--tui`, `--frames N`, `--screenshot`, `--input`), the
  `keys.txt` syntax `<frame> <key> <press|release>` with an example, the quirks defaults
  and rationale, and a pointer to `roms/LICENSES.md`. Verify: README commands actually run.
- [ ] [docs] P2 committed key scripts: `tests/keys/br8kout.txt` and `tests/keys/danm8ku.txt`
  exist, are referenced by the README and by `m5.sh`/`m6.sh`. Verify: `m5.sh` and `m6.sh`
  run from a clean state.
- [ ] [devops] CI workflow (moved behind the WS-WIRE gate and the MVP path, lead 2026-12-10 —
  it failed twice before the workspace existed): add `.github/workflows/ci.yml` (checkout →
  `./verify.sh`: fmt, build, test, clippy, evidence ratchet). `./verify.sh` has been green
  since WS1a; record the real run in NOTES.md.
- [ ] [devops] fresh-clone script (moved with CI; P4 below needs it): add
  `scripts/fresh-clone.sh` (clone the repo into a temp dir, run `./verify.sh` there,
  propagate its exit code). Verify: run `sh scripts/fresh-clone.sh`; its output is pasted in
  NOTES.md.
- [ ] [devops] P3 final ratchet and clean gate: raise `evidence.min` to the final measured
  value; `./verify.sh` fully green including the evidence ratchet. Verify: paste the full
  `./verify.sh` output.
- [ ] [check] P4 acceptance sweep: run `scripts/checks/m1.sh` … `m7.sh` and
  `sh scripts/fresh-clone.sh` (build from a fresh clone, version 0.1.0) and paste every
  real output into NOTES.md; confirm `git status` shows no committed build output.
- [ ] [ux] P5 final walkthrough: a tester plays both games over SSH end to end (start,
  play, score, Esc restore), confirms the test ROMs show their documented pass screens, and
  signs off; report pasted into NOTES.md. The goal is met only when this report and the
  P4 outputs are in NOTES.md.
