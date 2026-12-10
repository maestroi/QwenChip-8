# Notes (older entries: NOTES-archive.md)

## 2.12c-iii-d (split, ran as iii-d-1 = row 1 only) — logical-VF-reset quirk; M4 quirks NOT re-claimed
- TDD: chip8-core/tests/logical_vf_reset.rs first RED on old src ("error[E0609]: no field
  `logical_vf_reset` on type `Quirks`"), then after adding the flag + `logic_op()` arms in
  lib.rs: `cargo test -p chip8-core --test logical_vf_reset` -> "test result: ok. 5 passed; 0 failed".
  The check can fail: with the Quirks default flipped to `true` -> "FAILED. 2 passed; 3 failed"
  (the three quirk-off tests); default flipped back to false -> 5 passed, `./verify.sh` -> "verify: OK".
- Experiment (why the default stays OFF here): with default ON, `3-corax+` and `4-flags` 5000-frame
  goldens stayed byte-identical (cmp SAME) and /tmp/opencode/d1-diff.py (2.12a 12x block-centre
  sampling vs /tmp/opencode/quirks.png) reported: quirks-f5000.ppm diff: 70 -> d1-quirks-body.ppm
  diff: 56, i.e. row 1 (y1-4) now dumps exactly the ref's narrow "..###.##" ON mark. Rows 2/3/4/5
  still differ (ours wide OFF, ref narrow ON on 2/3/4; row 5 reversed), so the result golden was NOT
  re-recorded (PLAN: only after diff 0) and the tree is unchanged on screen: fresh body run
  `cmp -s roms/ref/5-quirks-result.ppm /tmp/opencode/d1-off.ppm` -> SAME, check-milestones still
  "3 milestone(s) FAIL" (M7x2 + M8 parked). Remaining splits iii-d-2..5 queued in PLAN.md.
- [qa] QA-PASS 2.12c-iii-d-1: all claims re-verified independently. | ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test -p chip8-core --test logical_vf_reset -> "5 passed; 0 failed" as claimed. | cmp -s roms/ref/5-quirks-result.ppm /tmp/opencode/d1-off.ppm -> SAME; cmp roms/ref/3-corax+.ppm /tmp/opencode/d1-3-corax+.ppm and 4-flags -> SAME (goldens byte-identical, on-screen unchanged as claimed). | python3 /tmp/opencode/d1-diff.py -> "quirks-f5000.ppm diff: 70" / "d1-quirks-body.ppm diff: 56" (row-1 fix changes observed behaviour when quirk on; exact numbers claimed). | bash scripts/check-milestones.sh -> "3 milestone(s) FAIL" (M7x2 + M8 parked), M4 goldens 100% — matches claim; git status clean, commit touches only lib.rs/tests/docs. | Goal met honestly: fix applied+tested, M4-vs-quirks.png 0-diff NOT re-claimed, remaining rows queued in PLAN.md.

## 2.12c-iii-d-2 — load_store_inc_i default flipped to ON (row 2 "mem"); M4 result golden stale by design
- TDD: chip8-core/tests/load_store_default.rs first RED on old src — "test result: FAILED. 0 passed;
  2 failed" (`left: 768, right: 770`: FX55 left I at 0x300, default quirk did not advance it); after
  `load_store_inc_i: true` in Quirks::default -> "test result: ok. 2 passed; 0 failed". The two
  mem_fx55_fx65.rs quirk-OFF tests and initial_state.rs now pin the flag explicitly (default changed
  under them); full `cargo test --workspace` all green, `./verify.sh` -> "verify: OK".
- Row-2 verification (d1-diff.py pattern, /tmp/opencode/d2-diff.py): body run
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/opencode/d2-quirks-body.ppm --input
  roms/inputs/quirks-body.txt roms/5-quirks.ch8` rc=0; ours y6-9 mark is now exactly the ref's narrow
  ON (`..###.##` / `..#.#.#.#` + tail), byte-for-byte the ref rows; sampled diff still 56 because row 1
  is back to OFF (logical_vf_reset default stays OFF per d-1 — different row fixed, same count).
- Goldens: corax+ and 4-flags 5000-frame runs cmp SAME vs roms/ref/ (flip does not touch them);
  5-quirks menu golden still PASS 100%. BUT the result golden is now stale: fresh body run is 504 lit
  px vs the golden's 510 (row-2 mark OFF->ON narrows the glyph),
  `cmp -s roms/ref/5-quirks-result.ppm /tmp/opencode/d2-quirks-body.ppm` -> DIFF, and
  `bash scripts/check-milestones.sh` -> "FAIL M4 5-quirks-result golden FAIL (match 99% <
  goldens.min=100)", total "4 milestone(s) FAIL" (M7x2 + M8 parked + this stale golden). PLAN forbids
  re-recording until the quirks.png diff is 0 (iii-d-5), so this 4th FAIL is the expected parked
  state; LESSONS baseline line updated accordingly. CHECKS.md: mem-fx55-fx65 bullet corrected,
  load-store-default bullet added (seen failing 2 failed pre-flip), golden-quirks-result bullet marked
  stale-by-design.
- [qa] QA-PASS 2.12c-iii-d-2 (load_store_inc_i default ON): all claims re-verified independently. | ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace all suites ok (0 failed), --test load_store_default -> "2 passed; 0 failed" (tests assert default config advances I, no quirk pinning — would fail at 768 vs 770 pre-flip as claimed). | Body run rc=0; cmp 3-corax+/4-flags 5000-frame -> SAME (goldens untouched, as claimed); cmp 5-quirks-result golden -> DIFF with 504 vs 510 lit px (stale-by-design, as claimed); scripts/check-milestones.sh -> "4 milestone(s) FAIL" (M7x2 + M8 parked + M4 stale golden) matching NOTES; python3 /tmp/opencode/d2-diff.py -> "diff: 56" as claimed and row-2 mark y6-9 = "..###.##" / "..#.#.#.#" narrow ON exactly as claimed; lib.rs Quirks::default load_store_inc_i: true; CHECKS.md bullets updated; git status clean. | Goal met for real: the flip changes observed behaviour (result screen narrows, row-2 matches ref glyph); M4 quirks 0-diff NOT re-claimed, re-recording parked at iii-d-5 per PLAN. ACCEPTANCE.md: M1/M2/M3/M5/M6/M9 PASS by real output; M4/M7/M8 remain parked exactly as documented.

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
