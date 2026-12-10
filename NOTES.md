# Notes (older entries: NOTES-archive.md)

## 2.12c-ii-c-s2a Band 1 diagnosis (ASCII dump only; no source edit, no re-diff)
- Reused /tmp/opencode/quirks.png (NO fetch) + roms/ref/5-quirks-result.ppm; new capped script /tmp/opencode/s2a-band1.py (in /tmp, not committed) prints band 1 per PLAN (ref y1-4 vs ours y21-24, left text cols x1-31). `$ python3 /tmp/opencode/s2a-band1.py` -> all 4 rows differ, 10/12/12/11 = 45 px scattered x1-x31 (+ s1a's glyph-window (y3,x59),(y4,x61) = the recorded 47):
```
ref  y1  #.#.###.....##..###..##.###.###
ours y21 .##.#.#.###.###.###.###.##...##
diff      XX...X..XXX...X.....X.....X.X..  (10, cols x1-x29)
ref  y2  #.#.#.......#.#.##..##..##...#.   ours y22 ##..###..#..#....#...#..#.#.#..
diff      .XX..XX..X....X.X...X....XX.XX.  (12, cols x2-x30)
ref  y3  #.#.##......##..#.....#.#....#.   ours y23 ..#.#.#..#..##...#...#..#.#.#.#
diff      X....XX..X......XX...XX...X.XXX  (12, cols x1-x31)
ref  y4  .#..#.......#.#.###.##..###..#.
ours y24 ##..#.#.###.#....#..###.#.#..##
diff      X.....X.XXX...X.X.X...X..X....X  (11, cols x1-x31)
```
  (dump above is cols x1-31 of each row; full 64-col rows in the script output.)
- Finding (NOT a root-cause claim — that is s2b): the two "swapped" bands are DIFFERENT text rows — ref y1-4 is the FIRST quirk-check row, ours y21-24 is the LAST (6th) row — so band 1's 45 px are two different strings, not one character drawn wrongly. A capped full-screen dump + aligned per-column check shows the real diff: ref y1-4 vs ours y1-4 are IDENTICAL across x1-41 (`x1-41 identical y1-4: True`); aligned diffs are only the right-hand mark glyph — y1 ours-only x48,50,51,52 / y2 ref-only x48, ours-only x50 / y3 ref-only x48,59, ours-only x47,50,51 / y4 ref-only x48, ours-only x50,61. The full dump shows the mark-glyph pattern is SWAPPED between row groups: ref rows y1-19 carry one mark (with the 2-px tail at x59/x61 on y3/y4) and rows y21-29 another (`###.###.###`), ours is the reverse for rows y1-19 vs y21-24 (rows y26-29 identical in both).
- Dead end: hand-decoding the bands as fontset characters failed — the text rows are 4 sampled px tall (not 5-row 4x5 font glyphs) and a decode script crashed (IndexError on a malformed font table); the rows are not readable ASCII at 12x block-centre sampling, so "which characters differ" can only be answered at mark-glyph/row level, not per letter.
- [qa] ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK". | git show --stat 1ae8458 -> NOTES.md + PLAN.md only (no source edit, as claimed); git status/diff clean. | python3 /tmp/opencode/s2a-band1.py -> byte-identical dump to NOTES: band-1 diffs 10/12/12/11 = 45 px, cols x1-x29/x2-x30/x1-x31/x1-x31; independent measure: total diff 70 px, aligned ref/ours y1-4 identical x1-41, aligned diffs exactly the claimed mark-glyph pixels (y1 ours-only 48,50,51,52; y2 48r/50o; y3 48r,59r/47o,50o,51o; y4 48r/50o,61o), swap pattern holds (ref y1,y2 marks == ours y21,y22; rows y26-29 identical). | bash scripts/check-milestones.sh -> unchanged baseline: exactly 3 parked FAILs (M7 br8kout, M7 danm8ku, M8 tui); M4 5-quirks goldens, M5, M6, M9 PASS. | Goal met: band-1 ASCII diagnosis is real, reproducible, honest (no root-cause claim; decode dead end admitted; s2b deferred); PLAN 2.12c-ii-c-s2a [x] with Done note.

## 2.12c-ii-c-s2b Band 2 diagnosis + root cause of the 70-px diff (ASCII dump; no source edit, no re-diff)
- Reused /tmp/opencode/quirks.png + roms/ref/5-quirks-result.ppm (NO fetch); new capped scripts /tmp/opencode/s2b-band2.py and /tmp/opencode/s2b-locate.py (in /tmp, not committed). Band 2 (ref y21-24 vs ours y1-4), text cols x1-31: 10/12/12/11 = 45 px — the exact mirror of band 1: two DIFFERENT strings (ref's LAST check row vs ours' FIRST), not a character error; glyph window x40-63:
```
ref  y21 ..###.###.###...........   ours y1  ..###.###.###...........   (identical)
ref  y22 ..#.#.#...#........#.#..   ours y2  ..#.#.#...#........#.#..   (identical)
ref  y23 ..#.#.##..##.......##...   ours y3  ..#.#.##..##........#...   (tail x59/x60 vs x60)
ref  y24 ..###.#...#........#....   ours y4  ..###.#...#........#.#..   (tail x59 vs x59,x61)
window px: ref(y23,x59)=True ours-aligned(y23,x59)=False ours-band2partner(y3,x59)=False
           ref(y24,x61)=False ours-aligned(y24,x61)=True  ours-band2partner(y4,x61)=True
```
- Localization of the RECORDED 70 px (per-row aligned diff counts from s2b-locate.py — bins of the established record, not a re-evidence of it): all 70 px sit in the end-of-row mark glyphs (x42-62) of rows y1-4, y6-9, y11-14, y16-19, y21-24 — exactly 14 px per row (4/2/5/3), row 6 y26-29 = 0, sum = 70 matches the record; text cols x1-41 have ZERO aligned diff on every row. The per-row mark dump repeats identically within each screen (ref y1/y6/y11/y16 = narrow mark `..###.##..`, ours y1/y6/y11/y16 = wide mark `..###.###.###..`, ref y21-24 = wide, ours y21-24 = narrow, y26-29 identical in both): the two mark sprites are SWAPPED between the first four rows and the fifth row; each mark appears identically in both screens (match at x42-52, differing only at the 2-px tail = the band window px above).
- ROOT CAUSE (one sentence): the differing characters are the end-of-row mark glyphs of check rows 1-5 (y1-4/y6-9/y11-14/y16-19/y21-24, 14 px each at x42-62; text cols x1-41 identical everywhere), and the cause is neither our font glyph bytes (both mark shapes occur identically in BOTH screens — ref narrow-rows-1-4 + wide-row-5 vs ours wide-rows-1-4 + narrow-row-5, row 6 identical — so no glyph is drawn wrong, only assigned to different rows), nor a draw offset (every row aligns, zero text diff at the same y), nor a sampling artifact (the same 4/2/5/3-px glyph diff repeats row by row and both mark shapes are present in both screens) — the same ROM drew different marks on the same rows, i.e. a quirk-behaviour difference in our emulator (the mark the ROM picks per row depends on how the quirk tests behaved), not a pixel-level defect of our renderer; the fix increment (next session) must identify WHICH quirk behaviour flips the mark assignment, ahead of 4.x/5.x.
- M4 quirks stays un-reclaimed: roms/ref/5-quirks-result.ppm is confirmed NOT the suite's documented screen (70 px, now fully localized); the `- [!] 2.12c-ii-c` blocked entry stands. Dead end avoided: no re-diff count, no re-fetch, no full-screen probe — two capped scripts only.
- [qa] QA PASS 2.12c-ii-c-s2b (diagnostic increment; no behavior change expected). | ./verify.sh -> rc=0, "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; git show --stat HEAD = NOTES.md + PLAN.md only, git status clean (no source edit, as claimed). | python3 /tmp/opencode/s2b-band2.py -> band-2 text diffs 10/12/12/11 = 45 px at the claimed cols; glyph-window dump + window-px lines byte-identical to NOTES. | python3 /tmp/opencode/s2b-locate.py (rc=0) -> per-row aligned diffs 4/2/5/3 = 14 px in rows y1-4/y6-9/y11-14/y16-19/y21-24, y26-29 = 0, sum = 70 matches record; text cols x1-41 section prints nothing = zero diff everywhere; swap pattern (ref narrow rows 1-4 + wide row 5, ours reversed, row 6 identical) confirmed in dumps. | Goal met honestly: band-2 dump + one-sentence root cause delivered, 70 px fully localized, root cause stated as quirk-behaviour-level with fix (which behaviour) explicitly deferred, M4 left un-reclaimed; PLAN 2.12c-ii-c-s2b [x] with Done note.
- [openloop] attempt 1 on "3.4-ii [ux] Tester: confirm the 4x4 grid advances per key press — make ONE tiny" failed: y[2,30], lit 137(grid)/328(wait), 2 colours; lit series 83/201/328/120/137; wrong-key run byte-identical to no-input; settled screen cmp==roms/ref/6-keypad.ppm golden; commit NOTES.md+PLAN.md only. | Goal (grid advances per key press) IS met; fix the two overstated NOTES sentences (stability range 150..5000, and "15 of 16 isolated flashes, first press is the transition") — no source defect found.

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
