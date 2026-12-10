# Notes (older entries: NOTES-archive.md)

## 2.12c-iii-d-4a — shift Vy-into-Vx behaviour test + d-4b arm wiring (merged, per HINTS.md)
- TDD red first on old src: `cargo test -p chip8-core --test shift_vy_into_vx` ->
  "test result: FAILED. 1 passed; 3 failed" — the 3 quirk-ON tests fail for the INTENDED reason
  (arms ignored the flag: shr ON gave left (2, 138, 1) = old Vx>>1+LSB-in-VF, right (69, 138, 119));
  the quirk-OFF pin passed. NOT E0609 (field landed in d-4pre-1; PLAN d-4a's E0609 expectation stale).
- Then lib.rs 0x8 arms 6=>/0xE=> wired (`if self.quirks.shift_vy_into_vx { v[x] = v[y] >>/<< 1 }`,
  VF untouched; else-branch shift_vf_reset untouched) -> same command "test result: ok. 4 passed;
  0 failed"; `cargo test --workspace` -> 42 "test result: ok", 0 FAILED; ./verify.sh ->
  "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo fmt --all clean.
- Golden impact none (default stays false, d-5 flips): `bash scripts/check-milestones.sh` ->
  "4 milestone(s) FAIL" (M7x2+M8 parked + M4 stale result golden — unchanged baseline);
  4-flags 5000-frame run `cmp -s roms/ref/4-flags.ppm` -> SAME.
- Lesson: a red-only increment cannot pass the harness gate (attempt 2 died ending red); d-4a's
  test + d-4b's wiring must land together red->green in one session. d-4b left unticked for the
  lead; CHECKS.md bullet deferred to d-4c as planned. M4 quirks NOT re-claimed (row 5 needs d-5).
- [qa] ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace -> 42 "test result: ok", 0 FAILED; cargo fmt --all --check rc=0. | cargo test -p chip8-core --test shift_vy_into_vx -> "ok. 4 passed; 0 failed" (file is new; wiring at lib.rs 0x8 arms 6/E: quirk ON -> v[x]=v[y]>>/<<1, VF untouched, default false). | Red-first reproduced in /tmp copy with wiring disabled -> "FAILED. 1 passed; 3 failed" exactly as claimed. | 4-flags 5000-frame run rc=0 -> cmp -s roms/ref/4-flags.ppm SAME; scripts/check-milestones.sh -> "4 milestone(s) FAIL" (M7x2+M8 parked + M4 stale golden), matching claimed baseline; git status clean at f7d5b0b.

## 2.12c-iii-d-4c — CHECKS.md shift-vy-into-vx bullet
- Added the sibling bullet after shift-vy-into-vx-field: `cargo test -p chip8-core --test shift_vy_into_vx`
  exits 0 -> "test result: ok. 4 passed; 0 failed" (real run today); ./verify.sh -> "verify: OK".
- Can-fail proof (never broke the real tree): /tmp/opencode/d4c-qa copy with both 0x8 arms' quirk branch
  disabled (`if false && self.quirks.shift_vy_into_vx`) -> "test result: FAILED. 1 passed; 3 failed",
  the same red signature as NOTES d-4a; PLAN's error[E0609] expectation recorded stale (field landed
  in d-4pre-1). CHECKS.md + PLAN.md only; next is the regression/d-5 row (d-5 flips defaults + re-record).
- [qa] QA-PASS 2.12c-iii-d-4c: doc-record increment claims all re-verified independently. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test -p chip8-core --test shift_vy_into_vx -> "test result: ok. 4 passed; 0 failed" as claimed. | CHECKS.md line 43 has the new sibling shift-vy-into-vx bullet (after shift-vy-into-vx-field, near the load-store-default d-2 bullet); PLAN d-4c ticked [x]; commit 4726688 diff = CHECKS.md + PLAN.md + NOTES.md only, no source. | Can-fail reproduced: /tmp/opencode/qa-d4c copy with both 0x8 quirk branches disabled (2 sites patched) -> "FAILED. 1 passed; 3 failed", matching the claimed red signature; real tree stays green. | Goal met: the record bullet exists with the real pass/fail signatures; no behaviour change claimed or expected at d-4c (d-5 flips defaults). scripts/check-milestones.sh -> "4 milestone(s) FAIL" = documented parked baseline (M7x2 + M8 + M4 5-quirks-result stale by design), matching prior QA baseline; M5/M6/M9 PASS.
## regression [golden-quirks-result] — lead ruling confirmed, no action possible until d-5
- Ruling claims re-measured today, all CONFIRM: (a) `git show --stat 5e66a2b` -> 4 files
  ACCEPTANCE/CHECKS/DIRECTION/PLAN only, zero source — cannot alter emulator output;
  (b) verify command `target/debug/chip8-cli --frames 5000 --screenshot
  /tmp/golden-quirks-result.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 &&
  cmp -s roms/ref/5-quirks-result.ppm /tmp/golden-quirks-result.ppm` -> rc=1,
  `cmp ... differ: byte 1310, line 4` (same signature HINTS d-4a recorded);
  (c) pixel match measured 2016/2048 = 98.4% (< goldens.min=100), lit px golden 510 vs
  run 514 — matches the ruling's "98% of 2048 px" and LESSONS's 514-vs-510; CHECKS.md's
  "504 lit px / 99%" number is stale (trust this fresh measurement; d-5 re-records anyway).
