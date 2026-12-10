# Notes (older entries: NOTES-archive.md)

## 2.12c-iii-d-3 — wrap default flipped to OFF (row 4 "clip"); result diff 56->66 (row 4 worse)
- TDD: chip8-core/tests/draw_clip_default.rs first RED on old src — "test result: FAILED. 0 passed;
  2 failed" (wrap:true drew wrapped pixels at cols 0,1 / row 0); after `wrap: false` in
  Quirks::default -> "test result: ok. 2 passed; 0 failed". initial_state.rs pin `assert!(q.wrap)`
  -> `assert!(!q.wrap)`; full `cargo test --workspace` 40 suites ok 0 failed; ./verify.sh -> "verify: OK".
  (First red run had a bad assert of mine — row 31 is 0x10 = col 8 not 7 — fixed before counting
  the red; the counted red failed on the clip asserts.)
- Goldens re-checked per PLAN (flip touches 0xD only): 1-chip8-logo/2-ibm-logo (60f) and
  3-corax+/4-flags (5000f) all `cmp -s roms/ref/*.ppm` -> SAME x4 — no re-scope needed.
- Row-4 result run (d3-diff.py = d2-diff.py pattern): body run rc=0, 1542 non-blank bytes = 514 lit
  px (golden 510 -> result golden now 98%, checker "4 milestone(s) FAIL" unchanged: M7x2+M8+M4 stale).
  FINDING (one d2-vs-d3 dump): the flip changes ONLY y16-19 — the row-4 mark becomes ref's narrow
  ON (x42-47 `###.##`, matching ref) but gains extra content x50-57 (`..##..###` y16 etc.) that ref
  lacks; per-row sampled diff row4 14->24, total 56->66. So wrap-OFF moves the mark the right way
  but the ROM leaves/prints extra content on row 4 that d-5 must explain before re-recording
  (candidate: the clip test's own sprite/cleanup differs when pixels clip vs wrap).
- [qa] QA-PASS 2.12c-iii-d-3 (wrap default OFF, row 4 clip): all claims re-verified independently. | ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace -> 40 suites ok, 0 FAILED; --test draw_clip_default -> "2 passed; 0 failed"; lib.rs Quirks::default wrap: false; initial_state.rs assert!(!q.wrap). Red-first real: copy with wrap:true -> "FAILED. 0 passed; 2 failed" on both clip tests. | Goldens: cmp 1-chip8-logo/2-ibm-logo (60f) and 3-corax+/4-flags (5000f) vs roms/ref -> SAME x4; 5-quirks body run rc=0, 514 lit px; scripts/check-milestones.sh -> M1/M2/M3/M4(quirks screens)/M5/M6/M9 PASS, "4 milestone(s) FAIL" (M7x2+M8 parked + M4 result golden 98% stale-by-design) matching NOTES/ACCEPTANCE. | Diff re-derived: python3 d3-method vs roms/ref/quirks.png -> total 66, row-4 block y16-19 = 24 (was 14); wrap-ON vs wrap-OFF body runs differ ONLY on rows 16-19 — flip changes observed behaviour as claimed, extra row-4 content honestly logged as d-5 work, re-recording parked per PLAN. git status clean at 843065e.
- [openloop] attempt 1 on "2.12c-iii-d-4 Row 5 (shift): the real shift quirk — `8xy6`/`8xyE` shifting Vy into Vx" failed: session failed or timed out (increment likely too big): aborted after the context passed 101.1k (cap 100.0k): the increment is too big for one session
- [openloop] attempt 1 on "2.12c-iii-d-4a Row 5 (shift) red-first test: NEW file chip8-core/tests/shift_vy_into_vx.rs" failed: For more information about this error, try `rustc --explain E0609`. | error: could not compile `chip8-core` (test "shift_vy_into_vx") due to 3 previous errors | warning: build failed, waiting for other jobs to finish...

## 2.12c-iii-d-4pre-1 — `shift_vy_into_vx` field added (default false), 0x8 arms untouched
- TDD: new chip8-core/tests/quirks_shift_vy_field.rs (field exists + defaults false + settable)
  FIRST red on old src — compile error "error[E0609]: no field `shift_vy_into_vx`" (3 errors,
  the same class that killed d-4a attempt 1) — then lib.rs edit (`pub shift_vy_into_vx: bool`
  in Quirks + `shift_vy_into_vx: false` in default) -> `cargo test -p chip8-core --test
  quirks_shift_vy_field` -> "test result: ok. 2 passed; 0 failed". No 0x8 arm touched (d-4b).
- Side fix: quirks_config.rs quirks_of() builds Quirks by literal -> E0063 missing field;
  added `shift_vy_into_vx: mask & 0x20 != 0` (menu screen is quirk-independent, test still
  valid). `cargo test --workspace` -> 41 "test result: ok", 0 FAILED; ./verify.sh ->
  "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK".
- CHECKS.md += shift-vy-into-vx-field (weak scope: pins the field only; the behaviour
  red-first test is d-4a's shift_vy_into_vx.rs, whose E0609 now becomes a runtime red).
- [qa] QA-PASS 2.12c-iii-d-4pre-1: all claims re-verified independently. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace -> 41 "test result: ok", 0 FAILED; --test quirks_shift_vy_field -> "2 passed; 0 failed" as claimed. | git show HEAD: diff touches only lib.rs Quirks struct+Default (+pub shift_vy_into_vx: bool, default false), tests/quirks_config.rs (+shift_vy_into_vx: mask & 0x20 != 0, consistent 4/8/0x10/0x20 pattern), new test file, docs — 0x8 arms untouched as claimed; CHECKS.md bullet present. | Red-first reproduced in /tmp/opencode/qa-core (field+default removed): "error[E0609]: no field `shift_vy_into_vx`" x3, "could not compile ... due to 3 previous errors" — matches the 3-error E0609 claim. | bash scripts/check-milestones.sh -> "4 milestone(s) FAIL" (M7x2 + M8 + M4 stale result golden = documented parked baseline; M5/M6/M9 PASS by real output); git status clean at 91396b2. | Goal met: prereq only — field pins existence/default, behaviour wiring correctly deferred to d-4b; no behaviour change expected or claimed at this step.
- [openloop] attempt 2 on "2.12c-iii-d-4a Row 5 (shift) red-first test: NEW file chip8-core/tests/shift_vy_into_vx.rs" failed: test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s |  | error: test failed, to rerun pass `-p chip8-core --test shift_vy_into_vx`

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
