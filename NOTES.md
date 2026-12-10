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