- No source edit, no revert of the d-2/d-3 flips, no early golden re-record (ruling forbids
  all three); CHECKS.md golden-quirks-result bullet already says "STALE BY DESIGN ...
  expected to FAIL until then". Line left UNCHECKED in PLAN.md: ruling says "Discharged by
  d-5" and DIRECTION.md defines discharge = verify cmd exits 0 + checker M4 PASS, so it
  cannot be ticked before d-5 lands. ./verify.sh -> "evidence: OK nonblank=1560 >=
  evidence.min=1560 / verify: OK". Next in focus chain: 2.12c-iii-d-5.
- [qa] QA-PASS regression [golden-quirks-result] — all claims re-verified independently. | git show --stat 5e66a2b -> 4 files ACCEPTANCE/CHECKS/DIRECTION/PLAN only, zero source; HEAD d1f2604 = NOTES.md only; git status clean — docs-only as claimed. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" rc=0. | chip8-cli --frames 5000 --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 + cmp -> "differ: byte 1310, line 4" exactly as claimed; python px compare -> match 2016 of 2048 = 98.4%, lit golden 510 vs run 514 — matches ruling (98.4%, byte 1310, 514-vs-510); CHECKS.md's stale "504 lit px / 99%" confirmed stale. | Flips intact (lib.rs: wrap:false, load_store_inc_i:true — d-2/d-3 not reverted); PLAN ruling says "Discharged by d-5", d-5 line "- [ ]" unchecked as claimed. scripts/check-milestones.sh -> "4 milestone(s) FAIL" (M7x2+M8 parked + M4 stale-by-design golden), M5/M6/M9 PASS — documented baseline. Goal met: measurement-only confirmation increment, ruling re-derived from real output, no forbidden action taken.
- [openloop] attempt 1 on "2.12c-iii-d-5 Rows 3 + close-out: the disp row is a timing/v-blank model question with no" failed: session failed or timed out (increment likely too big): aborted after the context passed 103.0k (cap 100.0k): the increment is too big for one session
- [openloop] attempt 1 on "2.12c-iii-d-5a Investigate (NOTES.md only, zero source edits): run the body ROM" failed: session failed or timed out (increment likely too big): aborted after the context passed 102.4k (cap 100.0k): the increment is too big for one session

## 2.12c-iii-d-5a-i-1 — Capture body-run screenshot (NOTES.md only, no source edits)
- Ran `target/debug/chip8-cli --frames 5000 --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 --screenshot /tmp/opencode/d5a-iii.ppm`
  -> `rc=0`; `ls -l` -> `-rw-r--r-- 1 openloop openloop 6157 Dec 10 07:42 /tmp/opencode/d5a-iii.ppm`
  (= 13-byte header + 6144 px); lit px = `tail -c +14 ... | LC_ALL=C tr -d '\0' | wc -c` -> `1542`
  = 514 lit px — non-blank, consistent with LESSONS's recorded 514 body-run count.
- No comparison, no model claim (d-5a-i-2's job: row-scoped compare vs roms/ref/quirks.png for the
  row-3 disp dt/frames model). ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK".
- [qa] QA-PASS 2.12c-iii-d-5a-i-1: capture claims all re-verified; goal (rc=0, non-blank PPM, outputs recorded, zero source edits, no comparison/model claim) met. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" as claimed. | chip8-cli --frames 5000 --input roms/inputs/quirks-body.txt roms/5-quirks.ch8 --screenshot -> rc=0, 6157-byte PPM, 1542 non-black bytes = 514 lit px; cmp -s vs author's /tmp/opencode/d5a-iii.ppm -> identical. | git show --stat e2e0008 -> NOTES.md + PLAN.md only, zero source (commit msg says "NOTES.md only" but the PLAN tick is a doc line, goal "zero source edits" holds). | Frame viewed (openloop png -> /tmp/qa-frame.png): white text on black, non-blank; check-milestones -> "4 milestone(s) FAIL" = documented parked baseline (M7x2+M8+M4 stale), unchanged by this increment.

