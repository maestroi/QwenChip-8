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


## Phase 1 — workspace, CI, headless pixels (M1, M2, M3)


## Phase 2 — full opcode set, suite passes (M4)

Each increment = one opcode family + unit tests, Timendus suite defaults.

Step 1 of 3, "Strengthen M4 quirks" (the revisit 2.12b deferred to input work —
3.1b has landed): the [x] golden proves only the MENU screen (quirks-platform.png);
the suite's test BODY — the documented all-pass result screen (quirks.png) — has
never run, so GOAL criterion 1 is not yet met for quirks. Attempt 1 timed out
(NOTES.md: "increment likely too big"); every prerequisite exists — `--input` is
wired (3.1b) and its smoke test already proved `10 f press` leaves the 5-quirks menu
(312 lit px vs 316 menu px) — so there is no investigation increment: NOTES.md
records both the diagnosis and the working script. Split into i1/i2:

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

## Phase 3 — keypad and beep (M5, M6)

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
