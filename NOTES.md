# Notes (older entries: NOTES-archive.md)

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
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1 Diagnose the row-4 extra content (x50-57) — the ONLY remaining" failed: session failed or timed out (increment likely too big): aborted after the context passed 104.9k (cap 100.0k): the increment is too big for one session
- [handoff] what attempt 1 found before it was stopped: **Established (real outputs seen):** - `./verify.sh` → "verify: OK". Scratch files all present (/tmp/opencode: quirks.png, quirksdiff.py, d5b-body.ppm, quirks-prog.txt, quirks.dis; ROM roms/5-quirks.ch8 readable). - Current body run = /tmp/opencode/d5b-body.ppm (mtime 08:50, post-d-5c): `python3 quirksdiff.py d5b-body.ppm` → 24, rows y16-19 only (row attribution script confirmed). d5c-5-quirks.ppm is STALE (658). New dump script written: /tmp/opencode/d5di-row4.py. - Row-4 decoded exactly from ROM bytes (strings at 0x9A5+; char sprites at 0x871+off; disasm: clip row 0674-06CE, drawText=CALL 29C @0x29C, drawChar @0x302 draws sprite at 0x871+v0, 4 rows, x+=4): OURS row 4 = "ERR"+4th glyph+flag-err(A0/40/A0 @0x872); REF = "ON"(imO@0x871+0x64, imN@+0x60)+flag-ok(A0/C0/80 @0x86F). So our clip test result v2=ERR1(0x9C5) or ERR2(0x9CA): E=E0C080E0, R=C0A0C0A0 matched ours exactly. - 4th glyph = rows 1110/0100/1100/1110 at x54-57: NOT clean '1'(C04040E0→diff {(56,16),(54,18)}) nor '2'(E020C0E0→diff {(55,17),(56,17)}); = '2' XOR a 2-px run {(55,17),(56,17)} (guess: double-draw/XOR artifact, unexplained). - Ruled out: leftover test sprites (result screen starts with CLS @0x556); flag sprite (exact flag-err at 59,17); d5c-5-quirks.ppm as current frame. - Not yet done: why v0 before CALL 29C matters (drawText's first CALL @0x29E draws v0, string[0] loaded to VC @0x29C — suspect for the stray-px double draw); which clip-test VF comparison yields ERR1/ERR2 (test code ~0x400s, sou
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a Identify the failing clip-test comparison behind the row-4" failed: session failed or timed out (increment likely too big): aborted after the context passed 107.0k (cap 100.0k): the increment is too big for one session
- [handoff] what attempt 1 found before it was stopped: --- HANDOFF (increment 2.12c-iii-d-5d-i-1a) --- ESTABLISHED: verify.sh OK; scratch files all present; ROM loads at 0x200 (file off = addr-0x200). Clip test decodes at 0x42E–0x498 (lores): draws + 4 comparisons → V0=1/6/7/8, stored at 0x85E (0x496 `a85ef055`). Results section 0x556–0x6CE renders row 4 at y=16 (CALL 29C @0x6CE, V13=0x2A,V14=0x10). String table decoded: 0x9A5="ON",0x9A8="OFF",0x9B1="LRES",0x9B6="HRES",0x9BB="BOTH",0x9C0="NONE",0x9C5="ERR1",0x9CA="ERR2",0x9CF="ERR3"; 0x981="DISP.WAIT",0x98B="CLIPPING",0x971="VF RESET",0x97A="MEMORY". Char table base 0x871 (code 0x01 @0x872=a040a0e0 = flag-err; flag-ok @0x86F). Raw bytes verified: 0x380=`a85c6001`, 0x3C2/0x428=`a85df055`, 0x400=`a85df065`, 0x496/0x550=`a85ef055`, 0x50C=`a85ef065`, 0x628=`a85cf165`, 0x67C=`a85cf265`. OPEN ANOMALY: results section loads V1 (0x62A) and V2 (0x67E) from I=0x85C, but clip result is stored at 0x85E — unexplained; possibly block-load offsets (F165 loads V1..V6 from 0x85C..0x861, so V2 could be 0x85D=disp result and the 0x67C LD I,85C re-anchor is the clip path — NOT yet confirmed) or a misread scratchpad label. RULED OUT: do NOT redo row-4 pixel decode, 24-px body-run measurement, or recorded probes (LESSONS). d-5b throttle, d-2/d-3 flips are landed — do not revert. NEXT STEP: resolve the 0x85C-vs-0x85E load (inspect 0x556–0x6CE fully + pseudo-source result-rendering lines ~591-625); then determine which of the four clip comparisons diverges (leading guess: `SKIP_EQ V9,4 / L