## 2.12c-iii-d-5a-i-2 — Investigate row-3 ("disp") dt/frames model (NOTES.md only, zero source edits)
- Row-scoped compare (/tmp/opencode/d5a2-row3.py: d5a-iii.ppm vs /tmp/opencode/quirks.png, 12x block-centre,
  row y11-14 only): `row3 (y11-14) sampled-px diff: 14`; ours mark = 3 glyph blocks x42-44/46-48/50-52
  ("OFF", 3 chars), ref = 2 blocks x42-44/46-47 ("ON", narrow) + flag x59-61 both. Matches the archive's
  14 px/row record. Archive line 771 (grep-only, not re-derived): row 3 is NOT a Quirks knob, it depends
  on our dt/frames-per-second model.
- ROM logic (/tmp/opencode/quirks-prog.txt:244-256, :710-741): dt := 180; outer loop while delay != 0:
  inner 30 `sprite v0 v1 1` draws; v2 += 1; v3 += vF; ON iff v3 == 0 AND v2 == 6, OFF iff v3 != 0 OR
  v2 > 6, ERR1 iff v2 < 6. Expected per the ROM comment: 6 iterations in 180 interrupts.
- Measured our actual behaviour (scratch copy /tmp/opencode/d5a2-scratch, instrumented eprintln per frame;
  real tree untouched, git status clean): loop starts f4024 (dt=180); outer iterations complete every
  25-26 frames (f4049/4075/4101/4127/4152/4178/4204) -> `f4204 v2=7 v3=0 dt=0` -> v2=7 > 6 -> OFF.
  v3 stays 0 throughout (no collision defect); the ONLY mismatch is v2=7 vs 6 (~257 instrs/iteration
  at OPS_PER_FRAME=10 -> 25-26 ticks/iteration).
- Model d-5b must implement: dt ticks exactly once per display frame (already true) AND each outer
  iteration (30 draws) must consume F ticks with 30 <= F < 36 (ceil(180/F) == 6; F=25-26 today gives 7).
  Candidate models: (1) v-blank throttle — a DxyN draw forces the frame boundary (F = 30 + overhead
  frames, need overhead < 6); (2) per-draw tick — dt decrements once per draw (F = 30 exactly, robust
  to instruction count, but changes timer semantics globally: timer_tick/beep tests pin 1-tick-per-frame).
  d-5b must re-run the body script and verify v2 == 6 (mark ON) before re-recording the golden.
- ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" (unchanged baseline).
- [qa] QA-PASS 2.12c-iii-d-5a-i-2: git show --stat 1359a47 -> NOTES.md+PLAN.md only, zero source, git status clean; ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK". | Fresh chip8-cli --frames 5000 (roms/inputs/quirks-body.txt) rc=0 byte-identical to author's /tmp/opencode/d5a-iii.ppm; python3 /tmp/opencode/d5a2-row3.py -> "row3 (y11-14) sampled-px diff: 14", ours wide 3-block mark vs ref narrow 2-block+flag (extents x42-61 both) = claim reproduced. | Frame viewed (openloop png -> /tmp/qa-frame.png): white-on-black, row 3 "DISP.WAIT" + wide OFF mark; ref quirks.png yellow-on-olive, row 3 narrow ON mark — matches. quirks-prog.txt:244-256/710-741 confirm dt=180, "six times in 180 interrupts", ON iff v3==0 && v2==6; NOTES-archive.md:724/771 confirm 14 px/row + "row 3 NOT a Quirks knob, dt/frames model". | scripts/check-milestones.sh -> "4 milestone(s) FAIL" = documented parked baseline (M7x2+M8+M4 stale), unchanged by this docs-only increment; lib.rs:358 comment "one dt/st tick per [frame]" confirms the model's "already true" premise; ceil(180/F)==6 for 30<=F<36 arithmetic checks out. | Caveat (non-fatal): /tmp/opencode/d5a2-scratch src now identical to real tree (no eprintln left), so frame numbers f4049..f4204/v2=7 are not re-derivable from artifacts; corroborated by the OFF frame + ROM logic + 257 instrs/iter at OPS_PER_FRAME=10 = 25.7 frames -> 7 iters; notes defer v2==6 verification to d-5b.

## 2.12c-iii-d-5a-ii — Investigate the remaining-flip list (NOTES.md only, zero source edits)
- Current defaults (grep `impl Default for Quirks` lib.rs:30-41, only site read):
  `wrap: false, shift_vf_reset: false, load_store_inc_i: true, jump_offset: false,
  logical_vf_reset: false, shift_vy_into_vx: false`.
