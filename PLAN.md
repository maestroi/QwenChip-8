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

## Top priority — Group A opcodes A9a→A10a: the remaining root cause (lead run 2026-12-10, fourth pass)

Wiring is DONE — do NOT re-wire: WS-WIRE2 (`Machine::frame()` → `cpu::run_cycles`,
`chip8-core/src/machine.rs`) is finished and archived (PLAN-archive.md). A6a–A8b are
[x]; A9a/A9b/A9c remain nops in `cpu.rs`. Ground truth measured once today, each
command run once (outputs in CHECKS.md): `sh scripts/evidence.sh` exits 0 ("OK:
pixel-match 87.74% >= evidence.min 87.74%" — the M7 ratchet holds). `1-chip8-logo.ch8`
renders (exit 0, P3, 520 lit px at 10 frames — M2 criterion met, WEAK: pixel count
only, no reference for this ROM). `2-ibm-logo.ch8` vs `tests/refs/ibm-logo.png`:
ours 230 lit / ref 349, overlap 230, extra 0, MISSED 119 — unchanged: the text line
is still missing (needs FX29/A9a + whatever A1–A9 missed → A10a). `3-corax+.ch8` vs
`tests/refs/corax+.png` at 60 frames: ours 563 / ref 711, overlap 558, extra 5,
missed 153 — improved from 541/527 as A6+ landed, still partial (D2 territory, after
MVP). Games: `br8kout.ch8` 30 frames = 205 lit px (was 13 at the third pass — the
A6+ opcodes were the root cause; title/gameplay still unproven: no `tests/keys/`,
no `m5.sh`), `danm8ku.ch8` = 0 lit px (still fully blank; C1 diagnoses). flags
compare cannot run (`tests/refs/flags.png` not committed); m5/m6/m7 check scripts do
not exist (Phase 2 items) — the loop's m2–m7 failures are these missing scripts, not
new emulator faults. Order of attack: A9a→A9b→A9c→A10a; TUI (WS6a/b), scripted
input (WS7), check scripts and conformance queue behind the first fully rendered GAME
frame (proven by an alive-check, not a pixel count).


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
- [x] [core] A9a I-register I/O: `FX1E` (I += VX), `FX29` (sprite point). Verify: unit tests.
  (Done 2026-12-10: new arm `0xF000..=0xFFFF if matches!(op & 0x00FF, 0x1E | 0x29)` in
  `cpu.rs` — FX1E: `i = i.wrapping_add(v[x])` (16-bit, VF untouched per the VIP default);
  FX29: `i = FONT_BASE + (v[x] & 0x0F) * 5` (low-nibble = documented COSMAC VIP behaviour;
  new `pub const FONT_BASE: u16 = 0x050` in `machine.rs`, also used by the font write).
  ROM ground truth from committed corax+: `A589 / 6604 / F61E` → I = 0x58D (the ROM later
  sets `A58D` directly — FX1E confirmed) and `6E08 / FE29` → I = 0x078 (values ≤ 15, so
  nibble/full-byte conventions coincide there). New `chip8-core/tests/a9a.rs` 9 tests
  written FIRST: red on old code "FAILED. 3 passed; 6 failed" (e.g. "left: 0 right: 80",
  "left: 1417 right: 1421"; the 3 passing are guards); green "ok. 9 passed; 0 failed";
  workspace 25 suites ok, 0 FAILED; all 9 ROMs headless exit 0 (no panic);
  `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet" +
  "OK: pixel-match 87.74% >= evidence.min 87.74%". IBM logo unchanged (230 lit px — the
  ROM uses neither FX1E nor FX29; the PLAN's "text line needs FX29" guess is wrong, A10a
  must find the real cause). Latent issue noted in NOTES.md: DXYN indexes memory[i]
  directly, so a ROM that pushes I > 0xFFF via FX1E then draws would panic — no committed
  ROM does. No stale golden: grep FX1E/FX29/0x1E/0x29 across tests/cli/scripts/CHECKS.md
  matched only a2.rs's ROM-byte index `rom[0x29]` and this increment's own a9a.rs.)
- [x] [core] A9b BCD (1/2): add the `FX33` arm to the `0xF000..=0xFFFF` match in
  `chip8-core/src/cpu.rs` (same shape as A9a's arm; `mem[vx] = v/100`,
  `mem[vx+1] = (v/10)%10`, `mem[vx+2] = v%10`, VF/I/other regs untouched — the approach
  the failed attempt already validated per NOTES.md) AND create `chip8-core/tests/a9b.rs`
  with unit tests using only the pre-existing public API, in the SAME increment (tests and
  fix together — never end red). Make NO ROM-scan claims in a9b.rs comments or NOTES.md yet.
  Verify: `cargo test -q -p chip8-core --test a9b` then `./verify.sh` exits 0.
  (Done 2026-12-10: arm in cpu.rs + `chip8-core/tests/a9b.rs`, 6 tests; red→green;
  no ROM-scan claims made here — ground truth is the (2/2) item.)
- [x] [core] A9b BCD (2/2): ground-truth the ROM claims — byte-scan the committed corax+
  ROM (hexdump/grep for the `F?33` opcode sites) and run it headless `--frames 20`, then
  write ONLY the verified addresses/operand values into the a9b.rs comments and NOTES.md
  (the failed attempt was rejected for an unverified ROM-scan claim). Verify:
  `cargo test -q -p chip8-core --test a9b` and `./verify.sh` still exit 0.
  (Done 2026-12-10: byte-scan of the 997-byte `roms/3-corax+.ch8` finds exactly three
  instruction-aligned `F633` sites — 0x41E (V6=137 → 1,3,7), 0x434 (V6=65 → 0,6,5),
  0x44A (V6=4 → 0,0,4) — each followed by `F265` and a compare chain against those
  digits, so the ROM itself pins the hundreds/tens/ones order. Measured PC trace: the
  first site runs at cycle 257 (frame ~26, so `--frames 20` does not reach it; 30 frames
  = 300 cycles does), and sites 0x434/0x44A stay unreached in 20000 cycles because the
  `F265` read-back is a nop until A9c. Verified addresses/values are now in the a9b.rs
  module doc; `cargo test -q -p chip8-core --test a9b` → "6 passed; 0 failed",
  `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet".
  No new CHECKS.md bullet (comment-only change; the scan is not a committed script).)
- [x] [core] A9c (1/3) load/store `FX55`: add the `op & 0x00FF == 0x55` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit, patterned on the existing FX33 arm
  (checked_add + get_mut): store V0..=VX into memory I..I+X, then `i = i + x + 1`
  (the documented increment default: VIP behaviour; `load_store_inc` flag wiring is
  left to 3/3). Write `chip8-core/tests/a9c.rs` FIRST in the same increment (pattern:
  a9b.rs — `Machine::new(rom, Quirks::default())`, `run_cycles`, assert via
  `m.memory()`/`m.i()`/`m.v()`), red on the parent, green after the arm;
  `cargo test -q -p chip8-core --test a9c` and `./verify.sh` must exit 0.
  (Split from the failed single A9c increment — attempt 1 timed out on context, not a
  missing prerequisite; all semantics and ROM evidence are already in NOTES.md, so no
  investigation increment is needed.)
  (Done 2026-12-10: arm in cpu.rs + `chip8-core/tests/a9c.rs`, 4 tests; red→green;
  `cargo test -q -p chip8-core --test a9c` → "4 passed; 0 failed"; `./verify.sh` exit 0.)
- [x] [core] A9c (2/3) load/store `FX65`: add the `op & 0x00FF == 0x65` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit: load memory I..I+X+1 into V0..=VX,
  then `i = i + x + 1` (same increment default; no quirk branch yet). Extend
  `chip8-core/tests/a9c.rs` with FX65 tests: load-back, an FX55→FX65 round-trip, and
  an FX33→FX65 read-back mirroring the corax+ `F633`/`F265` digit pattern verified in
  A9b; red→green within this increment, `./verify.sh` exit 0.
  (Done 2026-12-10: arm in cpu.rs + 4 new FX65 tests in `chip8-core/tests/a9c.rs`
  (8 total); red "FAILED. 5 passed; 3 failed" (sentinels left in place), green
  "ok. 8 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%; all 9
  ROMs exit 0; corax+ 60 frames extra 5→0. See NOTES.md.)
- [x] [core] A9c (3/3) `load_store_inc` quirk: in the two new cpu.rs arms, branch on
  `quirks.load_store_inc` so flag-ON leaves I unchanged instead of incrementing
  (quirks.rs doc grammar: "leave I unchanged instead of incrementing it"; default
  stays increment) — one edit in the decode; add quirk-on tests to
  `chip8-core/tests/a9c.rs` asserting I is unchanged after FX55 and FX65, red→green
  within this increment, `./verify.sh` exit 0. Per A9b NOTES, corax+ sites
  0x434/0x44A become reachable through `F265` here — do not chase 5-quirks.
   (Done 2026-12-10: both cpu.rs arms now guard the increment with
   `if !self.quirks().load_store_inc`; 3 new quirk tests in a9c.rs (11 total),
   red "FAILED. 9 passed; 2 failed" (I 1025 vs 1024) → green
   "ok. 11 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%;
   all 9 ROMs exit 0. See NOTES.md.)
- [x] [core] A10a IBM logo and pass text: with A1–A9 in, `2-ibm-logo.ch8` shows the logo
  and its documented text line (fix whatever A1–A9 missed). Observed 2026-12-10: logo
  glyphs render (ours 230 / ref 349, overlap 230, extra 0) but the text line is missing
  (119 ref px, rows 9–21) — likely FX29 (A9a). Verify:
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/m3.ppm roms/2-ibm-logo.ch8`
  + binarized overlap compare vs `tests/refs/ibm-logo.png` (missed→0, extra stays 0);
  direct command until `scripts/checks/m3.sh` exists (Group A note).
  (Done 2026-12-10: NOTHING was missed by A1–A9 — the logo already renders EXACTLY.
  The "missing text line / 119 missed px" was a measurement artifact: `convert -resize
  64x32!` interpolates, smearing the crisp 12x reference (verified: every 12x12 block
  uniform, 2 colours, 33120 bright px / 144 = 230 true lit px) into 349 "on" px. Fixed
  `scripts/evidence.sh` to reduce with `-filter point`; the A10a compare now reports
  ours 230 / ref 230, overlap 230, extra 0, missed 0 — an exact match, and the upstream
  README documents no text line for this ROM (only 00E0/6XNN/ANNN/7XNN/DXYN + 1NNN).
  `./verify.sh` exit 0, ratchet now measures 93.55% (was 87.74% on the interpolated
  reference). See NOTES.md.)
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
