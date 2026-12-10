# PLAN.md — CHIP-8 emulator in Rust (chip8-core + chip8-cli)

How to work this plan: every `- [ ]` is one focused change a small model can finish in
~10 minutes — one file or one failing test, never a subsystem. After each increment run
the stated verify command, then `scripts/check-milestones.sh` and `./verify.sh`, and
paste the real output into NOTES.md (GOAL evidence rule: no checkbox is done on claim
alone). M1–M9 refer to ACCEPTANCE.md. Golden frames live in `roms/ref/` (git-ignored).
Frame semantics: one frame = `OPS_PER_FRAME` instructions (start at 10; tune only if
suite timing fails). ROMs are git-ignored, so a fresh clone has no `roms/` — CI builds
and unit-tests; ROM checks run locally.

## Phase 0 — measure before building

- [x] 0.1 Checker for every milestone: add `scripts/check-milestones.sh` with one
  function per M1..M9 running the real ACCEPTANCE.md command (`cargo build --workspace`;
  `--frames N --screenshot` per ROM; frame-differs assertions; TUI smoke; `evidence.sh`
  + `evidence.min` compare), printing PASS/FAIL(+reason) per milestone and exiting 1 if
  any fail. Golden comparisons report SKIP until `roms/ref/` exists. Verify: run it —
  expect all FAIL (no code yet); paste output into NOTES.md.
- [x] 0.2 ROM hygiene (fixes the GOAL/.gitignore discrepancy): add `roms/*.ch8` to
  `.gitignore` and `git rm --cached roms/*.ch8`, keeping `roms/LICENSES.md` tracked.
  Verify: `git ls-files roms/` lists only LICENSES.md.

## Phase 1 — workspace, CI, headless pixels (M1, M2, M3)

- [x] 1.1 Workspace scaffold (M1): root `Cargo.toml` `[workspace]` with members
  `chip8-core`, `chip8-cli`, `version = "0.1.0"`, edition 2021; empty
  `chip8-core/src/lib.rs`; `chip8-cli/src/main.rs` parses args and prints usage.
  Verify: `cargo build --workspace` exits 0, `target/debug/chip8-cli` exists, M1 PASS.
- [x] 1.2 [devops] CI + fresh clone + versioning: add `scripts/ci.sh` (fresh
  `git clone` into a temp dir → `cargo build --workspace` + `cargo test --workspace` +
  `cargo metadata` version check = 0.1.0) and `.github/workflows/ci.yml` calling it;
  comment that roms/ is git-ignored so CI builds/tests only. Verify: `bash scripts/ci.sh`
  passes from a clean clone.
- [x] 1.3 chip8-core state: `Emulator::new()` — memory `[u8;4096]`, display
  `[bool;64*32]`, `v [u8;16]`, `i`, `pc = 0x200`, stack/sp, `dt`, `st`, `keys [bool;16]`,
  sound flag, `Quirks` defaults. One unit test asserting initial state. Verify: cargo test.
- [x] 1.4 `load_rom`: read file into memory, pc = 0x200. Test with bytes written inside
  the test (no roms/ needed).
- [x] 1.5 Fontset: write the standard 4x5 font (0..F) to 0x050..0x0A0 in `new()`.
  Test first/last glyph bytes.
- [x] 1.6 CLS `00E0`: clear display. Test.
- [x] 1.6a Wire end to end (root cause of every ROM FAIL in check-milestones.sh:
  `chip8-cli` is a usage stub, `chip8-core` has no instruction loop): add
  fetch-decode-execute to `chip8-core/src/lib.rs` — `step()` decodes/executes one
  instruction (unknown opcodes ignored, never panic), `run_frame()` runs
  OPS_PER_FRAME instructions; add the headless runner to `chip8-cli/src/main.rs` —
  `--frames N --screenshot OUT.ppm <rom>` loads the ROM, runs N frames, writes a
  64x32 P6 PPM (bright on black), exits 0. (Merges old 1.10.) Verify:
  `cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8`
  exits 0 writing the PPM (blank until 1.8 draw lands; M2 PASSes once frames are
  non-blank); paste output.
- [x] 1.11 Evidence skeleton (M9 start — GOAL rule: before further feature work;
  moved above 1.7-1.9 because evidence.sh must exist before feature work, and now
  that 1.6a gives it a runnable program):
  `scripts/evidence.sh` runs the logo ROM headless, saves `frame.ppm` + `evidence.txt`
  under `$(git rev-parse --git-dir)/openloop-evidence/`, compares non-blank pixel count
  to `evidence.min` (ratchet: raise, never lower); verify.sh already calls it. Verify:
  `scripts/evidence.sh` exits 0; paste real output into NOTES.md.
- [x] 1.7 Control flow: `1nnn` jump, `2nnn` call, `00EE` return. Tests (call/return pops pc).
- [x] 1.8 Draw `DxyN`: XOR sprite at (x,y) from I, set VF=1 on collision, clip at screen
  edges (no wrap yet). Test: sprite at corner clips; collision bit set.
- [x] 1.9 Draw wrap quirk: `quirks.wrap` flag; wrap mode wraps rows/columns. Test both modes.
- [x] 1.12 Golden frames: after visual confirmation copy verified frames to
  `roms/ref/<name>.ppm`; check_m2 compares pixel-match % and ratchets the minimum.
  Verify: checker reports M2 match %.
- [x] 1.13 M3: run `roms/2-ibm-logo.ch8` headless, visually confirm the three-bar IBM
  letters, record golden, wire into checker. (Needed `7xKK` — landed via TDD in
  chip8-core/tests/add_imm.rs; golden roms/ref/2-ibm-logo.ppm; M3 PASS match 100%.)
- [x] 1.14 [ux] Tester runs `--frames 60 --screenshot` on `roms/1-chip8-logo.ch8` and
  `roms/2-ibm-logo.ch8`, opens both PPMs, confirms they show the CHIP-8 logo and the IBM
  bars (not blank, not noise), writes a short report to NOTES.md; any deviation becomes
  a fix increment. (Done: M2/M3 met — exit 0, 520/230 lit px, 2 colours, stable across
  frame counts, byte-identical to roms/ref/ goldens; ASCII shapes confirmed; no fixes.)
- [x] 1.15 Evidence ratchet floor (do BEFORE Phase 2 feature work; GOAL evidence rule
  "raise, never lower"): `evidence.min` is still 0, so `scripts/evidence.sh` passes on any
  non-blank frame — a vacuous ratchet while opcode work is about to touch every ROM path.
  Raise it to the proven logo floor: 1560 non-blank bytes (520 lit px x 3, verified against
  roms/ref/1-chip8-logo.ppm in 1.12/1.14). Verify: `scripts/evidence.sh` exits 0, and a
  one-off deliberately blank frame makes it exit 1 (paste both real outputs). 6.1 later
  upgrades the metric to golden pixel-match %. (Done: evidence.min 0→1560; exit 0 at floor,
  exit 1 on blank-frame swap; ./verify.sh OK — output in NOTES.md.)

## Phase 2 — full opcode set, suite passes (M4)

Each increment = one opcode family + unit tests, Timendus suite defaults.

- [x] 2.1 Skip family: `3xkk`, `4xkk`, `5xy0`, `9xy0` + tests. (Done: chip8-core/tests/skip_family.rs,
  8 tests TDD — 4 skip cases failed first, then passed; ./verify.sh OK.)
- [x] 2.2 Arithmetic: `7xkk`, `8xy4` (VF carry) + tests. (Done: 7xKK already landed in
  1.13 with tests in add_imm.rs; 8xy4 TDD via chip8-core/tests/arith.rs — 3 carry tests
  failed first, then passed; ./verify.sh OK.)
- [x] 2.3 Logic: `8xy1` AND, `8xy2` OR, `8xy3` XOR + tests. (Done: chip8-core/tests/logic.rs,
  4 tests TDD — 3 logic tests failed first, then passed; ./verify.sh OK.)
- [x] 2.4a Shifts SHR `8xy6` + `vf_reset` quirk: add `vf_reset: bool` to `Quirks` in
  chip8-core/src/lib.rs (COSMAC VIP default per NOTES 1.3) and the nibble-6 arm in
  `step()`'s `0x8` match in chip8-core/src/lib.rs — VF = old LSB when !vf_reset, cleared
  to 0 when vf_reset. TDD: chip8-core/tests/shift_shr.rs, both modes red first then green.
  (Done: `shift_vf_reset` field already existed; wired the nibble-6 arm only — 4 tests in
  chip8-core/tests/shift_shr.rs, all 4 red first, then green; CHECKS.md += shift-shr-8xy6.)
- [x] 2.4b Shifts SHL `8xyE`: the nibble-0xE arm in `step()`'s `0x8` match in
  chip8-core/src/lib.rs — VF = old MSB when !vf_reset, cleared to 0 when vf_reset (flag
  already landed in 2.4a). TDD: chip8-core/tests/shift_shl.rs, both modes red first then green.
  (Done: 4 tests in chip8-core/tests/shift_shl.rs, all 4 red first, then green; CHECKS.md
  += shift-shl-8xyE.)
- [x] 2.5 `8xy7` SUBN + test. (Done: chip8-core/tests/subn.rs, 4 tests TDD — 3 failed
  first, then passed; CHECKS.md += subn-8xy7; ./verify.sh OK.)
- [x] 2.6 `6xkk` load, `Annn` set I, `Cxkk` random (xorshift state, masked with kk) +
  tests (bounded, deterministic seed). (Done: 6xKK/Annn already landed in 1.12 with
  tests in load_set_i.rs; CxKK TDD via chip8-core/tests/random.rs — 2 tests red first,
  then green; seed 0x1337; CHECKS.md += random-cxkk.)
- [x] 2.7 `Bnnn` jump with `quirks.jump_offset` flag (PC+V0 vs PC+kk) + tests both modes.
  (Done: chip8-core/tests/bnnn.rs — 3 tests red first then green: VIP pc=NNN, quirk pc=(NNN+V0)&0xFFF incl. 0xFFF wrap; 0xB arm in lib.rs; CHECKS.md += bnnn-jump; ./verify.sh OK.)
- [x] 2.8 Key skip: `E99E` / `EA1` skip when key pressed / not + tests (set keys in test).
  (Done: chip8-core/tests/key_skip.rs — 5 tests TDD, 3 skip cases red first then green;
  0xE arm in lib.rs reads key number from Vx, masked &0xF; CHECKS.md += key-skip-e99e-ea1.)
- [x] 2.9 Timers and key wait: `FX07` read dt, `FX15` set dt/st, `FX18` sound timer,
  `FX0A` block until a key press and store it + tests. (Done: chip8-core/tests/timers.rs —
  5 tests TDD, all 5 red first then green; 0xF arm in lib.rs, FX0A rewinds pc to retry
  when no key is down; CHECKS.md += timers-fx07-fx15-fx18-fx0a; ./verify.sh OK.)
- [x] 2.10a Memory ops `FX1E` (split from the too-large 2.10 — NOTES.md records the
  failure): add the nibble-0xE arm `I += Vx` (masked `& 0xFFF`) to the 0xF match in
  `step()` in chip8-core/src/lib.rs. TDD: new chip8-core/tests/mem_fx1e.rs red first
  (I unchanged), then green. One edit + one test file — the 0xF arm and `i`/memory
  already exist (2.9/1.3); no web lookup needed, semantics are in the codebase patterns.
  (Done: 3 tests in chip8-core/tests/mem_fx1e.rs, all 3 red first then green; CHECKS.md
  += mem-fx1e.)
- [x] 2.10b Memory ops `Fx29`: add the nibble-0x9 arm `I = 0x050 + Vx * 5` (fontset at
  0x050..0x0A0, 5 bytes per glyph, per 1.5) to the 0xF match in `step()` in
  chip8-core/src/lib.rs. TDD: new chip8-core/tests/mem_fx29.rs red first, then green.
  One edit + one test file. (Done: 3 tests in chip8-core/tests/mem_fx29.rs, all 3 red
  first then green; CHECKS.md += mem-fx29; ./verify.sh OK.)