- Remaining flips the result screen still needs (d-5c's input), row by row per the
  authoritative NOTES records (s2b/iii-c/d-1/d-2/d-3/d-5a-i-2, none re-derived):
  * `logical_vf_reset` false -> **TRUE** (row 1 "vf"): d-1's experiment measured the flip
    makes row 1 y1-4 exactly the ref's narrow ON and drops the sampled diff 70 -> 56;
    default stays OFF today only because PLAN forbade early re-record.
  * `shift_vy_into_vx` false -> **TRUE** (row 5 "shift"): NOTES iii-c — our shift_vf_reset
    is the wrong dimension; the ROM tests Vy-into-Vx. Wiring already proven (d-4a's 4
    tests, quirk-ON arms pass); d-4a's tests all set the flag explicitly, so the flip
    breaks nothing there. LESSONS: "remaining default flips land together in d-5".
  * `jump_offset`: **stays false** — row 6 "jump" already matches the ref (s2b record:
    "row 6 identical", ref jump state OFF = ours OFF); bnnn.rs pins VIP behavior with
    Quirks::default() and would break if flipped without cause.
  * `shift_vf_reset`: **stays false** — pinned OFF by the 4-flags golden (NOTES 2.12b)
    and the wrong dimension for the ROM's shift row (NOTES iii-c).
  * `wrap` (OFF) and `load_store_inc_i` (ON) stay as d-2/d-3 left them (PLAN 5c).
  * Row 3 "disp" is NOT a flip (archive/NOTES d-5a-i-2: dt/frames model = d-5b's job).
  Net: exactly TWO flips for d-5c — logical_vf_reset and shift_vy_into_vx to true.
- d-5c test-update list (PLAN 5c names only initial_state.rs + quirks_shift_vy_field.rs;
  grep shows two more files pin the old defaults and must be updated too):
  * chip8-core/tests/initial_state.rs:26-34 — `quirks_defaults_are_original_vip_behaviour`
    (assert_eq!(q, Quirks::default()) + !shift_vf_reset pin; the new fields need asserts).
  * chip8-core/tests/quirks_shift_vy_field.rs:12 — asserts "shift_vy_into_vx must default
    to false" -> must be re-pinned to true.
  * chip8-core/tests/logical_vf_reset.rs:9-18 — the `run()` helper uses Emulator::new()
    (defaults), so the 3 "quirk off" tests (or/and/xor leaves VF alone) break when
    logical_vf_reset flips; they need an explicit `emu.quirks.logical_vf_reset = false`.
  * chip8-core/tests/shift_shl.rs:18-21 + shift_shr.rs:18-21 — the VF-preserved tests use
    Quirks::default() and assert VF = old MSB/LSB; with shift_vy_into_vx ON, VF is
    untouched but Vx = Vy<<1 / Vy>>1, so v[0] changes — these need explicit quirk-off
    literals (`Quirks { shift_vy_into_vx: false, ..Quirks::default() }`).
  * quirks_config.rs (quirks_of struct literal) and bnnn.rs are unaffected (jump_offset
    stays false; quirks_of builds full literals).
- No ROM runs, no source edits (git status clean before NOTES/PLAN append); ./verify.sh
  was green at entry ("verify: OK", evidence OK 1560). This is d-5c's complete input.
- [qa] QA-PASS 2.12c-iii-d-5a-ii (investigate, docs-only): all claims verified against real output. | git show --stat 090bd90 -> NOTES.md +39 / PLAN.md +8-1 only, zero source edits, git status clean (minor: PLAN.md also touched, not just NOTES.md; not source). | sed lib.rs:30-41 -> defaults exactly as claimed (wrap F, shift_vf_reset F, load_store_inc_i T, jump_offset F, logical_vf_reset F, shift_vy_into_vx F); test-file claims confirmed line-by-line (initial_state.rs:26-34, quirks_shift_vy_field.rs:12, logical_vf_reset.rs run()=defaults, shift_shl/shr.rs Quirks::default() VF tests, quirks_config.rs full literal, bnnn.rs explicit jump_offset). | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; scripts/check-milestones.sh -> "4 milestone(s) FAIL" = documented parked baseline (M4 5-quirks-result golden 98% = the very gap this list targets, M7x2, M8); M1/M2/M3/M4/M5/M6/M9 PASS. | Cited records exist: NOTES-archive.md:724/725 (row 6 identical, 14 px/row, quirk-behaviour root cause) and d-3 header "diff 56->66" corroborates d-1's 70->56. No on-screen claims in this increment, so no frame viewing required. Goal met: d-5c input complete — two flips (logical_vf_reset, shift_vy_into_vx -> true) with reasons, jump_offset/shift_vf_reset stay false, row 3 deferred to d-5b, plus two extra test files beyond PLAN's list.
