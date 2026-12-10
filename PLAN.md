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
- [x] 2.12a-0a Convert the m4 4-flags arm from the stale self-golden cmp pin to a
  reference ratchet, step 1 of 2 (split from 2.12a-0 — measurement vs the arm rewrite,
  one focused change each): fetch the reference and measure, absorbing re-verify
  2.12a-1's measurement steps (that line is merged here, not lost). Golden rule: the
  4-flags golden was recorded from our own output and is known-stale since the
  intentional d-5c flip — checker match 99% FAILs and the cmp form blocks every partial
  fix; ratchet it instead of planning to re-record later. Steps: (1) fetch the suite's
  documented flags screen ONCE (URL verified HTTP 200 2026-12-10, same repo layout as
  quirks.png; REFERENCES.md line 2):
  `curl -s -o roms/ref/flags-ref.png https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/flags.png`
  and confirm it is a real PNG (file size; roms/ is git-ignored — never commit);
  (2) fresh run `target/debug/chip8-cli --frames 5000 --screenshot
  /tmp/opencode/flags-now.ppm roms/4-flags.ch8` and measure the 2.12a sampled-px diff
  (12x block-centre, bright channel; quirks_ref_diff() in scripts/check-milestones.sh —
  grep it, don't read the whole file) of the fresh frame vs roms/ref/flags-ref.png.
  Zero tracked-file edits — one ignored reference PNG + /tmp scratch only. Verify: paste
  the measured diff and the PNG file size into NOTES.md (check-milestones.sh and
  verify.sh outputs unchanged — the 4-flags arm still FAILs at 99% as today).
   (Done: flags-ref.png fetched 12733 B, real PNG 768x384, git-ignored; fresh
   5000-frame run rc=0; measured diff vs flags-ref.png = 16 sampled px (rows
   12/13 + 23/24, 4 px each - the four flag bands); all-white control ref ->
   1553 (measure not vacuous); checker still "4 milestone(s) FAIL", verify.sh
   OK. 2.12a-0b initializes flags-ratchet.min at 16. Evidence in NOTES.md.)
- [!] 2.12a-0b Convert the m4 4-flags arm from the stale self-golden cmp pin to a
  reference ratchet, step 2 of 2 (split from 2.12a-0a): rewrite the m4 4-flags arm in
  `scripts/check-milestones.sh` to the quirks-arm pattern (5e-ii): PASS at diff <= a NEW
  tracked `flags-ratchet.min` initialized to 2.12a-0a's measured diff (never raised;
  lower it in the same commit as any fix that shrinks it) and print "reference diff
  N <= flags-ratchet.min" every run; the stale roms/ref/4-flags.ppm stays on disk for
  2.12a-2's 0-diff re-record decision. Zero source edits; one script file + one new
  ratchet file. Verify: `bash scripts/check-milestones.sh` prints the 4-flags reference
  diff and the arm green at the ratchet ("4 milestone(s) FAIL" becomes "3 milestone(s)
  FAIL": M7x2 + M8 remain); paste the real output into NOTES.md.
- [ ] regression [golden-quirks-result]: check `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm /tmp/golden-quirks-result.ppm` passed at 96d8192 but fails since 5e66a2b "openloop: lead". Read `git show 5e66a2b`, find why that change broke it and fix it without losing what that change added. (verify: `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm /tmp/golden-quirks-result.ppm` exits 0)
- [ ] regression [golden-flags]: check `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8 && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` passed at 21f9244 but fails since eaf1c97 "openloop: regression queued". Read `git show eaf1c97`, find why that change broke it and fix it without losing what that change added. (verify: `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8 && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` exits 0)
- [ ] 2.12a-0c Convert the m4 4-flags arm to the flags-ref.png reference ratchet (NEW
  `- [ ]` superseding the blocked 2.12a-0b in the parked 2.12 lineage — same work,
  re-scoped smaller: the green 2.12a-0a already fetched and measured the reference, so
  this is a script edit only, no fetch). Failing check: roms/4-flags.ch8 vs the stale
  self-recorded `roms/ref/4-flags.ppm` cmp pin — observed wrong output
  "FAIL M4 4-flags golden FAIL (match 99% < goldens.min=100)" (measured 2026-12-10;
  the golden is known-stale since the intentional d-5c shift_vy_into_vx flip, so the
  cmp form blocks every partial fix — convert it to a ratchet now, not a later
  re-record). Rewrite the m4 4-flags arm in `scripts/check-milestones.sh` to the
  quirks-arm pattern (5e-ii): PASS at diff <= a NEW tracked `flags-ratchet.min`
  initialized to 16 (2.12a-0a's measured 2.12a sampled-px diff vs `roms/ref/flags-ref.png`,
  quirks_ref_diff() — grep it, don't read the whole file; never raised; lower it in the
  same commit as any fix that shrinks it) and print "reference diff N <= flags-ratchet.min"
  every run; the stale `roms/ref/4-flags.ppm` stays on disk for re-verify 2.12a-2's
  0-diff re-record decision. Zero source edits; one script file + one new ratchet file
  (`flags-ratchet.min`, contents `16`). Verify: `bash scripts/check-milestones.sh` prints
  the 4-flags reference diff (expect 16) and the arm green at the ratchet —
  "4 milestone(s) FAIL" becomes "3 milestone(s) FAIL" (M7x2 + M8 remain); paste the real
  output into NOTES.md.


Lead ruling 2026-12-10 (MVP first): the remaining M4 conformance increments (row-4
chain i-1a-3/i-1b/i-2a/i-2b, re-verify 2.12a-2, d-5d-ii close, and the new ref-persist
strengthening) are PARKED in "Phase 2b" BELOW the MVP work (Phase 4 games, Phase 5 TUI):
the product must run end to end and be playable before exact conformance/polish, and
none of these increments blocks booting or playing a real ROM (M1/M2/M3/M4-corax/M5/M6
all PASS headless today). The two auto-queued "regression [golden-quirks-result] /
[golden-flags]" lines are DELETED as misattributed (blamed commits 5e66a2b/eaf1c97 are
docs-only, `git show --stat` verified twice; real causes: the intentional d-5c flips +
stale self-recorded goldens — PLAN-archive lead ruling + DIRECTION watch item 1: delete
on sight, do not investigate, do not `git show` them again). The 3.4-ii-a/b/c and
3.4-iii tester re-measurement increments are DELETED: M5/M6 already PASS in
scripts/check-milestones.sh on every run with real output in NOTES.md, and NOTES.md's
failure note says the goal IS met with no source defect — re-measuring a green
milestone serves nothing.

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

