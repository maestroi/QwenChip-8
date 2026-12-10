# Notes (older entries: NOTES-archive.md)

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

## 2.12c-iii-d-5b — Fix the disp timing model (v-blank throttle in run_frame)
- Model (1) from d-5a-i-2 landed: run_frame peeks the opcode at pc, steps, and breaks
  the loop when op>>12 == 0xD — a draw ends the frame; dt/st still tick once per frame.
  TDD: chip8-core/tests/draw_throttle.rs first "FAILED. 2 passed; 2 failed" (v0=3/6 vs
  expected 1/2; dt/st + no-draw pins passed), after the run_frame edit "ok. 4 passed";
  cargo test --workspace all ok. Note: my first non_draw pin wrongly expected v0=10 —
  a 2-instruction loop gives 5 increments in a 10-instruction frame; fixed to 5.
- Ground truth (d-5a-i-2's requirement, v2==6 / mark ON): body run rc=0 —
  `target/debug/chip8-cli --frames 5000 --screenshot /tmp/opencode/d5b-body.ppm --input
  roms/inputs/quirks-body.txt roms/5-quirks.ch8` then `python3 /tmp/opencode/d5b-row3.py`
  -> "row3 (y11-14) sampled-px diff: 0", ours mark extent x (42,61) == ref (42,61),
  narrow ON glyph (was diff 14, wide OFF). Can-fail proof: same grep on the pre-fix frame
  /tmp/opencode/d5a-iii.ppm -> "row3 (y11-14) sampled-px diff: 14", rc=1.
- Collateral check: all six other goldens byte-identical (1-chip8-logo, 2-ibm-logo,
  3-corax+, 4-flags, 5-quirks menu, 6-keypad — cmp SAME x6 at their CHECKS.md frame
  counts); the timing shift only moved the 5-quirks result screen (row 3), so the
  result golden stays stale-by-design for d-5d-i. check-milestones: "4 milestone(s) FAIL"
  unchanged parked baseline (M4 result 97% < 100, M7x2, M8). ./verify.sh -> "verify: OK"
  (evidence OK 1560). CHECKS.md += draw-throttle-8xyD + quirks-row3-disp-ref.
- Next: d-5c flips logical_vf_reset + shift_vy_into_vx -> true (+ 5 test files per the
  d-5a-ii list), then d-5d-i re-records roms/ref/5-quirks-result.ppm at 0 total diff.
- [qa] QA-PASS 2.12c-iii-d-5b (disp timing model in run_frame): all claims true against real output. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test -p chip8-core --test draw_throttle -> "ok. 4 passed". | Body run rc=0, frame byte-identical to author's d5b-body.ppm; d5b-row3.py -> "row3 (y11-14) sampled-px diff: 0", mark extent (42,61)==ref; pre-fix d5a-iii.ppm via d5a2-row3.py -> diff 14 (fix changed observed behaviour; frames differ at byte 2270). | Collateral: 1-chip8-logo/2-ibm-logo/3-corax+/4-flags/5-quirks/6-keypad all cmp SAME vs roms/ref; check-milestones -> "4 milestone(s) FAIL" (M4 result 97% stale-by-design, M7x2, M8) = claimed parked baseline. | Frame viewed (/tmp/qa-frame.png): 5-quirks result screen, 6 check rows with ON states incl. narrow DISP.WAIT ON, WRAPPING OFF — matches ref.

## 2.12c-iii-d-5c — Flip the remaining quirk defaults (ONE edit site)
- `impl Default for Quirks` (chip8-core/src/lib.rs): logical_vf_reset false->true,
  shift_vy_into_vx false->true (exactly the d-5a-ii list; wrap/shift_vf_reset/
  load_store_inc_i/jump_offset untouched). TDD: new chip8-core/tests/quirks_defaults_d5c.rs
  red first "FAILED. 0 passed; 2 failed" on the pre-flip defaults, then "ok. 2 passed".
  Re-pinned old-default pins per the d-5a-ii 5-file list: initial_state.rs (+2 asserts),
  quirks_shift_vy_field.rs (defaults_off -> defaults_on), logical_vf_reset.rs run() sets
  logical_vf_reset=false explicitly, shift_shl.rs/shift_shr.rs got a vf_quirks(bool) helper
  pinning shift_vy_into_vx=false (ALL their tests broke, not just the VF ones — the
  shift_vf_reset:true literals used ..default() too), plus quirks_config.rs
  shift_quirk_flip_changes_flags_screen (both runs now pin shift_vy_into_vx=false so the
  comparison stays on the VF dimension). cargo test --workspace: 44 suites ok, 0 FAILED.
- Collateral measured (real runs): goldens 1-chip8-logo/2-ibm-logo/3-corax+/6-keypad and
  the 5-quirks MENU (no --input) all cmp SAME; ONLY 4-flags changed (16 px, rows y12-13/
  y23-24, cols 9-15/53-59) — probe in /tmp/opencode/d5c-probe: both-off(old defaults)
  4-flags SAME (probe valid), logical-off-still-DIFFERS => shift_vy_into_vx is the cause.
  The 4-flags golden was recorded under the OLD config, so it is now STALE (checker:
  "FAIL M4 4-flags golden FAIL (match 99%)") — NOT re-recorded: it is unproven against
  the suite's documented flags screen (DIRECTION watch), left for the lead/d-5d chain.
  Dead end avoided: my first menu cmp used --input quirks.txt (the 312-px menu-EXIT
  screen) and read DIFFERS — the menu golden is the untouched 316-px menu; without
  --input it is SAME.
- Ground truth direction: body run rc=0 (1524 non-black B = 508 lit px), sampled-px diff
  vs /tmp/opencode/quirks.png (2.12a method) 66 -> 24, remaining diffs ONLY y16-19
  (row 4 = the recorded d-3 extra content x50-57); rows 1/2/3/5/6 now equal the ref
  exactly. check-milestones: "5 milestone(s) FAIL" = new baseline (M4 4-flags 99% stale,
  M4 result 96% stale-by-design, M7x2, M8). ./verify.sh -> "verify: OK" (evidence OK
  1560). CHECKS.md += quirks-defaults-d5c (seen red pre-flip) + field bullet re-pinned.
- Next: d-5d-i must resolve the row-4 extra content (x50-57) to reach 0 diff before
  re-recording roms/ref/5-quirks-result.ppm; the 4-flags golden needs the same treatment.
- [qa] ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace -> 44 suites all "ok", 0 failed (incl. quirks_defaults_d5c 2 passed). | bash scripts/check-milestones.sh -> "5 milestone(s) FAIL": M4 4-flags golden 99% (stale), M4 5-quirks-result 96% (stale-by-design), M7x2, M8; M1/M2/M3/M4-corax/M5/M6/M9 PASS — exactly the claimed new baseline. | Fresh goldens (5000 frames, keypad --input roms/inputs/keypad.txt): 1-chip8-logo/2-ibm-logo/3-corax+/6-keypad/5-quirks-menu all cmp SAME; 4-flags cmp DIFFERS; independent pixel diff vs golden = 16 px, rows [12,13,23,24], cols [9,11,13,15,53,55,57,59] — matches claim exactly. | Body run (5-quirks --input quirks-body.txt) rc=0; independent sampled diff vs /tmp/opencode/quirks.png = 24 px on rows [16,17,18,19] only (row 4 extra content x50-57), rows 1/2/3/5/6 equal ref — matches claimed 66->24. | Frame viewed (/tmp/qa-frame.png): 5-quirks result screen, 6 white text rows on black, VF RESET/MEMORY/DISP WAIT ON marks, row-4 extra glyphs, bottom rows OFF — consistent; pixel diff is the authoritative evidence. | Edit site confirmed in git show HEAD: only chip8-core/src/lib.rs impl Default for Quirks changed (logical_vf_reset/shift_vy_into_vx false->true); goal met, behaviour demonstrably changed.