- [x] 2.10c Memory ops `FX33` BCD: add the nibble-0x3 arm writing the hundreds/tens/ones
  of Vx into memory[I], memory[I+1], memory[I+2] to the 0xF match in `step()` in
  chip8-core/src/lib.rs. TDD: new chip8-core/tests/mem_fx33.rs red first
  (255 -> 02/05/05, 9 -> 00/00/09), then green. One edit + one test file.
  (Done: 3 tests in chip8-core/tests/mem_fx33.rs, all 3 red first then green;
  CHECKS.md += mem-fx33; ./verify.sh OK.)
- [x] 2.11 Load/store: `FX55`/`FX65` with `quirks.increment_i` flag (I advances by x+1
  or not) + tests both modes. (Done: chip8-core/tests/mem_fx55_fx65.rs — 4 tests TDD, all 4
  red first then green; 0x55|0x65 arm in lib.rs; CHECKS.md += mem-fx55-fx65; ./verify.sh OK.)
- [x] 2.12a M4 run: `--frames` on `roms/3-corax+.ch8` and `roms/4-flags.ch8`; visually
  confirm the suite's documented pass screens (no failure text); record goldens in
  `roms/ref/`; wire pixel-match into the checker; paste output into NOTES.md.
  (Done: goldens roms/ref/3-corax+.ppm + 4-flags.ppm at 5000 frames, stable 1000..6000,
  byte-match the suite's pass screens — corax+ all-25-checkmarks, flags HAPPY/CARRY/OTHER;
  M4 golden PASS 100% both. Root causes found + fixed via TDD: 8xy1/8xy2 were swapped
  (Cowgod: 8xy1=OR, 8xy2=AND — logic.rs tests had encoded the swap), 8xy0 and 8xy5 were
  unimplemented (corax+/flags use `v0 := REG` everywhere). CHECKS.md += mov-8xy0,
  sub-8xy5, golden-corax, golden-flags; logic-8xy123 bullet corrected.)
- [x] 2.12b M4 quirks: `roms/5-quirks.ch8` decides the `Quirks` configuration — run it,
  set the defaults so it passes; confirm its pass screen, record the golden, wire
  pixel-match into the checker; paste output into NOTES.md.
  (Done: headless the ROM renders its documented menu screen — quirks-platform.png,
  4 text lines + v4.3 mark, 0 px diff vs upstream — golden roms/ref/5-quirks.ppm, M4
  golden PASS 100%; the test body needs keypad/0x1FF preset (parked input work) and halts
  identically for all 4 platforms x 16 quirk masks, so the ROM demands no flips: defaults
  stand, and the only observable flip (shift_vf_reset) is pinned off by the 4-flags golden.
  CHECKS.md += golden-quirks, quirks-config; chip8-core/tests/quirks_config.rs 2 tests.)
- [x] 2.13 [ux] Tester runs each of `roms/1..5` headless, compares frames against the
  golden/pass screens, confirms no failure text appears, reports in NOTES.md.
  (Done: all 5 rc=0, stable across frame counts, byte-identical to roms/ref/ goldens —
  520/230/563/495/316 lit px, 2 colours each; ASCII shapes confirmed (logo, IBM bars,
  25 checkmarks, flags text, PICK PLATFORM menu), no failure text; M2/M3/M4 met,
  M5/M7/M8 cannot be tested headless (input/TUI parked) — not claimed. Evidence in
  .git/openloop-evidence/ux-2.13/.)
Step 1 of 3, "Strengthen M4 quirks" (the revisit 2.12b deferred to input work —
3.1b has landed): the [x] golden proves only the MENU screen (quirks-platform.png);
the suite's test BODY — the documented all-pass result screen (quirks.png) — has
never run, so GOAL criterion 1 is not yet met for quirks. Attempt 1 timed out
(NOTES.md: "increment likely too big"); every prerequisite exists — `--input` is
wired (3.1b) and its smoke test already proved `10 f press` leaves the 5-quirks menu
(312 lit px vs 316 menu px) — so there is no investigation increment: NOTES.md
records both the diagnosis and the working script. Split into i1/i2:

- [x] 2.12c-i1 Key script file: create `roms/inputs/quirks.txt` (mkdir -p
  roms/inputs if absent) containing exactly one line `10 f press` — key f pressed at
  frame 10, the script NOTES 3.1b already smoke-tested against `roms/5-quirks.ch8`.
  One new file, no code change; do NOT re-probe the ROM or re-derive the key — NOTES
  3.1b/2.12b record it. Verify: `cargo run --bin chip8-cli -- --frames 300
  --screenshot /tmp/opencode/quirks-i1.ppm --input roms/inputs/quirks.txt
  roms/5-quirks.ch8` exits 0 with no "invalid input" error (the parser accepts the
  file end to end). (Done: file committed; run rc=0, 6157-byte PPM written; verify.sh OK.)
- [x] 2.12c-i2 Exit-menu proof: `cmp -s roms/ref/5-quirks.ppm
  /tmp/opencode/quirks-i1.ppm` must FAIL and the lit-px counts must differ (~312 vs
  316 per NOTES 3.1b); paste both real outputs into NOTES.md. Step 1 is done once the
  run demonstrably left the menu — the result screen is 2.12c-ii's job; never
  re-claim M4 quirks on the menu golden alone. (Done: cmp fails at byte 2144,
  lit_px 312 vs 316 — outputs in NOTES.md; CHECKS.md += quirks-exit-menu with the
  exact 936-non-black-byte pin, seen failing rc=1 on `10 1 press`.)
- [x] 2.12c-ii-a Strengthen M4 quirks, step 2a of 3 (split from the too-large 2.12c-ii —
  NOTES.md records the failure: the session ran out of context, so each step below is one
  file + one run): one full-budget body run with the existing script. `cargo run -q
  --bin chip8-cli -- --frames 5000 --screenshot /tmp/opencode/quirks-body.ppm --input
  roms/inputs/quirks.txt roms/5-quirks.ch8` (5000 frames like the 2.12a/b goldens; i1/i2
  used only 300), ASCII-dump the final 64x32 screen, and record in NOTES.md which
  documented screen it is (menu / body / result), its lit-px count, and whether it differs
  from the 312-px menu-exit screen. Touches NOTES.md only; do NOT repeat the recorded
  probes (single-key sweep NOTES 3.1b; 16-quirk-mask headless probe NOTES 2.12b). Verify:
  paste the run rc, the screen identification, and the lit-px count into NOTES.md.
  (Done: rc=0, 312 lit px — still the PLATFORM menu, byte-identical to the i1 300-frame
  screen; only diff vs golden = the 4-px menu cursor (erased by 'f', then waitKeyRelease
  blocks: script has no release event). Root cause + ii-b key plan in NOTES.md.)