## Phase 2b — M4 conformance close (parked below the MVP per the 2026-12-10 lead ruling
above; none of it blocks booting or playing a real ROM; dependency order: wrap probe test
-> disasm analysis -> row-4 fix -> re-record at 0 diff -> flags golden decision -> M4
close -> golden strengthening)

- [!] 2.12c-iii-d-5d-i-1a-3 (re-scoped 2026-12-10 lead: the analysis-only version timed
  out twice as "too big", and DIRECTION's watch says the chain must CHANGE a measured
  value, not add more notes) Verify the NOTES c-4b wrap:OFF ERR2 hypothesis with ONE
  bounded replay test: extend chip8-core/tests/clip_probe_replay.rs (same file, one
  edit — the proven c-2/c-3 pattern) with a test replaying the row-4 wrap-probe sequence
  under the DEFAULT quirks — 0x492 `3904` SKIP_EQ V9,04 + 0x494 `6007` LD V0,07 + the
  store 0x496 `A85E` + 0x498 `F055` — with green assertions pinning the observed
  V9/V0/mem[0x85E]; confirm or refute "wrap:OFF -> the wrap probe draw is fully
  off-screen -> V9=0 != 4 -> V0=7 (ERR2) with no 8xy-family bug" in one real run.
  Paste the verdict + the one edit site inside `step` (chip8-core/src/lib.rs) that i-2a
  must apply (or the refuted verdict) into NOTES.md. Verify: `cargo test -p chip8-core
  --test clip_probe_replay` exits 0; ./verify.sh -> OK. Zero src edits.
- [!] 2.12c-iii-d-5d-i-1b Resolve the stray-2px double-draw hypothesis {(55,17),(56,17)}
  (4th glyph = '2' XOR that run; handoff "not yet done": why v0 before CALL 29C matters).
  grep-only on /tmp/opencode/quirks.dis for drawText @0x29C / drawChar @0x302: confirm or
  refute that string[0] (loaded to VC @0x29C) is drawn twice via the CALL @0x29E, using
  the capped row-scoped dump pattern of /tmp/opencode/d5b-row3.py on the EXISTING body
  frame /tmp/opencode/d5b-body.ppm (no re-measurement, no re-fetch); paste the verdict +
  the confirmed one-edit site in `step` (chip8-core/src/lib.rs) into NOTES.md. Zero
  source edits; feeds i-2a.
- [!] 2.12c-iii-d-5d-i-2a Apply the row-4 fix i-1 identified (split from the too-large
  i-2 — fix vs golden re-record, one focused change each; i-2 absorbed the auto-queued
  regression line, deleted as a misattributed duplicate: its blamed commit 5e66a2b is
  docs-only (`git show --stat` verified: ACCEPTANCE/CHECKS/DIRECTION/PLAN only), so do
  NOT read it and do NOT revert the intentional d-2/d-3/d-5c flips — the [x] lead ruling
  in PLAN-archive.md records this). If i-1 found an emulator behaviour fix: ONE source
  edit in chip8-core + one red-first test (d-5c pattern, red->green same session). If
  i-1 found no fix (the ref row unreachable), record that verdict in NOTES.md and
  re-scope — never re-record early; i-2b is then unreachable.
