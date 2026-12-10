# Notes (older entries: NOTES-archive.md)

## 2.12c-iii-c re-verify: identify the mark flip on the 5-quirks result screen (diagnosis; NOTES.md + /tmp only, no source edit)
- Probe (a) frame-budget/animation — REFUTED. Real runs (body script roms/inputs/quirks-body.txt, key 1 held 100..4000):
```
run 1000  rc=0 lit=948B(316px)  cmp vs 5-quirks.ppm menu golden: IDENTICAL   (key still held -> menu)
run 5000  rc=0 lit=1530B(510px) cmp vs 5-quirks-result.ppm: IDENTICAL
run 20000 rc=0 lit=1530B(510px) cmp vs 5-quirks-result.ppm: IDENTICAL; f5000 == f20000 byte-identical
```
  The result screen does NOT animate between 5000 and 20000 frames, so "the upstream capture is a
  different moment" cannot explain a systematic per-row swap. Capped mark-column dump (x40-63,
  12x block-centre sampling, R>200; /tmp/opencode/iii-c-markcols.py) — ours f5000 (f20000 identical) vs quirks.png:
```
ours y1  ..###.###.###...........      ref  y1  ..###.##................
ours y2  ..#.#.#...#........#.#..      ref  y2  ..#.#.#.#..........#.#..
ours y3  ..#.#.##..##........#...      ref  y3  ..#.#.#.#..........##...
ours y4  ..###.#...#........#.#..      ref  y4  ..###.#.#..........#....
ours y6/y11/y16 (rows 2-4): identical pattern to y1; ref rows 2-4 identical to ref y1
ours y21 ..###.##................      ref  y21 ..###.###.###...........   (row 5: ours narrow, ref wide)
ours y26 (row 6): ..###.###.###...    ref  y26: ..###.###.###...          (row 6 identical in both)
per-row equality: ref==f5000 FALSE for y1-24 (rows 1-5), TRUE for y26-29 (row 6); f5000==f20000 TRUE everywhere
```
- Mark decode (evidence, not guess): the end-of-row glyph at x42 is the ROM's state TEXT drawn by
  drawText at vD:=42 — quirks-on = str "ON" (2 chars), quirks-off = str "OFF" (3 chars); the imO/imF
  character sprites are 3px wide + 1px gap, so ON spans x42-48 (narrow) and OFF x42-52 (wide) — matches
  the dump extents exactly. The 2px tail at x59-61 is the flag sprite (flag-ok 0xA0,0xC0 / flag-err
  0xA0,0x40,0xA0) drawn at x:=59 (ROM source in /tmp/opencode/quirks-prog.txt, extracted from the
  suite's 5-quirks.html player data — no fetch). Decoded state vectors (rows = ROM "Present results" order):
```
row  test(ROM label)          quirks.png   ours(defaults)
1 y1-4   vfQuirk  (8xy1/2/3 VF reset)      ON          OFF
2 y6-9   memQuirk (FX55/65 I increment)    ON          OFF
3 y11-14 dispQuirk (v-blank/FPS timing)    ON          OFF
4 y16-19 clipQuirk (clip vs wrap)          ON          OFF
5 y21-24 shiftQuirk (shift X into X)       OFF         ON
6 y26-29 jumpQuirk (Bnnn NNN+Vx)           OFF         OFF  (matches)
```
- Probe (b) quirk-config — SUPPORTED (the hypothesis the data supports): every differing mark is the
  ROM's per-test quirk-state text, chosen from OBSERVED behaviour, and the diff vector is a consistent
  5-of-6 state mismatch, not a transient. Row-by-row mapping to our code (for iii-d):
  (1) vf: our 8xy1/2/3 (lib.rs:162-164) never touch VF -> ROM sees "no reset" -> OFF; ref ON means the
  documented CHIP-8 screen expects VF reset on logical ops — NO flag for this exists in Quirks today.
  (2) mem: our load_store_inc_i defaults off -> OFF; ref ON = I increments (flip the existing flag).
  (3) disp: timing/v-blank measurement — NOT a Quirks knob at all; depends on our dt/frames-per-second
  model (dt decrements once per 10-instruction frame), needs its own diagnosis in iii-d.
  (4) clip: our wrap=on renders OFF; ref ON — try wrap=off (or re-derive the ROM's clip detection enum).
  (5) shift: our 8xy6/8xyE ALWAYS shift Vx into Vx (VF = old Vx LSB, lib.rs:189-198) -> ROM sees
  "X into X" -> ON; ref OFF expects the other dimension. NOTE: our shift_vf_reset flag (VF=0 vs LSB)
  is the WRONG dimension for this test — iii-d needs the real shift quirk (shift Vy into Vx vs Vx into Vx),
  not VF clearing. (6) jump: matches (jump_offset off = OFF in both).
- Minimal knob recorded for iii-d (grep-confirmed: chip8-cli exposes no runtime quirk knob; defaults
  hardcoded in chip8-core): add `--quirks <mask>` to chip8-cli parsing a hex bitfield into the pub
  Quirks fields (wrap, shift_vf_reset, jump_offset, load_store_inc_i) via a from_mask constructor or
  direct field assignment after Emulator::new(); iii-d additionally needs NEW flags/behaviour the mask
  cannot express today: logical-VF-reset (row 1), shift source-register semantics (row 5), and the
  disp-timing model (row 3, no knob). 2.12b's "defaults stand" is dead: the documented CHIP-8 result
  screen demands at least mem-inc ON, wrap flip, shift-quirk flip, and logical-VF-reset ON.
- M4 quirks NOT re-claimed; the command that must pass before iii-d closes it stays: result-screen run
  vs quirks.png at 0 sampled-px diff (2.12a method). Dead ends avoided: no re-diff of 70/656, no re-fetch
  (quirks.png reused), no ROM probes beyond the three capped runs; f1000 recorded as menu (key held),
  not a failed run.
- [qa] QA-PASS 2.12c-iii-c (diagnostic increment; claims re-verified independently) | ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; git show --stat HEAD = NOTES.md+PLAN.md only, git status clean (no source edit, as claimed). | chip8-cli runs with roms/inputs/quirks-body.txt: f1000 cmp roms/ref/5-quirks.ppm IDENTICAL; f5000 and f20000 cmp roms/ref/5-quirks-result.ppm IDENTICAL; f5000==f20000 byte-identical -> animation-refutation claim real. | python3 /tmp/opencode/iii-c-markcols.py -> dumps byte-match NOTES (ours rows 1-4 wide / row 5 narrow; ref rows 1-4 narrow "..###.##" / row 5 wide; row 6 identical); per-row ref==f5000 FALSE y1-24, TRUE y26-29. | ROM-source decode corroborated (/tmp/opencode/quirks-prog.txt: ON/OFF state logic, x:=59 flag draws at lines 489/549/577); code refs real (lib.rs 8xy1/2/3 never touch VF; defaults wrap:true, load_store_inc_i:false; no quirk knob in chip8-cli). | Goal met honestly: mark identified (per-test quirk-state text ON/OFF, 5-of-6 mismatch vector, not a render/animation defect), M4 not re-claimed, iii-d queued with recorded knobs.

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