- [x] 2.12c-ii-b1 Strengthen M4 quirks, step 2b-1 of 3 (split from the failed 2.12c-ii-b —
  NOTES.md records why: the session ran out of context, "the increment is too big for one
  session"; NOT a missing prerequisite — 3.1b's `--input` is wired and NOTES 2.12c-ii-a
  already records the diagnosis and the key plan, so there is no investigation increment).
  Key-timing rule (NOTES ii-a's same-frame example is wrong): 3.1b applies every event
  with `e.frame == f` BEFORE frame f's instructions run, so every press needs its release
  on a LATER frame (release frame >= press frame + 1; the ROM's waitKeyRelease spins until
  the release lands). Create `roms/inputs/quirks-body.txt` with exactly two lines —
  `10 1 press` and `11 1 release`: digit `1` press + later `1` release is NOTES ii-a's
  direct-jump-to-CHIP-8 candidate (no cursor moves needed), and a fully released script
  never hangs in waitKeyRelease. Do NOT edit `roms/inputs/quirks.txt`: the committed
  CHECKS.md quirks-exit-menu check runs that file at 300 frames and pins exactly 936
  non-black bytes, which appended jump events would break. One new file, no code change.
  Verify: `cargo run --bin chip8-cli -- --frames 300 --screenshot /tmp/opencode/quirks-iib.ppm
  --input roms/inputs/quirks-body.txt roms/5-quirks.ch8` exits 0 with no "invalid input"
  (the parser accepts both lines); paste the rc into NOTES.md. (Done: file committed
  with exactly `10 1 press` + `11 1 release`; run rc=0, no "invalid input", 6157-byte
  PPM; at 300 frames the screen is byte-identical to the menu golden — noted for
  ii-b-2/b3, screen ID is ii-b-2's job. ./verify.sh OK.)
- [x] 2.12c-ii-b2 Strengthen M4 quirks, step 2b-2 of 3: one body run + screen
  identification. `cargo run -q --bin chip8-cli -- --frames 5000 --screenshot
  /tmp/opencode/quirks-body2.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8`
  (5000 frames like the ii-a/2.12a/b runs; i1/i2 used only 300), ASCII-dump the final
  64x32 screen and record in NOTES.md which documented screen it is (menu / body /
  result), its lit-px count, and whether it shows the per-quirk OK lines. Touches NOTES.md
  only; do NOT repeat the recorded probes (single-key sweep NOTES 3.1b; 16-quirk-mask
  probe NOTES 2.12b; ii-a's 312-px menu-exit run). If the screen is the result screen
  (per-quirk OK lines, no FAIL text in the dump), record that identification and stop —
  2.12c-ii-c asserts it against the suite's quirks.png; never re-claim M4 quirks on the
  menu golden alone. (Done: 5000-frame run rc=0; screen = platform menu, byte-identical
  to the golden (cmp), 316 lit px, no OK lines — NOTES ii-b2. Root cause: the 1-frame
  press window (f10/f11) is never sampled by the menu loop (a long-hold diagnostic run
  leaves the menu and hangs on the splash grid), and the body cannot reach the result
  screen anyway — dt/st never decrement (3.3's job). ii-b3's key-append premise is moot;
  re-scope it behind 3.3.)
- [x] 2.12c-ii-b3 Strengthen M4 quirks, step 2b-3 of 3 (only if ii-b-2 recorded a
  non-result screen): append exactly ONE press/release pair to `roms/inputs/quirks-body.txt`,
  chosen from ii-b-2's recorded band layout (release frame >= press frame + 1 per the 3.1b
  timing rule — e.g. the body's confirm/start key if ii-b-2 shows it waits for one), then
  re-run ii-b-2's 5000-frame command with the edited script and record the screen
  identification in NOTES.md. One file edit + one run, no code change. If the body still
  halts on a non-result screen after the appended keys, record the exact blocker (0x1FF
  preset? frame budget? key timing?) as a NEW increment — never re-claim M4 quirks on the
  menu golden alone. (Done: appended `100 1 press` + `4000 1 release` to quirks-body.txt;
  5000-frame run rc=0, DIFFERS from the menu golden, 521 lit px = the splash/title screen,
  byte-identical to ii-b2's long-hold diagnostic — the appended pair works, the menu
  samples the hold. Still non-result: the blocker is the missing dt/st decrement = existing
  planned 3.3, so no NEW increment. NOTES ii-b3.)
- [x] 2.12c-ii-c-pre Prerequisite gate for the result-screen assertion — do NOT start
  2.12c-ii-c until this is done: the dt/st per-frame decrement (the first half of planned
  3.3, Phase 3, which is currently scheduled AFTER this step — that ordering is why
  ii-c failed) must land first. Exact edit: in `chip8-core/src/lib.rs`, inside
  `run_frame` (lib.rs line 334, the loop that steps OPS_PER_FRAME instructions), add once
  per frame `self.dt = self.dt.saturating_sub(1); self.st = self.st.saturating_sub(1)`.
  Diagnosis already recorded — do NOT re-investigate: grep shows dt/st only at field/init
  (lib.rs 43-44, 90-91), the FX07 read (line 283) and FX15/FX18 writes (lines 303-306),
  no decrement anywhere, so get-frames-per-second-chip8's `delay := 180; vE := delay;
  if vE != 0` spin never ends and the body run halts on the splash screen (NOTES
  ii-b2/ii-b3; the failed attempt confirmed the result screen is unreachable). Verify: a
  chip8-core test asserting dt/st decrement per frame passes — `cargo test -p chip8-core
  --test timer_tick` reported 3 passed while src had no decrement, so timer_tick.rs does
  not assert it yet; add the assertion there or in a new test file — and ./verify.sh OK.
  (Done: chip8-core/tests/timer_tick.rs TDD — red 2-failed on old src, then
  `self.dt/.st = saturating_sub(1)` once per frame at the top of run_frame -> 3 passed;
  goldens unchanged, verify OK, CHECKS.md += timer-tick.)
- [!] 2.12c-ii-c Strengthen M4 quirks, step 2c of 3: assert the result screen. Fetch the
  suite's quirks.png once into /tmp/opencode (never commit) and diff the ii-b result-
  screen run against it with the 2.12a method (12x block-centre sampling, bright-channel
  threshold) for zero differing pixels; confirm the ASCII dump shows per-quirk OK lines
  and no FAIL text; paste the diff counts and the dump into NOTES.md. Touches NOTES.md
  and /tmp scratch only — recording `roms/ref/5-quirks-result.ppm` and wiring pixel-match
  into the checker stays 2.12c-iii's job. Verify: paste the comparison and the OK-line
  dump into NOTES.md.
  (Result note — actual outcome, authoritative: the "zero differing pixels" goal was
  FALSIFIED. Real diff counts (2.12a 12x block-centre sampling vs quirks.png): result
  70 differing sampled px (menu 656); bg is (153,102,1)=#996601; pixel equality FALSE
  both glyph-swap bands (47 px each — left text cols x1-31 + window (y3,x59)/(y4,x61)
  band1, (y23,x59)/(y24,x61) band2); only the x44-52 subregion equality holds. So
  `roms/ref/5-quirks-result.ppm` is NOT the suite's documented screen and M4 quirks
  stays un-reclaimed. Any later glyph-swap increment must rely on the corrected
  NOTES.md record (2.12c-ii-c-s1a), never on a claimed 0-diff.)
- [x] 2.12c-ii-c-s1a Correct the falsified pixel-equality record in NOTES.md. The failed
  2.12c-ii-c-s1 already ran (fetch+diff+defer done, no M4 re-claim; 70/656 sampled
  pixels reproduce) but its "verified" equality fact is false; the diagnosis is already
  in NOTES.md — do NOT re-investigate, do NOT re-fetch quirks.png. One edit, one file:
  amend the last NOTES.md bullet ("[openloop] attempt 1 on 2.12c-ii-c-s1 ... STILL
  WRONG") so the corrected facts are the authoritative record — the golden is NOT
  pixel-equal to the suite's quirks.png, bg is (153,102,1)=#996601 (the "#996F00"
  claim was wrong), only the row equality (y1-4)==ours(y21-24) holds; the glyph-swap
  direction is right, pixel equality is not.
  (Done: last NOTES.md bullet amended in place — authoritative corrected record:
  result diff 70 / menu 656 (re-ran quirksdiff.py today), bg (153,102,1)=#996601,
  both band equalities FALSE (47 px each: left text cols x1-31 + window (y3,x59)/
  (y4,x61) band1, (y23,x59)/(y24,x61) band2), x44-52 subregion holds both directions;
  no re-fetch/re-investigation, NOTES.md only; ./verify.sh OK.)
- [x] 2.12c-ii-c-s1b Record the actual diff outcome on the blocked `- [!] 2.12c-ii-c`
  entry in PLAN.md so no future 2.12c-ii-c-s2 instructions can inherit the false
  equality fact. One edit, one file: append a result note to that entry (the line
  starting "[!] 2.12c-ii-c Strengthen M4 quirks, step 2c of 3") — diff count was
  70/656 (not 0), bg is (153,102,1)=#996601, pixel equality FALSE, so
  `roms/ref/5-quirks-result.ppm` is NOT the suite's documented screen and M4 quirks
  stays un-reclaimed; any later glyph-swap increment must rely on the corrected
  NOTES.md record, never on a claimed 0-diff.
  (Done: result note appended in place to the `- [!] 2.12c-ii-c` entry — 70/656 diff,
  bg #996601, pixel equality FALSE both bands, golden != suite screen, M4 quirks
  un-reclaimed; PLAN.md only, no source change; ./verify.sh OK.)
- [x] 2.12c-iii-a Strengthen M4 quirks, step 3a of 3 (split: record vs wire, one file
  each): record `roms/ref/5-quirks-result.ppm` from the ii-c-verified result-screen run
  (copy the /tmp result PPM into roms/ref/; the golden is git-ignored). One new file, no
  code change. Verify: a fresh scripted result-screen run of 5-quirks is byte-identical to
  the recorded golden (`cmp` exits 0); paste output into NOTES.md.
  (Done: golden = the 5000-frame quirks-body.txt run, byte-identical to the ii-c-pre
  result-screen run (510 lit px, 6 quirk-check rows, no FAIL text); fresh re-run cmp rc=0;
  deliberate wrong input (no --input -> menu) cmp rc=1 at byte 209; CHECKS.md +=
  golden-quirks-result; ./verify.sh OK. The quirks.png diff assertion stays ii-c's job —
  M4 quirks not re-claimed on the golden alone.)
- [x] 2.12c-iii-b Strengthen M4 quirks, step 3b of 3: wire the result-screen pixel-match
  into `scripts/check-milestones.sh` (m4). One file. Verify: scripted result-screen run of
  5-quirks + `scripts/check-milestones.sh` M4 reports the result-screen golden match;
  paste output into NOTES.md. (Done: m4() now runs 5-quirks at SUITE_FRAMES with
  `--input roms/inputs/quirks-body.txt` and goldens it against roms/ref/5-quirks-result.ppm
  — "PASS M4 5-quirks result screen non-blank; golden PASS (match 100%)"; a deliberately
  wrong body script (the never-sampled 1-frame pair) FAILs it at 67% < goldens.min=100;
  CHECKS.md milestones bullet updated; ./verify.sh OK.)

## Phase 3 — keypad and beep (M5, M6)

- [x] 3.1a Scripted input parser: lines `frame key press|release` (key = hex digit 0-f)
  for `--input keys.txt`; parser unit test with a fixture. (Done: `parse_key_script` +
  `ScriptEvent` in chip8-core/src/lib.rs; 6 tests in chip8-core/tests/scripted_input.rs
  TDD — compile-red first (no parse_key_script), then green; CHECKS.md +=
  scripted-input-parser; ./verify.sh OK.)
- [x] 3.1b Apply scripted input: `chip8-cli --input keys.txt`; the emulator applies
  press/release at the right frame. (Done: chip8-cli/tests/scripted_input_cli.rs 6 tests
  TDD — 5 red first on the --input stub, then green; main.rs parses --input, reads the
  script via parse_key_script, applies events with frame == f before frame f runs;
  CHECKS.md += scripted-input-cli; ./verify.sh OK.)
- [x] 3.2a-i M5 keypad script file: create `roms/inputs/keypad.txt` — 16 press/release
  pairs for keys 0-f spaced across frames, format `frame key press|release` (per 3.1a).
  One new file. Verify: `cargo run -q --bin chip8-cli -- --frames 2000 --input
  roms/inputs/keypad.txt roms/6-keypad.ch8` exits 0 (script parses, no error).
  (Done: roms/inputs/keypad.txt, 32 lines — keys in the ROM's expected reading order
  1,2,3,c,4,5,6,d,7,8,9,e,a,0,b,f, presses at frame 20+100i, releases +50; 6-keypad
  run exits 0 with 137 lit px. NOTE: the CLI requires --screenshot with --frames, so
  the verify command needed `--screenshot /tmp/opencode/keypad2000.ppm` added; the
  literal PLAN command without it exits 1 on usage. ./verify.sh OK.)
- [x] 3.2a-ii M5 keypad liveness: run `roms/6-keypad.ch8` with `roms/inputs/keypad.txt`
  at two frame counts (e.g. `--frames 500` vs `--frames 5000`), screenshots to
  /tmp/opencode, `cmp` the two PPMs — they must differ (frames change between press
  groups). No source change; paste the cmp output into NOTES.md.
  (Done: the literal pair does NOT differ — input@500 == input@2000 == input@5000,
  cmp rc=0, static 137 lit-px 4x4 grid (settled frames are identical between press
  groups; the plan's expectation falsified). Liveness proven instead: input@5000
  (137 px grid) != noinput@5000 (328 px platform screen) — the keys drive the screen.
  CHECKS.md += keypad-liveness (input-vs-noinput must differ), seen rc=1 on a
  deliberately empty input script, rc=0 on keypad.txt. NOTE for 3.2b-ii: m5's
  liveness pair (input@2000 vs input@500) is byte-identical and can never pass as
  written — it must compare input-vs-no-input. Outputs in NOTES.md.)
- [x] 3.2b-i M5 keypad golden: record the golden pass screen `roms/ref/6-keypad.ppm` from
  the 3.2a keypad run (visually confirmed). One new file. Verify: a fresh 3.2a scripted run
  of 6-keypad is byte-identical to the recorded golden (`cmp` exits 0); paste output into
  NOTES.md.
  (Done: golden recorded at --frames 5000 with roms/inputs/keypad.txt, 6157-byte P6 PPM,
  rc=0; parser-rendered ASCII confirms the 4x4 grid of 16 key glyphs, 137 lit px. Fresh run
  cmp rc=0; seen FAILING rc=1 with a last-byte-flipped golden copy. roms/ref/ is
  git-ignored, so the golden stays on disk untracked like the other goldens. CHECKS.md +=
  golden-keypad. check-milestones baseline unchanged: rc=1, same 4 parked FAILs — M5 still
  dies on its liveness defect before the golden arm, fixed by 3.2b-ii.)
- [x] 3.2b-ii M5 keypad checker: the checker's m5 asserts the final frame matches the
  3.2b-i golden AND liveness — but the liveness pair MUST become input-vs-no-input:
  today's M5 FAIL is m5's own defect, its input@2000-vs-input@500 pair is byte-identical
  (settled frames are static between press groups, NOTES 3.2a-ii) and can never pass as
  written; compare the input@5000 run against the same ROM WITHOUT `--input` (137-px
  grid vs 328-px platform screen — the CHECKS.md keypad-liveness pair). One file
  (`scripts/check-milestones.sh`). Verify: `scripts/check-milestones.sh` M5 PASS with the
  golden match; paste output into NOTES.md.
  (Done: m5() switched to input@5000-vs-no-input@5000 liveness + golden 6-keypad —
  "PASS M5 keypad run ok, input differs from no-input; golden PASS (match 100%)";
  checker rc=1 with exactly the 3 parked FAILs (M7x2, M8); seen FAILING the liveness arm
  with a deliberately empty input script (pair identical); CHECKS.md milestones bullet
  updated; ./verify.sh OK.)
- [x] 3.3 M6 beep fix: set the `sound` flag (chip8-core/src/lib.rs; the field exists but
  is never set today — FX18/FX15 must drive it), no audio. NOTE (contradiction resolved
  2026-12-10, lead): the per-frame dt/st decrement is ALREADY implemented and asserted
  (2.12c-ii-c-pre `[x]`, chip8-core/tests/timer_tick.rs, CHECKS.md timer-tick) — do NOT
  re-implement or re-add it; this item's old text ("decrement not implemented") was stale.
  TDD: a new chip8-core unit test red first (sound flag unset after FX18/FX15), then
  green. The M6 check itself is strengthened in 3.3a.
  (Done: chip8-core/tests/sound_flag.rs TDD — 4 tests red first on old src (sound never
  set/cleared), then green after the FX15/FX18 arms in step() set `self.sound =
  self.st != 0`; ./verify.sh OK; check-milestones unchanged (3 parked FAILs); CHECKS.md +=
  sound-flag-fx18-fx15. Known limit recorded: the flag is not cleared when st later
  counts down to 0 — PLAN scope is FX15/FX18 driving it; no audio.)
- [x] 3.3a-i Strengthen the M6 check, part 1 of 2 (the check is weak today: m6 passes on
  exit 0 only — the Watch pattern of QA claiming "M6 met"): add a chip8-core test that
  loads `roms/7-beep.ch8` and asserts st becomes non-zero (Fx15) and the sound flag is
  set (do NOT duplicate the dt/st decrement assertion — tests/timer_tick.rs already has
  it, 2.12c-ii-c-pre). One new test file. Verify: the test passes, and the test is red when the 3.3
  sound-flag/decrement code is removed; paste both real outputs into NOTES.md.
  (Done: chip8-core/tests/beep_rom.rs loads roms/7-beep.ch8, asserts st != 0 within
  60 frames and sound set; red proven by deleting the two `self.sound = self.st != 0`
  lines from lib.rs -> "FAILED. 0 passed; 1 failed", restored -> "ok. 1 passed";
  CHECKS.md += beep-rom-st-sound; ./verify.sh OK. Pitfall caught: a wrong ROM path
  (../../roms) made the first run skip vacuously — the path is ../roms from
  CARGO_MANIFEST_DIR; the red proof exposed it.)
- [x] 3.3a-ii Strengthen the M6 check, part 2 of 2: make `scripts/check-milestones.sh` m6
  run the 3.3a-i test, so M6 PASS requires the assertion. One file. Verify:
  `scripts/check-milestones.sh` M6 PASS with the assertion; paste output into NOTES.md.
  (Done: m6() now runs `cargo test -p chip8-core --test beep_rom` after the 600-frame run
  and fails M6 on non-zero — "PASS M6 7-beep ran 600 frames, exit 0; beep_rom st+sound
  assertion passed"; red proof: sed-deleted both `self.sound = self.st != 0` lines from
  lib.rs -> "FAIL M6 beep_rom assertion failed" (4 milestone FAILs), restored (git diff
  empty) -> green, checker rc=1 with exactly the 3 parked FAILs; CHECKS.md milestones
  bullet updated; ./verify.sh OK.)
- [x] 3.4-i [ux] Tester: keypad ROM run with the input file completes — one CLI
  invocation, no code change: `target/debug/chip8-cli --frames 5000
  --screenshot /tmp/opencode/keypad-in.ppm --input roms/inputs/keypad.txt
  roms/6-keypad.ch8` (the run() pattern of scripts/check-milestones.sh, BIN at line 8;
  input file roms/inputs/keypad.txt exists). Confirm exit 0 and the PPM is non-blank
  (13-byte header + 6144 pixel bytes, nonblank() pattern). Paste the real outputs into
  NOTES.md. (Done: rc=0 at 2000 and 5000 frames, 6157-byte PPM = 13-byte header + 6144
  pixel bytes, 2 colours, 137 lit px, pixel region identical between the two runs (0
  bytes differ), ASCII dump shows the 4x4 grid; evidence in .git/openloop-evidence/
  ux-3.4-i/; NOTES.md 3.4-i block.)
- [x] 2.12c-ii-c-s2a Diagnose band 1 of the 70-px result-screen diff (ASCII dump only;
  NOTES.md only, no source edit; successor to the falsified `- [!] 2.12c-ii-c` goal).
  The diff has ALREADY run — 70/656 differing sampled px and the band coords are the
  authoritative record per NOTES 2.12c-ii-c-s1a/s1b: do NOT re-run the diff count and
  never re-claim 0-diff; M4 quirks stays unmet until the documented screen is matched.
  Steps, one touched file (NOTES.md): reuse /tmp/opencode/quirks.png if present, else
  ONE curl of the suite's quirks.png into /tmp/opencode (never commit); decode the
  golden `roms/ref/5-quirks-result.ppm` and that PNG with the minimal reader pattern of
  the earlier s1a-bandcheck.py script (recreate it minimally in /tmp/opencode if gone —
  no new repo files); print band 1 (ref y1-4 vs ours y21-24, left text cols x1-31) as a
  CAPPED side-by-side ASCII glyph dump; paste the dump and WHICH characters/rows differ
  into NOTES.md. No root-cause claim yet (that is s2b). Watch pattern: capped dumps
  only — no open-ended screen/ROM probes (the 100k context cap killed the combined s2).
  (Done: /tmp/opencode/s2a-band1.py capped dump pasted in NOTES.md; band 1 = ref's FIRST
  check row vs ours' LAST row (different strings, 45 px x1-31); aligned ref/ours y1-4
  identical x1-41, diffs only the right mark glyph (y1 ours-only x48,50,51,52; y2 x48/x50;
  y3 ref-only x48,59, ours-only x47,50,51; y4 ref-only x48, ours-only x50,61); mark-glyph
  pattern swapped between row groups; NOTES.md + PLAN.md only, no fetch, no re-diff.)
- [x] 2.12c-ii-c-s2b Diagnose band 2 + root cause of the 70-px diff (ASCII dump + one
  sentence; NOTES.md only, no source edit; no re-diff per NOTES 2.12c-ii-c-s1a; M4
  quirks stays unmet; the fix increment is planned next session from this record, ahead
  of 4.x/5.x). Steps, one touched file (NOTES.md): reuse /tmp/opencode/quirks.png and
  the s2a dump script if present, else ONE curl; print band 2 (ref y21-24 vs ours y1-4,
  glyph-window px (y23,x59)/(y24,x61)) as a CAPPED side-by-side ASCII glyph dump; then
  write ONE root-cause sentence in NOTES.md: which characters/rows differ in both bands
  and whether the cause is our font glyph bytes vs draw offset vs sampling artifact.
  Paste the band-2 dump and the root-cause sentence into NOTES.md.
  (Done: /tmp/opencode/s2b-band2.py + s2b-locate.py capped dumps pasted in NOTES.md —
  band 2 text 10/12/12/11 = 45 px = mirror of band 1 (ref's last row vs ours' first,
  different strings, not a character error); all 70 px localized to the mark glyphs
  (x42-62) of rows 1-5, 14 px/row, text cols x1-41 zero diff, row 6 identical; the two
  ROM-drawn mark sprites are swapped between the first four rows and the fifth row,
  each mark identical in both screens (tail-only diff = the band window px). Root-cause
  sentence: neither font glyph bytes nor draw offset nor sampling artifact — the same
  ROM drew different marks on the same rows (quirk-behaviour difference); fix increment
  to identify which behaviour, next session. No fetch (quirks.png reused), no re-diff,
  NOTES.md + PLAN.md only; ./verify.sh OK.)
- [x] 2.12c-iii-c re-verify: 2.12b/2.12c-iii-b M4 quirks result screen — identify the mark
  flip (root cause of GOAL criterion 1 staying unmet; the blocked `- [!] 2.12c-ii-c` entry is
  superseded by this increment — do not wait on it). The result golden PASSes 100% against our
  OWN recording only; the real compare against the suite's documented quirks.png FAILS
  (70/656 sampled px, NOTES 2.12c-ii-c-s2b authoritative record: all 70 px are the end-of-row
  mark glyphs x42-62 of check rows 1-5, the two mark sprites swapped between the first-four-rows
  and fifth-row groups, text cols x1-41 identical everywhere) — so 2.12b's "the ROM demands no
  flips: defaults stand" no longer holds; its menu-only probe never saw the body. Diagnosis
  increment: NOTES.md + /tmp/opencode scratch only, NO source edit, do NOT re-run the 70/656
  diff count, do NOT re-fetch quirks.png if /tmp/opencode/quirks.png exists (else ONE curl).
  Two capped probes, one capped output each, paste both into NOTES.md: (a) frame-budget/
  animation hypothesis — run the body script at 1000, 5000 and 20000 frames
  (`cargo run -q --bin chip8-cli -- --frames N --screenshot /tmp/opencode/quirks-fN.ppm
  --input roms/inputs/quirks-body.txt roms/5-quirks.ch8`) and ASCII-dump ONLY the mark columns
  (x40-63, full-res P6 read via a small /tmp/opencode script) of ours and of quirks.png — do the
  marks change with frame count (the result screen animates; the upstream capture may be a
  different moment than our 5000-frame budget)? (b) quirk-config hypothesis — grep already
  confirmed chip8-cli exposes no runtime quirk knob (defaults are hardcoded in chip8-core), so a
  16-mask sweep needs a code change: record the minimal knob (`--quirks <mask>` plumbed to
  `Quirks`) as iii-d's edit and which quirk tests the result rows map to. Name in NOTES.md which
  hypothesis the data supports. The command that must then pass: the result-screen run at 0
  sampled-px diff vs quirks.png (2.12a method) — M4 quirks is NOT re-claimed before that.
  (Done: hypothesis (a) animation REFUTED — f1000 = menu (key held 100..4000), f5000 == f20000
  byte-identical result screen (cmp rc=0 both vs 5-quirks-result.ppm), no animation moment exists;
  hypothesis (b) quirk-config SUPPORTED — marks decoded as the ROM's per-test state text (ON =
  narrow x42-48, OFF = wide x42-52, char-sprite widths confirm; flag tail at x59-61 from ROM source
  in /tmp/opencode/quirks-prog.txt extracted from 5-quirks.html, no fetch): ref = ON,ON,ON,ON,OFF,OFF
  vs ours OFF,OFF,OFF,OFF,ON,OFF for rows vf/mem/disp/clip/shift/jump (row 6 matches). Row->code
  mapping + minimal `--quirks <mask>` knob recorded for iii-d in NOTES.md (iii-d also needs NEW
  flags: logical-VF-reset, shift Vy-into-Vx dimension — our shift_vf_reset is the wrong dimension —
  and disp has no knob, it is the timing model). Dumps + vectors pasted in NOTES.md; no source
  edit; ./verify.sh OK.)
- [x] 2.12c-iii-d Apply the identified fix and re-assert M4 quirks (queued AFTER iii-c's record;
  do NOT start before it, and split further from that record if the edit spans two files). One
  source edit in chip8-core for the behaviour iii-c identified (the quirk knob + the ROM-decided
  defaults if config held, or the timing/state fix if animation held) + one red-first unit test;
  re-record `roms/ref/5-quirks-result.ppm` ONLY after the diff is 0. Commands that must pass, in
  order: scripted body run vs quirks.png at 0 sampled-px diff (2.12a method, output pasted in
  NOTES.md), then `scripts/check-milestones.sh` M4 PASS, then reclaim M4 quirks in ACCEPTANCE.md.
  Placed above 3.4-ii/3.4-iii/4.x/5.x: GOAL criterion 1 (suite screens) precedes games and TUI.
  (Done AS SPLIT, M4 quirks NOT re-claimed: the record spans 5 distinct behaviours, so this ran as
  iii-d-1 = row 1 only — `logical_vf_reset` flag + the 8xy1/2/3 arms in chip8-core/src/lib.rs,
  chip8-core/tests/logical_vf_reset.rs red-first (compile-red: unknown field), 5 tests green,
  CHECKS.md += logical-vf-reset-8xy123 (seen FAILED 3 with the default flipped true)). Experiment
  recorded in NOTES.md: with the default ON, corax+ and 4-flags goldens stay byte-identical and the
  quirks.png sampled diff drops 70 -> 56 (row 1 y1-4 becomes exactly the ref's narrow "ON"), but the
  default stays OFF here because PLAN forbids re-recording the result golden before diff 0 — rows
  2/3/4/5 still differ, so M4 stays un-reclaimed and check-milestones is unchanged (3 parked FAILs).
- [x] 2.12c-iii-d-2 Row 2 (mem): flip `load_store_inc_i` default to ON in
  `chip8-core/src/lib.rs` (`Quirks::default`) + one red-first test in a new
  `chip8-core/tests/` file (FX55/FX65 with I advancing). Verify with the /tmp/opencode/d1-diff.py
  pattern: the result run's row-2 mark (y6-9) must become the ref's narrow "ON"; do NOT re-record
  the golden (diff is not 0 yet). (Done: chip8-core/tests/load_store_default.rs red-first
  "0 passed; 2 failed" (I stayed 0x300) -> default flipped -> 2 passed; mem_fx55_fx65.rs
  quirk-off cases + initial_state.rs pin updated to match the new default; corax+/4-flags
  goldens byte-identical (cmp SAME); body run row-2 y6-9 == ref narrow ON exactly, sampled
  diff 56 (row 1 back to OFF — logical_vf_reset default stays OFF per d-1); golden stale by
  design (504 vs 510 lit px, m4 FAILs at 99% until iii-d-5); ./verify.sh OK.)
- [x] 2.12c-iii-d-3 Row 4 (clip): flip `wrap` default to OFF in `Quirks::default` + one red-first
  test asserting a clipped draw at the screen edge with the default config. NOTE: this flips the
  existing wrap default, so 1-chip8-logo/2-ibm-logo/3-corax+/4-flags goldens must be re-checked —
  if any of them changes, record it and re-scope (a per-ROM config, not a global default).
  (Done: chip8-core/tests/draw_clip_default.rs red-first "0 passed; 2 failed" on wrap:true ->
  `wrap: false` -> 2 passed; initial_state.rs pin updated; all 4 goldens re-checked byte-identical
  (cmp SAME x4 — no re-scope); ./verify.sh OK; result golden stale 98% (514 vs 510 lit px).
  FINDING: the flip changes ONLY row 4 (d2-vs-d3 dump): the mark becomes ref's narrow ON
  (x42-47) but gains extra x50-57 content the ref lacks -> row-4 sampled diff 14->24, total
  56->66 (row 4 WORSE); d-5 must resolve the extra content before re-recording.)
- [x] 2.12c-iii-d-4pre-1 Prereq for d-4a (NOTES: d-4a attempt 1 died on error[E0609] no field
  `shift_vy_into_vx` — the test cannot compile because the flag only lands in d-4b below):
  chip8-core/src/lib.rs ONLY, one edit — add `pub shift_vy_into_vx: bool` to the `Quirks` struct
  (~line 16) and `shift_vy_into_vx: false` to `Quirks::default()` (~line 30); read lib.rs only at
  offsets ~10-35, never whole; do NOT touch the 0x8 match arms (that stays d-4b). Then
  `cargo build -p chip8-core` must compile clean, so shift_vy_into_vx.rs compiles and its red is a
  runtime assert failure (default OFF), not E0609; log in NOTES.md.
  (Done: field + `shift_vy_into_vx: false` default in lib.rs; TDD via new
  chip8-core/tests/quirks_shift_vy_field.rs — compile-red E0609 first (3 errors),
  then "2 passed"; quirks_config.rs quirks_of() literal got the new field (bit 0x20);
  cargo test --workspace 41 suites ok, ./verify.sh -> "verify: OK"; CHECKS.md +=
  shift-vy-into-vx-field.)
- [x] 2.12c-iii-d-4a Row 5 (shift) red-first test: NEW file chip8-core/tests/shift_vy_into_vx.rs
  (pattern: d-1's tests/logical_vf_reset.rs) pinning the not-yet-existing `shift_vy_into_vx` flag
  (NOTES iii-c: our `shift_vf_reset` is the wrong dimension): default OFF; with it ON, 8xy6/8xyE
  shift Vy into Vx (Vx = Vy>>1 / Vy<<1, VF untouched). Run
  `cargo test -p chip8-core --test shift_vy_into_vx` ONCE, log the RED (expect error[E0609]: no
  field `shift_vy_into_vx` on type `Quirks`) in NOTES.md. No src edits, no default flip (d-5).
  (Done AS MERGED with d-4b's wiring, per HINTS.md: the harness gate fails a red-ending
  session (attempt 2 died exactly that way), and the E0609 expectation is stale — the field
  landed in d-4pre-1, so the red is a runtime assert. New chip8-core/tests/shift_vy_into_vx.rs
  (4 tests) red first "FAILED. 1 passed; 3 failed" (quirk-ON arms ignored the flag), then the
  lib.rs 0x8 arms 6=>/0xE=> wired for shift_vy_into_vx (Vy source, VF untouched; else-branch
  shift_vf_reset untouched) -> "ok. 4 passed"; workspace 42 suites ok 0 FAILED; ./verify.sh OK;
  checker unchanged 4 parked FAILs; 4-flags golden byte-identical (default stays false, d-5
  flips it). d-4b left unticked for the lead to re-scope; CHECKS.md bullet stays d-4c's job.)
- [x] 2.12c-iii-d-4c CHECKS.md record: grep CHECKS.md for the `load-store-default` bullet (d-2) and
  add a sibling `shift-vy-into-vx` bullet: seen failing error[E0609] pre-implementation (NOTES
  d-4a), passing post d-4b; row-5 body run unchanged until d-5 flips the default, result golden
  stays stale-by-design. One file, one bullet.
  (Done: sibling bullet added after shift-vy-into-vx-field — command
  `cargo test -p chip8-core --test shift_vy_into_vx` exits 0 = "ok. 4 passed; 0 failed"; can-fail
  proof re-run today in /tmp/opencode/d4c-qa with the wiring disabled -> "FAILED. 1 passed; 3 failed",
  matching NOTES d-4a's red; PLAN's E0609 expectation noted stale in the bullet — the field landed
  in d-4pre-1 so the red is a runtime assert; CHECKS.md only, ./verify.sh OK.)
- [x] regression [golden-quirks-result] — lead ruling 2026-12-10, replaces the auto-queued
  diagnosis, which blamed 5e66a2b "openloop: lead": that commit touched DOCS ONLY
  (ACCEPTANCE/CHECKS/DIRECTION/PLAN — `git show --stat` confirms no source change) and cannot
  alter emulator output. Measured this session: the body run matches
  roms/ref/5-quirks-result.ppm at only 98% of 2048 px (< goldens.min=100). Real cause: the
  golden was recorded pre-flip (01:30) and the intentional default flips 2.12c-iii-d-2
  (load_store_inc_i ON, row 2) + 2.12c-iii-d-3 (wrap OFF, row 4) changed the body run —
  CHECKS.md already records this arm "STALE BY DESIGN ... expected to FAIL until d-5". Do NOT
  revert the flips and do NOT re-record early: the re-record is 2.12c-iii-d-5's job and lands
  only at 0 sampled-px diff vs quirks.png. Discharged by d-5. (verify:
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm --input
  roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm
  /tmp/golden-quirks-result.ppm` exits 0)
- [x] 2.12c-iii-d-5a-i-1 Capture (NOTES.md only, zero source edits; split from the
  too-large d-5a-i — NOTES.md records the attempt-1 timeout, "increment likely too big"):
  run the body ROM once — `target/debug/chip8-cli --frames 5000 --input
  roms/inputs/quirks-body.txt roms/5-quirks.ch8 --screenshot /tmp/opencode/d5a-iii.ppm` —
  confirm rc=0 and the PPM is written (non-blank), paste both real outputs into NOTES.md.
  No comparison, no model claim yet — that is d-5a-i-2's job.
  (Done: rc=0, 6157-byte PPM at /tmp/opencode/d5a-iii.ppm, 1542 non-black bytes =
  514 lit px — non-blank, matches LESSONS's recorded body-run count; outputs pasted in
  NOTES.md; zero source edits, no comparison made; ./verify.sh OK.)
- [x] 2.12c-iii-d-5a-i-2 Investigate (NOTES.md only, zero source edits): the row-3 ("disp")
  dt/frames model — compare ONLY the row-3 ("disp") region of the d-5a-i-1 screenshot
  (/tmp/opencode/d5a-iii.ppm) against roms/ref/quirks.png (row-scoped byte cmp via a small
  /tmp/opencode script, never a full-file read), and record in NOTES.md the exact dt/frames-
  per-second behaviour that reproduces row 3 under `OPS_PER_FRAME = 10` and `run_frame`'s one
  dt/st tick per frame. NOTES-archive.md ALREADY diagnosed row 3 as "NOT a Quirks knob at all;
  depends on our dt/frames-per-second" — grep only that line, do NOT re-derive it. The extra
  row-4 content (x50-57) is ALREADY recorded as the d-3 finding — do NOT re-investigate it.
  This is the input d-5b (`run_frame` model) needs.
  (Done: row-3 compare + instrumented scratch run recorded in NOTES.md — ours v2=7/v3=0 -> OFF vs
  ref ON (14 px row diff); d-5b requirement: 30 <= ticks-per-iteration < 36 with 1 tick/frame;
  zero source edits, git status clean before NOTES/PLAN; ./verify.sh OK.)
- [x] 2.12c-iii-d-5a-ii Investigate (NOTES.md only, zero source edits): the remaining-flip list —
  grep ONLY `impl Default for Quirks` in chip8-core/src/lib.rs (one ~12-line function, never
  read the whole file) and combine it with the quirk signatures already in NOTES.md (d-4a: the
  3 shift_vy_into_vx quirk-ON tests pass with wiring; M4 row 5 still parked), then record in
  NOTES.md the exact list of flips the result screen still needs among logical_vf_reset /
  jump_offset / shift_vf_reset / shift_vy_into_vx. No ROM runs, no source edits. This is the
  input d-5c (`impl Default for Quirks` flag flips) needs.
  (Done: NOTES.md only — exactly TWO remaining flips for d-5c: logical_vf_reset and
  shift_vy_into_vx -> true (rows 1/5); jump_offset stays false (row 6 already matches,
  s2b) and shift_vf_reset stays false (pinned by 4-flags golden, wrong dimension);
  row 3 disp = d-5b's timing model, not a flip. Also: d-5c's PLAN test list is incomplete
  — logical_vf_reset.rs (run() uses defaults) and shift_shl.rs/shift_shr.rs (VF tests use
  Quirks::default()) also pin old defaults; full 4-file list in NOTES.md.)
- [x] 2.12c-iii-d-5b Fix the disp timing model — ONE function: `run_frame` in
  chip8-core/src/lib.rs (or the chip8-cli frame loop only if d-5a's NOTES findings point there),
  implementing exactly the model d-5a recorded; pin it with one focused test (extend
  chip8-core/tests/timer_tick.rs or add one small tests file). No default flips, no re-record yet.
  (Done: model (1) v-blank throttle in run_frame — a DxyN draw breaks the instruction loop
  after step(); dt/st still tick exactly once per frame even when the frame ends early.
  TDD: chip8-core/tests/draw_throttle.rs red first "FAILED. 2 passed; 2 failed" (v0=3/6 vs
  1/2), then "ok. 4 passed"; workspace green. Ground truth: body run rc=0, row-3 y11-14
  sampled-px diff vs quirks.png = 0 (was 14) — narrow ON mark, v2==6; all six other goldens
  byte-identical (cmp SAME x6); checker unchanged 4 parked FAILs (M4 result 97%, stale by
  design until d-5d-i); CHECKS.md += draw-throttle-8xyD + quirks-row3-disp-ref (row-3 check
  seen rc=1 on the pre-fix frame, diff 14); ./verify.sh -> "verify: OK".)
- [x] 2.12c-iii-d-5c Flip the remaining quirk defaults — ONE edit site: `impl Default for Quirks`
  in chip8-core/src/lib.rs, setting exactly the flags d-5a listed (wrap / load_store_inc_i stay
  as d-2/d-3 left them), plus updating only the tests that pin the old defaults
  (chip8-core/tests/initial_state.rs, chip8-core/tests/quirks_shift_vy_field.rs) so
  `cargo test --workspace` is green. Golden stays stale-by-design; no re-record yet.
  (Done: logical_vf_reset + shift_vy_into_vx -> true, one edit site; TDD via new
  chip8-core/tests/quirks_defaults_d5c.rs red "0 passed; 2 failed" pre-flip -> green;
  6 test files re-pinned (the d-5a-ii 5 + quirks_config's flags-screen test, which needed
  shift_vy pinned off in both runs); workspace 44 suites ok. Collateral: 4-flags golden
  now stale 99% (16 px, shift_vy cause proven by /tmp probe) — NOT re-recorded (unproven
  vs the suite's flags screen); all other goldens + menu SAME. Ground truth: result diff
  vs quirks.png 66 -> 24, only row 4 (d-3 x50-57 content) remains; checker baseline now
  "5 milestone(s) FAIL" (M4 flags 99% + M4 result 96% stale, M7x2, M8); ./verify.sh OK;
  CHECKS.md += quirks-defaults-d5c (seen red). NOTES.md has the real outputs.)
- [x] 2.12c-iii-d-5d-i-1a-1 Resolve the 0x85C-vs-0x85E load anomaly (DONE: verdict in NOTES.md —
  F265@0x67E loads V0..V2 so V2<-[0x85E] IS the clip result; handoff's "V1..V6/V2..V7"
  labels misread Fx65 (moves V0..Vx, x+1 regs); row-4 string chain 0x6A8-0x6C8 keyed on V2,
  domain {1,6,7,8} matches the clip test; F165@0x62A is the DISP.WAIT y=11 row).
  Original text:
  part 1): disassemble ONLY roms/5-quirks.ch8 file bytes 0x356–0x4CE (addr 0x556–0x6CE,
  the result-rendering section — bounded dump, never the whole ROM) to determine which of
  the F165 block loads at 0x628 (`a85cf165`) / 0x67C (`a85cf265`) actually fetches the
  clip result for row 4, given the clip result is stored at 0x85E (0x496/0x550
  `a85ef055`) but the results section loads from I=0x85C. Append the verdict to NOTES.md.
  No traced run, no source edits; do NOT redo the row-4 pixel decode, the 24-px body
  measurement, or the recorded probes (LESSONS).
- [x] 2.12c-iii-d-5e-i-1 Persist the suite reference (split from 5e-i — two new files,
  one per increment; TOP PRIORITY — it blocks every partial fix): `roms/ref/5-quirks-result.ppm`
  was recorded from OUR OWN output (2.12c-iii-a) and pins a screen known WRONG: row 4 draws
  the ERR1/ERR2 fail marks instead of the reference's "ON"; the fresh body run differs from
  the suite's quirks.png by 24/656 sampled px (rows y16-19 only — lead re-measured
  2026-12-10), so the cmp-vs-own-golden pin in m4()/golden() gives partial fixes no signal
  and invites blind re-recording. Copy /tmp/opencode/quirks.png to `roms/ref/quirks-ref.png`
  (/tmp is ephemeral; roms/ is git-ignored like the goldens). One new file, no code change,
  NO checker edit (m4() keeps its current cmp pin, so ./verify.sh stays green). Verify:
  `cmp /tmp/opencode/quirks.png roms/ref/quirks-ref.png` exits 0; paste the real output
  into NOTES.md. (Done: copied the suite ref (768x384 RGBA PNG, 11326 B — the same file
  quirksdiff.py samples at 12x block centres) to roms/ref/quirks-ref.png; cmp rc=0;
  git-ignored like the other goldens so nothing is staged; no checker edit, verify.sh OK.
  No CHECKS.md bullet: the cmp depends on ephemeral /tmp/opencode/quirks.png and would
  rot; 5e-ii's ratchet arm is the durable gate. Outputs in NOTES.md.)
- [x] 2.12c-iii-d-5e-i-2 Persist the ratchet floor (second half of 5e-i, after 5e-i-1):
  create the new tracked file `quirks-ratchet.min` containing exactly 24 (start value =
  today's measured 24/656 sampled-px diff of the fresh body run vs quirks.png). One new
  file, no code change, NO checker edit (m4() unchanged, so ./verify.sh stays green).
  Verify: `cat quirks-ratchet.min` prints 24 and `./verify.sh` still OK; paste both real
  outputs into NOTES.md. (Done: `printf '24\n' > quirks-ratchet.min` — `cat` prints 24,
  xxd `3234 0a` (newline like evidence.min); `./verify.sh` -> "verify: OK" unchanged (no
  code/checker edit); `git check-ignore` rc=1 so it is tracked; outputs in NOTES.md.)
- [x] 2.12c-iii-d-5e-ii Convert the 5-quirks-result golden pin into the reference ratchet
  (part 2 of 2, after 5e-i persisted roms/ref/quirks-ref.png + quirks-ratchet.min): change
  `scripts/check-milestones.sh` ONLY — m4()'s result arm computes the 2.12a sampled-px diff
  (12x block-centre, bright channel — the /tmp/opencode/quirksdiff.py pattern) of the fresh
  body frame vs roms/ref/quirks-ref.png instead of cmp against roms/ref/5-quirks-result.ppm,
  FAILing only when the diff EXCEEDS the ratchet in quirks-ratchet.min; print the actual
  diff every run; lower quirks-ratchet.min in the same commit as any fix that shrinks the
  diff, never raise it (same discipline as evidence.min/goldens.min). At diff 0 the arm
  equals the cmp pin and i-2b's re-record closes it. The 4-flags pin keeps its cmp form
  until re-verify 2.12a-1 measures it vs the suite's flags.png. (The two auto-queued
  regression lines for these goldens are deleted as misattributed duplicates:
  `git show --stat` re-verified 2026-12-10 — 5e66a2b and eaf1c97 are docs-only; the real
  causes are the intentional d-5c flips, fixed by d-5d-i-2 / re-verify 2.12a. Do NOT
  re-add or `git show` them.) Verify: `bash scripts/check-milestones.sh` prints the
  quirks-result reference diff 24 and that arm no longer FAILs on staleness alone (the
  other 4 FAILs — flags 99%, M7x2, M8 — stay), plus a deliberately worsened diff makes it
  exit 1 (prove the gate can fail per LESSONS, on a /tmp copy); paste both real outputs
  into NOTES.md.
  (Done: scripts/check-milestones.sh ONLY — quirks_ref_diff() helper (the quirksdiff.py
  pattern embedded in-script, PIL) + m4()'s result arm now FAILs only when the 2.12a
  sampled-px diff of the fresh body frame vs roms/ref/quirks-ref.png EXCEEDS
  quirks-ratchet.min, printing the diff every run; SKIP-with-note when the ref is absent
  (fresh clone), ratchet defaults to 0 if the file is missing. Real outputs: pre-edit
  baseline "FAIL M4 5-quirks-result golden FAIL (match 96% < goldens.min=100)" + "5
  milestone(s) FAIL"; post-edit "PASS M4 5-quirks result screen non-blank; reference diff
  24 <= quirks-ratchet.min=24" + "4 milestone(s) FAIL" (flags 99%, M7x2, M8 stay, exit 1
  from parked arms). Can-fail proof on the /tmp/opencode/qa5eii copy with a deliberately
  worsened all-white reference: "FAIL M4 5-quirks-result reference diff 1540 >
  quirks-ratchet.min=24", rc=1; CHECKS.md += quirks-result-reference-ratchet, its command
  seen rc=1 on qa / rc=0 on the real tree. ./verify.sh -> "verify: OK". No test file: bash
  checker change per the repo's checker-increment pattern (2.12c-iii-b/3.2b-ii/3.3a-ii);
  the pre-edit arm FAIL is the observed red state. 4-flags cmp pin untouched; golden
  re-record stays i-2b's job at diff 0.)
- [x] 2.12c-iii-d-5d-i-1a-2a Disassemble the four clip comparisons (bounded disasm ONLY,
  no run; NOTES.md only, zero source edits, zero ROM runs — split from the too-large
  i-1a-2, which died twice on the ~100k context cap, 107.0k/108.7k; LESSONS "keep
  increments tiny"; the old increment's "traced body run" half is UNREACHABLE —
  `grep trace chip8-cli/src/main.rs` finds no trace mode and source edits are forbidden —
  so it is deleted, not retried). Using i-1a-1's resolved load: bounded disasm of
  roms/5-quirks.ch8 file bytes 0x22E–0x298 (addr 0x42E–0x498, the four clip comparisons ->
  V0=1/6/7/8 stored at 0x85E) with the capped /tmp/opencode/d5di1a1-dis.py pattern (i-1a-1
  did 188 instrs at 41.4k context — this range is smaller); cap EVERY command output with
  `head -40`; grep-only on /tmp/opencode/quirks.dis for the string-selection branch
  (ON @0x9A5 vs ERR1 @0x9C5 vs ERR2 @0x9CA). Record in NOTES.md, for each of the four
  comparisons: the opcode semantics (registers/addresses read, what is compared, the V0
  result it produces). No divergence verdict yet — that is i-1a-2b's job.
  (Done: NOTES.md record — 54-instr bounded disasm (quirks.dis xxd-verified byte-identical +
  fresh d5di1a2a-dis.py run), all four clip comparisons + the wrap check decoded with their
  V5..V9 probe provenance and V0 results {1,6,6,6} + wrap {7}, store A85E/F055 -> mem[0x85E];
  domain stored here is {0,1,6,7} — 8=ERR3 comes from the hires path, noted; string chain
  0x6A8-0x6C8 anchors 0x9A5/0x9C5/0x9CA confirmed. Old dis.py 6xkk/8xyF mislabels flagged.
  No verdict, no source edits, no ROM runs; ./verify.sh OK.)
- [x] 2.12c-iii-d-5d-i-1a-2b-a Bounded API recon for the clip-probe replay test (grep-only
  with `head -40` caps, zero source edits, zero ROM runs, NOTES.md append ONLY — do NOT
  re-disassemble: NOTES 2.12c-iii-d-5d-i-1a-2a already records all four comparisons and the
  probe draws; the 2b/2b-alt deaths were context overflow, not missing facts). Record in
  NOTES.md the exact chip8-core public surface one integration test needs: the `step()`
  entry point, how to write sprite bytes to memory at I, how to preset Vx/Vy/V0, and the
  config/quirk struct field names for wrap, logical_vf_reset and the d-5b throttle timing
  (grep-only on chip8-core/src/lib.rs and the config module; never a full file read).
  ./verify.sh unchanged -> OK.
  (Done: NOTES.md record appended — `step()` lib.rs:118 (fetch big-endian at pc, pc+=2),
  all Emulator fields pub (memory/display/v/i), sprite-write + V-preset + load_rom opcode
  patterns from tests/draw_clip_default.rs, Quirks fields wrap:14 / logical_vf_reset:23,
  quirks_of() full-literal pattern quirks_config.rs:22; FINDING: d-5b throttle is NOT a
  config field — hardcoded in run_frame lib.rs:364-377 (break after any 0xD draw), so the
  throttle replay must use run_frame; 0xD arm writes v[0xF] unconditionally —
  logical_vf_reset only affects 8xy1/2/3. Zero source edits, zero ROM runs; ./verify.sh OK.)
- [x] 2.12c-iii-d-5d-i-1a-2b-b Create chip8-core/tests/clip_probe_replay.rs (ONE new file,
  ONE test, no config flips): replay the first vertical clip probe from NOTES i-1a-2a
  (probe draw (28,29,n=6) overflowing the bottom edge -> VF-captured V5, then the recorded
  comparison pair 0x482 SKIP_NE V5,0 / 0x484 LD V0,01; constants OFF=0 ON=1) against the
  default-config core via the API recorded in 2b-a, and PIN the current (diverging) VF and
  V0 values with green assertions matching observed behavior — the test must pass as written,
  pinning the diverging value, not the ref's. `cargo test -p chip8-core --test
  clip_probe_replay` exits 0; ./verify.sh -> OK.
  (Done: tests/clip_probe_replay.rs, ONE test
  vertical_probe_first_comparison_pins_current_values — replays ROM 0x430-0x444 + 0x480-0x484
  (A9D4/601C/611D/D016/6016/6102/D012/85F0/6000/4500/6001) with the real cursor sprite
  fe fe fe fe 0a 1f at 0x9D4, default config, 11x step(). PINS observed: VF=0 after both
  draws (blank -> no collision), V5=0, V0=1 (ON), pc=0x216 (no skip), 21+14 lit px, bottom
  overflow clipped not wrapped. FINDING for 2b-c: comparison 1 is NOT the divergence point —
  V5=0 -> V0=1 matches the ref's ON; the divergence must come from comparisons 2-4 or the
  wrap check (default wrap:OFF -> wrap probe fully off-screen -> V9=0 != 4 -> V0=7 ERR2,
  analysis only, unverified). Red proven: first run RED on wrong col math (0xFE = cols 0-6,
  px 28-34); scratch-copy clip-break removal -> RED. ./verify.sh OK, 45 suites.)
- [x] 2.12c-iii-d-5d-i-1a-2b-c-1 Split from 2b-c (three config tests + a verdict exceeded
  one focused change): extend chip8-core/tests/clip_probe_replay.rs (same file, one edit)
  with the wrap-ON dimension — add ONE test replaying the first vertical clip probe from
  NOTES i-1a-2a under wrap:ON with green assertions pinning observed values (passing as
  written, pinning our values, not the ref's). `cargo test -p chip8-core --test
  clip_probe_replay` exits 0; ./verify.sh -> OK.
  (Done: ONE test vertical_probe_first_comparison_under_wrap_on_pins_observed_values,
  emu.quirks.wrap=true is the only flip. PINS: 35 lit after the wrap draw (rows
  29-31 px 28-34 + wrapped rows 0-2: 0xFE->row0 px 28-34, 0x0A->row1 px 32,34,
  0x1F->row2 px 31-35), VF=0 both draws (row-2 px 22-28 vs 31-35 no overlap),
  49 lit after draw 2, V5=0, V0=1 (ON), pc=0x216. FINDING for 2b-c-4: wrap:ON does
  NOT change comparison 1 — V5=0 -> V0=1 identical to clip/default; wrap only moves
  overflow pixels to rows 0-2, VF unaffected. ./verify.sh OK.)
- [x] 2.12c-iii-d-5d-i-1a-2b-c-2 Extend chip8-core/tests/clip_probe_replay.rs (same file,
  one edit) with the logical_vf_reset-OFF dimension: ONE test replaying the same probe
  under logical_vf_reset:OFF with green assertions pinning observed values. `cargo test -p
  chip8-core --test clip_probe_replay` exits 0; ./verify.sh -> OK.
- [x] 2.12c-iii-d-5d-i-1a-2b-c-3 Extend chip8-core/tests/clip_probe_replay.rs (same file,
  one edit) with the d-5b throttle-timing dimension: ONE test replaying the same probe
  under the d-5b throttle timing with green assertions pinning observed values. `cargo
  test -p chip8-core --test clip_probe_replay` exits 0; ./verify.sh -> OK.
  (Done: ONE test vertical_probe_first_comparison_under_throttle_timing_pins_observed_values
  — same 11-instruction program driven through run_frame (no quirk flips; dt/st preset 5).
  PINS the frame split the throttle produces: f1 pc=0x208 after 4 instrs (break at D016),
  21 lit, VF=0; f2 pc=0x20E after 3 instrs (break at D012), 35 lit, VF=0; f3 V5=0, V0=1
  (ON), pc=0x222 = 4 real instrs + 6 zero-padded no-op slots consuming the full budget;
  dt/st tick once per frame (5->4->3->2). VERDICT INPUT for c-4: the throttle changes WHEN
  instructions run, not their values — comparison 1 pins V5=0 -> V0=1 (ON), identical to
  default/wrap:ON/logical-off. Red proven in /tmp/opencode/qa-2bc3 with the run_frame
  break disabled -> "FAILED. 3 passed; 1 failed"; restored -> "ok. 4 passed". No CHECKS.md
  bullet (unit pin, not a ROM/reference compare). ./verify.sh OK, 45 suites.)
- [x] 2.12c-iii-d-5d-i-1a-2b-c-4a Split from c-4 (failed attempt; verdict entry never landed
  per NOTES.md's recorded fix). NOTES.md ONLY, one append, no test/source edits: verdict
  paragraph 1 — comparison 1 (0x480-0x484) is NOT the divergence point and already yields the
  ref's V0=1 (ON) under EVERY pinned config: default, wrap:ON, logical_vf_reset:OFF and the
  d-5b throttle (run_frame) all pin V5=0, V0=1, VF=0 both draws, pc=0x216 (throttle f3 0x222)
  in chip8-core/tests/clip_probe_replay.rs. Cite the recorded "test result: ok" verdict-input
  lines in NOTES.md (2b-b, c-1, c-2, c-3 entries) instead of reusing the failed attempt's
  wrong diffstat citation; quote the ACTUAL `git show --stat` numbers of the NOTES.md-only
  commit. `cargo test -p chip8-core --test clip_probe_replay` -> "ok. 4 passed"; ./verify.sh
  -> OK.
- [x] 2.12c-iii-d-5d-i-1a-2b-c-4b NOTES.md ONLY, one append to the c-4 verdict entry from
  c-4a, no test/source edits: verdict paragraph 2 — remaining divergence candidates marked
  explicitly UNVERIFIED (analysis only, zero new runs): the wrap check V9!=4 -> V0=7 (ERR2)
  under wrap:OFF, and comparisons 2-4 at 0x486-0x490 (SKIP_EQ V5,V8 -> V0=6; STORE V0 ->
  mem[0x85E]; this lo-res range's domain {0,1,6,7}, 8=ERR3 only via the hires path). State
  this verdict is i-1a-3's input; M4 quirks is NOT re-claimed (reference diff stays 24; lower
  quirks-ratchet.min as fixes land, never raise). ./verify.sh -> OK.
- [x] 2.12c-iii-d-5d-i-1a-2b-c-4c PLAN.md ONLY, one edit: mark the c-4 item `- [x]` and append
  a `(Done: ...)` annotation per the c-1/c-2/c-3 convention — verdict appended in c-4a/c-4b,
  wrap hypothesis UNVERIFIED, no behavioural change, diffstat citation corrected per NOTES.md's
  recorded fix. ./verify.sh -> OK.
  (Done: ticked + this annotation. Verdict lives in NOTES.md: paragraph 1 (comparison 1 at
  0x480-0x484 NOT the divergence — V5=0/V0=1 ON pinned under all four configs in
  clip_probe_replay.rs, "ok. 4 passed") in c-4a (commit 62c771c, actual `git show --stat`:
  NOTES.md +22/-0); paragraph 2 (remaining candidates wrap:OFF V9!=4 -> V0=7 ERR2 +
  comparisons 2-4 -> V0=6, both explicitly UNVERIFIED, analysis only; i-1a-3's input) in
  c-4b (commit 20103fb, actual `git show --stat`: NOTES.md +26/-0). No behavioural change —
  zero source/test edits, M4 quirks NOT re-claimed (reference diff stays 24 <= ratchet).
  Diffstat citation corrected per NOTES.md's recorded fix: the failed c-4 attempt's
  "NOTES.md +13" was wrong (QA-measured real: NOTES.md +17/-0 + PLAN.md +5/-1, reflog-
  verified), replaced by the actual commit numbers above. ./verify.sh -> "verify: OK".)
- [ ] regression [golden-quirks-result]: check `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm /tmp/golden-quirks-result.ppm` passed at 96d8192 but fails since 5e66a2b "openloop: lead". Read `git show 5e66a2b`, find why that change broke it and fix it without losing what that change added. (verify: `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm /tmp/golden-quirks-result.ppm` exits 0)
- [ ] regression [golden-flags]: check `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8 && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` passed at 21f9244 but fails since eaf1c97 "openloop: regression queued". Read `git show eaf1c97`, find why that change broke it and fix it without losing what that change added. (verify: `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8 && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` exits 0)
- [ ] 2.12c-iii-d-5d-i-1a-3 Explain WHY it diverges and name the exact fix site: from
  i-1a-2's diverging opcode, decide among (a) unflipped quirk dimension, (b) VF
  logical_vf_reset interaction, (c) d-5b throttle timing; record the verdict plus the one
  edit site inside `step` (chip8-core/src/lib.rs) that i-2a must apply, into NOTES.md.
  Analysis of what i-1a-1/i-1a-2 already produced — no new runs, zero source edits.
- [ ] 2.12c-iii-d-5d-i-1b Resolve the stray-2px double-draw hypothesis {(55,17),(56,17)}
  (4th glyph = '2' XOR that run; handoff "not yet done": why v0 before CALL 29C matters).
  grep-only on /tmp/opencode/quirks.dis for drawText @0x29C / drawChar @0x302: confirm or
  refute that string[0] (loaded to VC @0x29C) is drawn twice via the CALL @0x29E, using
  the capped row-scoped dump pattern of /tmp/opencode/d5b-row3.py on the EXISTING body
  frame /tmp/opencode/d5b-body.ppm (no re-measurement, no re-fetch); paste the verdict +
  the confirmed one-edit site in `step` (chip8-core/src/lib.rs) into NOTES.md. Zero
  source edits; feeds i-2a.
- [ ] 2.12c-iii-d-5d-i-2a Apply the row-4 fix i-1 identified (split from the too-large
  i-2 — fix vs golden re-record, one focused change each; i-2 absorbs the auto-queued
  regression line, deleted here as a misattributed duplicate: its blamed commit 5e66a2b
  is docs-only (`git show --stat` verified: ACCEPTANCE/CHECKS/DIRECTION/PLAN only), so
  do NOT read it and do NOT revert the intentional d-2/d-3/d-5c flips — the checked
  ruling above ("regression [golden-quirks-result] — lead ruling 2026-12-10") records
  this). If i-1 found an emulator behaviour fix: ONE source edit in chip8-core + one
  red-first test (d-5c pattern, red->green same session). If i-1 found no fix (the ref
  row unreachable), record that verdict in NOTES.md and re-scope — never re-record
  early; i-2b is then unreachable.
- [ ] 2.12c-iii-d-5d-i-2b Close the golden-quirks-result regression — re-record
  `roms/ref/5-quirks-result.ppm` ONLY at 0 sampled-px diff vs quirks.png (only after
  i-2a landed a fix): `target/debug/chip8-cli --frames 5000 --screenshot
  roms/ref/5-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8`,
  then `python3 /tmp/opencode/quirksdiff.py roms/ref/5-quirks-result.ppm` must print 0.
  One golden file; paste both real outputs into NOTES.md. (verify:
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm
  --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm
  /tmp/golden-quirks-result.ppm` exits 0 AND `python3 /tmp/opencode/quirksdiff.py
  /tmp/golden-quirks-result.ppm` prints 0)
- [ ] re-verify: 2.12a-1 measure the 4-flags screen vs the suite's documented pass screen
  (split from the too-large "re-verify: 2.12a (4-flags golden + 'byte-match the suite's
  pass screens' claim)" — measure vs act, one focused change each; regression
  [golden-flags] is misattributed, auto-queued line deleted here: blamed commit eaf1c97
  is docs-only (PLAN.md +1 line, `git show --stat` verified); the real cause is the
  intentional d-5c flip (shift_vy_into_vx default ON, a7621ba) that changed the 4-flags
  screen by 16 px (rows y12-13/y23-24, cols 9-15/53-59; NOTES d-5c probe: logical-off
  still differs => shift_vy_into_vx is the cause). The golden was recorded under the old
  config, so it is STALE (checker match 99% < 100, measured 2026-12-10) — do NOT revert
  the flip, do NOT re-record blind (DIRECTION watch). Steps, NOTES.md + /tmp/opencode
  scratch only, ZERO source/golden edits: (1) fetch the suite's documented 4-flags pass
  screen ONCE into /tmp/opencode/flags.png — exact URL verified 2026-12-10 (HTTP 200):
  `curl -s -o /tmp/opencode/flags.png https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/flags.png`
  (same repo layout as quirks.png, durable copy already at roms/ref/quirks-ref.png;
  never commit); (2) fresh run
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/opencode/flags-now.ppm
  roms/4-flags.ch8` and diff it vs flags.png with the 2.12a method (12x block-centre
  sampling, bright-channel threshold; pattern /tmp/opencode/quirksdiff.py, capped output);
  paste the real diff count into NOTES.md.
- [ ] re-verify: 2.12a-2 act on 2.12a-1's measured diff — the 4-flags golden decision.
  (3a) 0 diff -> re-record `roms/ref/4-flags.ppm` from the 2.12a-1 run (one golden file);
  (3b) nonzero diff -> record the differing rows/cols + root-cause hypothesis in NOTES.md
  and file the fix increment — never re-record. Verify:
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8
  && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` exits 0 (only after a 3a re-record).
- [ ] 2.12c-iii-d-5d-ii Close-out, step ii of 2: reclaim M4 quirks in ACCEPTANCE.md —
  NOT on "no M4 FAIL" alone: since 2.12c-iii-d-5e the quirks-result arm is a reference
  ratchet that passes at any diff <= quirks-ratchet.min, so require the measured reference
  diff == 0 (`python3 /tmp/opencode/quirksdiff.py /tmp/golden-quirks-result.ppm` prints 0
  after i-2b re-recorded at diff 0) AND the 4-flags arm green (re-verify 2.12a re-recorded
  at 0 diff or its filed fix landed); M7x2/M8 stay parked FAILs. One checker run + one doc
  edit; paste the real output into NOTES.md.
- [ ] 3.4-ii-a [ux] Tester measurement re-run — NOTES.md's failure note already records
  the diagnosis (goal IS met, no source defect; do NOT re-investigate): `head -2
  roms/inputs/keypad.txt > /tmp/opencode/keypad-first.txt` (first press/release pair, key
  1 at frames 20/70), then `target/debug/chip8-cli --frames 2000 --screenshot` on
  roms/6-keypad.ch8 three ways: with `--input /tmp/opencode/keypad-first.txt` ->
  /tmp/opencode/keypad-press.ppm, without --input -> /tmp/opencode/keypad-nokey.ppm, and
  with a deliberately wrong key script -> /tmp/opencode/keypad-wrong.ppm; record rc, PPM
  byte size, lit-px count (R>200), and the lit-px series at the settled frame counts
  actually measured (the failed run measured 83/201/328/120/137 — report your own real
  numbers). Raw numbers only, no claims; /tmp/opencode scratch files only.
- [ ] 3.4-ii-b [ux] Tester pixel diff, raw results only: diff keypad-press.ppm vs
  keypad-nokey.ppm pixel bytes (reuse the cmp/od pattern of golden() in
  scripts/check-milestones.sh — grep it, don't read the whole file), list the
  differing-pixel row range and confirm it sits inside the 4x4 grid area (failed run:
  y[2,30], 2 colours, 137 lit grid vs 328 lit wait); cmp keypad-wrong.ppm vs
  keypad-nokey.ppm (failed run: byte-identical) and cmp the settled press PPM vs the
  roms/ref/6-keypad.ppm golden (failed run: identical). Scratch files only.
- [ ] 3.4-ii-c [ux] Tester record: write the 3.4-ii entry in NOTES.md from ii-a/ii-b's
  real numbers ONLY — grid advances per key press (the measured lit-px series), where the
  diff sits, wrong-key run == no-input run, settled screen == golden. Do NOT include the
  two sentences NOTES.md's failure note flags as overstated ("stability range 150..5000";
  "15 of 16 isolated flashes, first press is the transition"); if a stability fact is
  wanted, cite the already-recorded 3.2a-ii settled-frame identity (grep NOTES-archive.md)
  instead of a new range. One touched file: NOTES.md.
- [ ] 3.4-iii [ux] Tester: beep ROM run completes — one CLI invocation:
  `target/debug/chip8-cli --frames 600 roms/7-beep.ch8`, confirm exit 0 (same run as
  m6() in scripts/check-milestones.sh); report both real outputs in NOTES.md.

## Phase 4 — real game (M7)

- [ ] 4.1-i Br8kout title: run `roms/br8kout.ch8` 60 frames headless → non-blank title
  frame (brick rows up top, paddle at bottom); record the title golden in `roms/ref/`.
  One new file. Verify: a fresh 60-frame run is byte-identical to the recorded golden
  (`cmp` exits 0); paste output into NOTES.md.
- [ ] 4.1-ii Br8kout title checker: wire the br8kout title pixel-match into
  `scripts/check-milestones.sh`. One file. Verify: `scripts/check-milestones.sh` runs and
  reports the br8kout title golden match; paste output into NOTES.md.
- [ ] 4.2-i Br8kout liveness script: write `roms/inputs/br8kout.txt` (A/D paddle press
  events across frames, 3.1b format). One new file. Verify: running br8kout with it exits 0
  and the frame after scripted input DIFFERS from the 4.1-i title frame and is non-blank;
  paste both real outputs into NOTES.md.
- [ ] 4.2-ii Br8kout gameplay golden: record the gameplay golden in `roms/ref/` from the
  4.2-i post-input run (visually confirmed). One new file. Verify: a fresh 4.2-i scripted
  run is byte-identical to the recorded golden (`cmp` exits 0); paste output into NOTES.md.
- [ ] 4.2-iii Br8kout liveness checker: the checker asserts the post-input frame differs
  from the title AND matches the 4.2-ii golden. One file (`scripts/check-milestones.sh`).
  Verify: `scripts/check-milestones.sh` M7 br8kout PASS (differs + golden match); paste
  output into NOTES.md.
- [ ] 4.3a-i Danm8ku title: same steps as 4.1-i — run `roms/danm8ku.ch8` 60 frames
  headless → non-blank title frame; record the title golden in `roms/ref/`. One new file.
  Verify: a fresh 60-frame run is byte-identical to the recorded golden (`cmp` exits 0);
  paste output into NOTES.md.
- [ ] 4.3a-ii Danm8ku title checker: wire the danm8ku title pixel-match into
  `scripts/check-milestones.sh`. One file. Verify: `scripts/check-milestones.sh` runs and
  reports the danm8ku title golden match; paste output into NOTES.md.
- [ ] 4.3b-i Danm8ku liveness script: same steps as 4.2-i — write `roms/inputs/danm8ku.txt`
  (key press events across frames, 3.1b format). One new file. Verify: running danm8ku with
  it exits 0 and the frame after scripted input DIFFERS from the 4.3a-i title frame and is
  non-blank; paste both real outputs into NOTES.md.
- [ ] 4.3b-ii Danm8ku gameplay golden: same steps as 4.2-ii — record the gameplay golden in
  `roms/ref/` from the 4.3b-i post-input run (visually confirmed). One new file. Verify: a
  fresh 4.3b-i scripted run is byte-identical to the recorded golden (`cmp` exits 0); paste
  output into NOTES.md.
- [ ] 4.3b-iii Danm8ku liveness checker: same steps as 4.2-iii — the checker asserts the
  post-input frame differs from the title AND matches the 4.3b-ii golden. One file
  (`scripts/check-milestones.sh`). Verify: `scripts/check-milestones.sh` M7 danm8ku PASS
  (differs + golden match); paste output into NOTES.md.
- [ ] 4.4-a [ux] Tester opens the br8kout goldens (4.1-i title + 4.2-ii gameplay) and runs
  the 4.2-i scripted command, confirms bricks/paddle are visible and the gameplay frame
  differs from the title frame, reports in NOTES.md. (Split from 4.4 — one ROM per
  increment.)
- [ ] 4.4-b [ux] Tester opens the danm8ku goldens (4.3a-i title + 4.3b-ii gameplay) and runs
  the 4.3b-i scripted command, confirms bullets are visible and the gameplay frame differs
  from the title frame, reports in NOTES.md. (Split from 4.4 — one ROM per increment.)

## Phase 5 — terminal play (M8)

- [ ] 5.1a TUI render function: draw the 64x32 display to row strings with unicode
  half-blocks (▀ ▄ █ + space); the row-string render function is unit-testable.
- [ ] 5.1b TUI wiring: `chip8-cli --tui` prints those rows to stdout using ANSI
  alternate-screen enter/exit; smoke: run danm8ku and see the screen.
- [ ] 5.2a Raw terminal without unsafe: set/restore the terminal via `stty` through
  `std::process::Command` (chip8-cli). Verify: `./verify.sh` OK; the terminal is not
  left in raw mode after a run.
- [ ] 5.2b Keypad mapping: map the 1234/QWER/ASDF/ZXCV rows to keypad 0-F;
  key-mapping unit test. Verify: `cargo test` — the new mapping test passes.
- [ ] 5.3a Play loop pacing: ~60 Hz frame pacing + per-frame instruction budget in the
  TUI loop (chip8-cli/src/main.rs); the per-frame dt/st decrement already lands in 3.3
  via `run_frame`, so nothing to add here. Verify: `./verify.sh` OK; a timed TUI smoke
  run of danm8ku advances ~60 frames/s, not unbounded.
- [ ] 5.3b Play loop exit: Esc (0x1b) exits cleanly — restore stty, exit 0
  (chip8-cli/src/main.rs). Verify: Esc in `--tui` exits 0 and the terminal is restored.
- [ ] 5.5 [ux] Tester plays danm8ku over SSH like a user: screen renders with half-blocks,
  keys respond, Esc exits cleanly with no garbled terminal; reports in NOTES.md.

## Phase 6 — evidence ratchet and final proof (M9)

- [ ] 6.1a Upgrade the evidence metric to golden pixel-match % (split from 6.1 — the
  rebase spans two coupled files, so build the metric first; 1.15: "6.1 later upgrades
  the metric to golden pixel-match %"): `scripts/evidence.sh` computes the logo run's
  pixel-match % against `roms/ref/1-chip8-logo.ppm` with the 2.12a method (12x
  block-centre sampling, bright-channel threshold) and prints it — expect 100 (the logo
  frame is byte-identical to the golden per 1.12/1.14/2.13 QA). Keep this increment's
  pass/fail on the existing non-blank vs `evidence.min` comparison unchanged so
  ./verify.sh stays green. One file (`scripts/evidence.sh`). Verify:
  `scripts/evidence.sh` exits 0 printing the logo match %; paste the real output into
  NOTES.md.
- [ ] 6.1b Raise evidence.min to the pixel-match % ratchet (rebase half of 6.1): switch
  `scripts/evidence.sh`'s pass/fail from the non-blank byte count to the golden
  pixel-match % computed in 6.1a, and raise `evidence.min` from 1.15's 1560-byte floor
  (vacuous — any non-blank frame passes) to the proven floor 100 (% match vs the
  byte-identical logo golden); strictly stronger, never lowered (monotonic ratchet).
  The comparison switch and the `evidence.min` value change together in this one
  increment because the ratchet's unit changes with the metric — do not split further,
  or ./verify.sh sits red between increments. verify.sh already calls evidence.sh — no
  change there. Verify: `scripts/evidence.sh` exits 0 on the current tree AND a one-off
  deliberately blank screenshot makes it exit 1 (paste both real outputs, as 1.15 did);
  ./verify.sh OK.
- [ ] 6.2 Final proof: run `scripts/check-milestones.sh` (expect all 9 PASS),
  `./verify.sh`, and `scripts/evidence.sh`; paste all real output into NOTES.md; confirm
  `git status` shows no build output and no `*.ch8` staged.
- [ ] 6.3 [ux] Tester runs `./verify.sh`, `scripts/evidence.sh` and
  `scripts/check-milestones.sh` like a user, confirms the PASS output is honest and
  NOTES.md holds the pasted evidence, reports.

Done = every checkbox ticked with pasted real output and `check-milestones.sh` all PASS.