- [!] 2.12c-iii-d-5d-i-2b Close the golden-quirks-result regression — re-record
  `roms/ref/5-quirks-result.ppm` ONLY at 0 sampled-px diff vs quirks.png (only after
  i-2a landed a fix): `target/debug/chip8-cli --frames 5000 --screenshot
  roms/ref/5-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8`,
  then `python3 /tmp/opencode/quirksdiff.py roms/ref/5-quirks-result.ppm` must print 0.
  One golden file; paste both real outputs into NOTES.md. (verify:
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-quirks-result.ppm
  --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 && cmp -s roms/ref/5-quirks-result.ppm
  /tmp/golden-quirks-result.ppm` exits 0 AND `python3 /tmp/opencode/quirksdiff.py
  /tmp/golden-quirks-result.ppm` prints 0)
- [ ] re-verify: 2.12a-2 act on 2.12a-0's measured reference diff — the 4-flags golden
  decision. (3a) 0 diff -> re-record `roms/ref/4-flags.ppm` from the 2.12a-0 run (one
  golden file) and lower flags-ratchet.min to 0; (3b) nonzero diff -> record the
  differing rows/cols + root-cause hypothesis in NOTES.md and file the fix increment —
  never re-record. Verify: after 2.12a-0, `bash scripts/check-milestones.sh` prints the
  4-flags reference diff and the arm green at the ratchet; after a 3a re-record,
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/golden-flags.ppm roms/4-flags.ch8
  && cmp -s roms/ref/4-flags.ppm /tmp/golden-flags.ppm` exits 0.
- [!] 2.12c-iii-d-5d-ii Close-out, step ii of 2: reclaim M4 quirks in ACCEPTANCE.md —
  NOT on "no M4 FAIL" alone: since 2.12c-iii-d-5e the quirks-result arm is a reference
  ratchet that passes at any diff <= quirks-ratchet.min, so require the measured reference
  diff == 0 (`python3 /tmp/opencode/quirksdiff.py /tmp/golden-quirks-result.ppm` prints 0
  after i-2b re-recorded at diff 0) AND the 4-flags arm green (2.12a-0 ratchet at 0 diff,
  i.e. 2.12a-2 3a re-recorded, or its filed fix landed); by then M7x2/M8 should be green
  (Phase 4/5 landed) so "all PASS" is reachable. One checker run + one doc edit; paste
  the real output into NOTES.md.
- [ ] ref-persist-1 Strengthen the self-recorded goldens with upstream reference compares
  (M2/M3/M4-corax/M5 pass only on cmp-against-our-own-recording = self-consistency;
  CHECKS.md notes the weak spots) — test 1 of 4, 1-chip8-logo (split from ref-persist;
  its "split one test per session if too big" note is now applied — one test per
  increment). Fetch the suite's documented pass screen ONCE from
  https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/
  (quirks.png, flags.png, quirks-platform.png are verified HTTP 200; verify the filename
  exists before persisting — list the repo's pictures directory if a name is unknown),
  persist the verified one into roms/ref/1-chip8-logo-ref.png (quirks-ref.png pattern;
  never commit), and wire its reference-diff ratchet into scripts/check-milestones.sh
  (5e-ii pattern; tracked ratchet value, never raised). Verify: `bash
  scripts/check-milestones.sh` prints the 1-chip8-logo reference diff; paste into
  NOTES.md.
- [ ] ref-persist-2 Same steps as ref-persist-1, test 2 of 4: 2-ibm-logo — fetch its
  documented pass screen ONCE from the same pictures/ URL (verify the filename exists
  first), persist into roms/ref/2-ibm-logo-ref.png (never commit), wire its
  reference-diff ratchet into scripts/check-milestones.sh (5e-ii pattern; never raised).
  Verify: `bash scripts/check-milestones.sh` prints the 2-ibm-logo reference diff; paste
  into NOTES.md.
- [ ] ref-persist-3 Same steps as ref-persist-1, test 3 of 4: 3-corax+ — fetch its
  documented pass screen ONCE from the same pictures/ URL (verify the exact filename
  exists first — list the repo's pictures directory if unknown), persist into
  roms/ref/3-corax-ref.png (never commit), wire its reference-diff ratchet into
  scripts/check-milestones.sh (5e-ii pattern; never raised). Verify: `bash
  scripts/check-milestones.sh` prints the 3-corax reference diff; paste into NOTES.md.
- [ ] ref-persist-4 Same steps as ref-persist-1, test 4 of 4: 6-keypad — fetch its
  documented pass screen ONCE from the same pictures/ URL (verify the filename exists
  first), persist into roms/ref/6-keypad-ref.png (never commit), wire its
  reference-diff ratchet into scripts/check-milestones.sh (5e-ii pattern; never raised).
  Verify: `bash scripts/check-milestones.sh` prints the 6-keypad reference diff; paste
  into NOTES.md.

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
