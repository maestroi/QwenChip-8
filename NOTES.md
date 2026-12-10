# Notes (older entries: NOTES-archive.md)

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
- [2.12c-iii-d-5d-i-1a-1] ANOMALY RESOLVED — verdict: the F265 block load at 0x67E fetches the clip result into V2; there is no 0x85C/0x85E mismatch. Bounded disassembly of file bytes 0x356–0x4CE (addr 0x556–0x6CE) via /tmp/opencode/d5di1a1-dis.py (full output /tmp/opencode/d5di1a1-range.txt, 188 instrs, no ?-garbage => alignment holds). Root of the confusion: the handoff's register-range labels were wrong — Cowgod Fx55/Fx65 move V0..Vx (x+1 regs) from/to mem[I..I+x], NOT V1..V6/V2..V7. So `F165`@0x62A = V0<-[0x85C],V1<-[0x85D]; `F265`@0x67E = V0<-[0x85C],V1<-[0x85D],**V2<-[0x85E]**. Clip store side: 0x496 `a85ef055` (LD I,85E; F055) writes mem[0x85E]=V0 only. Row-4 (CLIPPING y=16) string selection 0x6A8–0x6C8 is keyed ENTIRELY on V2: 1->ON(0x9a5), 4->LRES, 5->HRES, 2->BOTH, 3->NONE, 6->ERR1(0x9c5), 7->ERR2, 8->ERR3 — exactly the clip test's result domain {1,6,7,8} (handoff decode). Flag-ok pairing 0x682–0x6A0 also uses V2: (V0==1&V2==1),(V0==2&V2==2),(V0==4&V2==2),(V0==3&V2==3) else flag-err(I=0x872). The F165@0x62A belongs to the DISP.WAIT row (y=11; guards V13==42/V14==11 @0x66E/0x670) whose string chain 0x654–0x66C is keyed on V1. Row-4 result guard+CALL: 0x6CA skipNE V13,42 / 0x6CC skipNE V14,16 / 0x6CE call 29C (matches handoff). So REF "ON" => V2=1; OURS "ERR*" => V2 in {6,7,8}. Open for i-1a-2: mem[0x85C] writer is OUTSIDE the bounded range (before 0x556; row-4 flag also needs V0<-[0x85C] to pair-match V2) — inspect there if the flag dimension matters.
- Evidence (real runs): `xxd -s 0x296 -l 4 roms/5-quirks.ch8` -> `a85e f055`; `xxd -s 0x428 -l 4` -> `a85c f165`; `xxd -s 0x47c -l 4` -> `a85c f265`. Disasm excerpt: `67c: a85c LD I,85c / 67e: f265 load V0..V2 / 6aa: 4201 skipNE V2,1 / 6ac: a9a5 LD I,9a5 / 6be: 4206 skipNE V2,6 / 6c0: a9c5 LD I,9c5 / 6c6: 4208 skipNE V2,8 / 6c8: a9cf LD I,9cf`. ./verify.sh -> "verify: OK" (pre-check this session). No source edits, no traced run (per PLAN).
- [qa] ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK". | xxd -s 0x296/0x428/0x47c -l 4 roms/5-quirks.ch8 -> a85e f055 / a85c f165 / a85c f265: store at 0x85E, F165@0x62A, F265@0x67E all match claims. | xxd -s 0x4a8 -l 32 -> 4201 a9a5 / 4204 a9b1 / 4205 a9b6 / 4202 a9bb / 4203 a9c0 / 4206 a9c5 / 4207 a9ca / 4208: row-4 chain keyed entirely on V2, addresses match claimed string table. | chip8-core/src/lib.rs:334 Fx65 loads v[k]=memory[i+k] for k in 0..=x, so F265@I=0x85C puts mem[0x85E] into V2: anomaly resolution consistent; analysis-only increment, goal (resolve 0x85C-vs-0x85E) met by real byte evidence.
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a-2 Identify WHICH clip comparison diverges (handoff NEXT STEP," failed: session failed or timed out (increment likely too big): aborted after the context passed 108.7k (cap 100.0k): the increment is too big for one session
- [2.12c-iii-d-5e-i-1] Suite reference persisted: `cp /tmp/opencode/quirks.png roms/ref/quirks-ref.png` -> `cmp /tmp/opencode/quirks.png roms/ref/quirks-ref.png` rc=0 (byte-identical; 768x384 RGBA PNG, 11326 B — the exact file quirksdiff.py samples at 12x block centres, so 5e-ii's ratchet arm can use roms/ref/quirks-ref.png once /tmp is cleared). roms/ref/ is git-ignored so the copy is untracked like the other goldens; no source/checker edit — `./verify.sh` -> "verify: OK" (evidence 1560). No CHECKS.md bullet: a cmp against ephemeral /tmp/opencode/quirks.png would rot; 5e-ii's ratchet arm is the durable gate. Next: 5e-i-2 (quirks-ratchet.min = 24).
- [qa] QA PASS — 2.12c-iii-d-5e-i-1 (persist suite quirks reference) | - `cmp /tmp/opencode/quirks.png roms/ref/quirks-ref.png` → rc=0; both 11326 B; `file` → PNG 768x384 8-bit RGBA — byte-identical as claimed. | - `git check-ignore -v roms/ref/quirks-ref.png` → .gitignore:18 roms/ref/; `git status --porcelain` empty — untracked/ignored as claimed. | - `git show --stat HEAD` (2cc7ac3) → only NOTES.md + PLAN.md touched — no source/checker edit claim holds. | - `./verify.sh` → "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK". | - `grep quirks.png /tmp/opencode/quirksdiff.py` → line 7 opens /tmp/opencode/quirks.png — persisted copy is indeed the diff script's reference; goal (durable ref for 5e-ii ratchet) met.
- [2.12c-iii-d-5e-i-2] Ratchet floor persisted: created tracked `quirks-ratchet.min` containing
  exactly `24` + trailing newline (same format as evidence.min, verified with xxd: `3234 0a`) =
  today's measured 24/656 sampled-px diff of the fresh body run vs the suite's quirks.png.
  Real outputs: `cat quirks-ratchet.min` -> `24`; `./verify.sh` -> "evidence: OK nonblank=1560
  >= evidence.min=1560 / verify: OK" (unchanged — no code/checker edit, m4() untouched);
  `git check-ignore -v quirks-ratchet.min` rc=1 (tracked, unlike roms/ref/); `git status`
  showed only `?? quirks-ratchet.min` before commit. No CHECKS.md bullet: the file is a data
  pin, not a check; 5e-ii's ratchet arm is the gate that consumes it. Next: 5e-ii converts the
  m4 result arm to a diff-vs-quirks-ref.png ratchet (fails only above 24).
- [qa] QA PASS — 2.12c-iii-d-5e-i-2 (persist quirks ratchet floor) | - `xxd quirks-ratchet.min` -> `3234 0a`; `cat` -> `24` — exactly "24"+newline as claimed. | - `git check-ignore -v quirks-ratchet.min` rc=1; `git status --porcelain` empty; `git show --stat HEAD` (51efb29) -> only NOTES.md/PLAN.md/quirks-ratchet.min — tracked, no source/checker edit. | - `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" — unchanged, as claimed. | - Fresh body run `cargo run --bin chip8-cli -- --frames 5000 --screenshot /tmp/opencode/qa-body.ppm --input roms/inputs/quirks-body.txt roms/5-quirks.ch8` rc=0; `python3 /tmp/opencode/quirksdiff.py /tmp/opencode/qa-body.ppm` -> `24` — pinned floor is the real current diff, goal met.
- [2.12c-iii-d-5e-ii] m4() result arm = reference ratchet (scripts/check-milestones.sh ONLY):
  new quirks_ref_diff() (quirksdiff.py pattern in-script) computes the 2.12a sampled-px diff
  (12x block-centre, R>200) of the fresh body frame vs roms/ref/quirks-ref.png; FAIL only above
  quirks-ratchet.min=24, diff printed every run; SKIP-with-note if the ref is absent, ratchet
  0 if missing. Real outputs — pre-edit: `bash scripts/check-milestones.sh` -> "FAIL M4
  5-quirks-result golden FAIL (match 96% < goldens.min=100)" / "5 milestone(s) FAIL" rc=1;
  post-edit: "PASS M4 5-quirks result screen non-blank; reference diff 24 <=
  quirks-ratchet.min=24" / "4 milestone(s) FAIL" rc=1 (flags 99%, M7x2, M8 parked — stay).
  Can-fail proof (LESSONS /tmp-copy pattern): /tmp/opencode/qa5eii with the ref deliberately
  worsened to an all-white 768x384 PNG -> "FAIL M4 5-quirks-result reference diff 1540 >
  quirks-ratchet.min=24" rc=1 (1540 = 2048-508 lit px, matches the recorded body frame);
  CHECKS.md += quirks-result-reference-ratchet, command
  `bash scripts/check-milestones.sh 2>&1 | grep -q "^PASS M4 5-quirks result screen"` ->
  qa rc=1, real tree rc=0. ./verify.sh -> "verify: OK". Learning: the in-script PIL heredoc
  keeps the checker self-contained (no /tmp dependency); 4-flags cmp pin untouched per PLAN,
  golden re-record stays i-2b's job at diff 0; no test file — bash checker change, the
  pre-edit arm FAIL above is the observed red state (repo pattern: 2.12c-iii-b/3.2b-ii/3.3a-ii).
- [qa] QA PASS — 2.12c-iii-d-5e-ii (m4 result arm = reference ratchet). All claims true. | - ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK". | - bash scripts/check-milestones.sh -> "PASS M4 5-quirks result screen non-blank; reference diff 24 <= quirks-ratchet.min=24"; "4 milestone(s) FAIL" (4-flags 99%, M7x2, M8 parked); CHECKS.md command grep "^PASS M4 5-quirks result screen" -> rc=0 on real tree, rc=1 in worsened /tmp copy. | - Can-fail reproduced: /tmp/opencode/qa5eii with ref replaced by all-white 768x384 PNG -> "FAIL M4 5-quirks-result reference diff 1540 > quirks-ratchet.min=24" (exact claimed number); ref deleted -> "reference ratchet SKIP (roms/ref/quirks-ref.png absent)". | - git show HEAD: only CHECKS.md/NOTES.md/PLAN.md/scripts/check-milestones.sh; old cmp-vs-self golden call replaced by quirks_ref_diff() vs roms/ref/quirks-ref.png with `-gt` ratchet (fails only ABOVE 24) — goal (golden pin -> reference ratchet that gives partial fixes signal) met by real runs; diff is printed every run as claimed. Frame appearance not viewed: claims are pixel-diff counts, authoritatively reproduced by the runs above.
- [2.12c-iii-d-5d-i-1a-2a] Bounded disasm of the four clip comparisons (NOTES-only, zero source
  edits, zero ROM runs). Range: file bytes 0x22E-0x298 = addr 0x42E-0x498 (54 instrs). Method:
  quirks.dis lines 277-333 (grep-only) cross-checked against raw `xxd -s 0x22E -l 0x6C
  roms/5-quirks.ch8` (byte-identical words, alignment holds — no garbage) and a fresh bounded
  run /tmp/opencode/d5di1a2a-dis.py (d5di1a1-dis.py pattern, start/end 0x22E/0x29A; 54 lines).
  NOTE: the old dis.py mislabels 6xkk as skipNE and 8xy0/4 with y=F as "?8xyf" — quirks.dis
  decodes those correctly (LD Vn,kk; LD Vn,VF / ADD Vn,VF); quirks.dis is authoritative here.
  Probe context (what V5..V9 hold, from disasm + quirks-prog.txt source, cursor sprite I=0x9D4):
  vertical probe 0x430-0x444: draw (28,29,n=6) overflows the bottom edge, then draw (22,2,n=2)
  -> V5=VF, draw (34,2,n=2) -> V6=VF. Horizontal probe 0x448-0x45C: draw (61,5,n=6) overflows
  the right edge, then draw (3,4,n=2) -> V7=VF, draw (3,10,n=2) -> V8=VF. Wrap probe
  0x460-0x47E: draw (110,50,n=6) (wraps to 46,18 in wrap mode; fully off-screen in clip mode),
  then draws (40,17),(52,17),(52,23),(40,23) each n=2 -> V9 = VF1+VF2+VF3+VF4 (89F0 then three
  89F4 ADD V9,VF).
  The comparisons (all read VF-capture regs; V0 preset 0x480 `6000` LD V0,00 = OFF):
  1. 0x482 `4500` SKIP_NE V5,00 + 0x484 `6001` LD V0,01 — reads V5; if V5==0 (vertical overflow
     clipped, no collision at the straddling probes) V0:=1 (ON); else skip. Source: "if v5==0
     then v0:=ON".
  2. 0x486 `5560` SKIP_EQ V5,V6 + 0x488 `6006` LD V0,06 — reads V5,V6 (the two vertical probes);
     if V5!=V6 (inconsistent) V0:=6 (ERR1).
  3. 0x48A `5570` SKIP_EQ V5,V7 + 0x48C `6006` — reads V5,V7 (vertical vs first horizontal probe);
     if V5!=V7 V0:=6 (ERR1).
  4. 0x48E `5580` SKIP_EQ V5,V8 + 0x490 `6006` — reads V5,V8 (vertical vs second horizontal);
     if V5!=V8 V0:=6 (ERR1).
  5. (wrap check, not clip) 0x492 `3904` SKIP_EQ V9,04 + 0x494 `6007` LD V0,07 — reads V9; if
     V9!=4 V0:=7 (ERR2). Store: 0x496 `A85E` LD I,85E + 0x498 `F055` STORE V0 -> mem[0x85E]=V0.
  Later comparisons overwrite earlier ones (last match wins): a run with V5==0 AND V5!=V6 ends
  with V0=6, not 1. Domain stored by THIS lo-res range: {0,1,6,7} — the PLAN's "1/6/7/8" is the
  string-chain domain (i-1a-1); 8=ERR3 is NOT produced here (it comes from the hires re-compare
  path outside this range). Constants per quirks-prog.txt: OFF=0 ON=1 NONE=3 ERR1=6 ERR2=7 ERR3=8.
  String-selection branch (grep-only quirks.dis 0x6A8-0x6C8, keyed on V2 = mem[0x85E] via the
  i-1a-1-resolved F265@0x67E load from I=0x85C): default I=0x9A8; V2==1 -> I=0x9A5 (ON); V2==4
  -> 0x9B1; V2==5 -> 0x9B6; V2==2 -> 0x9BB; V2==3 -> 0x9C0; V2==6 -> 0x9C5 (ERR1); V2==7 ->
  0x9CA (ERR2); V2==8 -> 0x9CF (ERR3) — the PLAN's three anchor addresses confirmed.
  No divergence verdict (i-1a-2b's job). Next: i-1a-2b.
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a-2b Identify WHICH clip comparison diverges (split from the" failed: session failed or timed out (increment likely too big): aborted after no model output for 6m0s
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a-2b-alt Replace the blocked `- [!] ...2.12c-iii-d-5d-i-1a-2b`" failed: session failed or timed out (increment likely too big): aborted after the context passed 91.3k (cap 90.0k): the increment is too big for one session
- [openloop] 2.12c-iii-d-5d-i-1a-2b-a Bounded API recon for the clip-probe replay test (grep-only, zero source edits, zero ROM runs). Public surface for chip8-core/tests/clip_probe_replay.rs (2b-b), all in chip8-core/src/lib.rs:
  * `Emulator::new()` (lib.rs:90, pub); ALL state fields pub (lib.rs:44-56): `memory: [u8;4096]`, `display: [bool;64*32]`, `v: [u8;16]`, `i: u16`, `pc: u16`, `stack/sp`, `dt/st`, `keys`, `sound`, `quirks: Quirks`.
  * Entry point: `pub fn step(&mut self)` (lib.rs:118) — fetches big-endian op at pc (memory[pc], memory[(pc+1)&0xFFF]), pc += 2 &0xFFF, then decodes; unknown opcodes ignored, never panics.
  * Preset Vx: `emu.v[5] = ..; emu.v[6] = ..` (direct field writes; draw_clip_default.rs pattern).
  * Sprite bytes at I: `emu.memory[0x0300..0x0301].copy_from_slice(&[0xF0]); emu.i = 0x0300;` (draw_clip_default.rs:20-22 pattern); instruction bytes: `emu.load_rom(&0xD5A1u16.to_be_bytes())` puts the opcode at pc=0x200 (test pattern above).
  * Quirk fields (pub, lib.rs:12-28): `wrap: bool` (line 14), `logical_vf_reset: bool` (line 23); defaults `Quirks::default()` line 30. `quirks_of(mask)` full-literal pattern in tests/quirks_config.rs:22 (add every field or E0063).
  * d-5b throttle is NOT a config field — hardcoded in `pub fn run_frame` (lib.rs:364-377): ticks dt/st once, runs <= OPS_PER_FRAME=10 instructions, `break`s after ANY 0xD draw (the v-blank throttle). A replay test wanting the throttle must go through run_frame; direct step() ignores it.
  * 0xD arm (lib.rs:258-285): x=V[x], y=V[y], height=op&0xF, sprite byte memory[(i+row)&0xFFF], bit 0x80>>col; clip mode breaks rows py>=32 / cols px>=64, wrap mode wraps via %64/%32; `v[0xF] = collision` is written UNCONDITIONALLY (logical_vf_reset applies only to the 8xy1/2/3 arms, not to draws).
- [qa] QA PASS for 2.12c-iii-d-5d-i-1a-2b-a (grep-only API recon; no on-screen claims, so 4b N/A). | - `git show --stat b19ae25`: NOTES.md +8 / PLAN.md +7 only — matches "zero source edits, zero ROM runs". | - `./verify.sh`: "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; all suites pass incl. step_ignores_unknown_opcode_without_panic, draw_clips_without_wrap_quirk, run_frame_runs_ops_per_frame_instructions. | - Spot-checked every lib.rs claim with sed/grep: new@90, pub fields 44-56, step@118 (big-endian fetch, pc+2&0xFFF), Quirks wrap@14/logical_vf_reset@23, run_frame 364-377 with OPS_PER_FRAME=10 (line 4) and break-after-0xD, 0xD arm 258-285 (clip break rows>=32/cols>=64, wrap %64/%32, v[0xF] written unconditionally), logical_vf_reset only in logical arm (line 399); patterns exist in draw_clip_default.rs:20-26 and quirks_config.rs:22; clip_probe_replay.rs correctly absent (next increment 2b-b). | - ACCEPTANCE.md unchanged by this recon: M1/M2/M3/M4-corax/M4-quirks-menu/M5/M6/M9 pass per verify.sh; M4-quirks/flags stale and M7/M8 pending remain accurately recorded.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-b Created chip8-core/tests/clip_probe_replay.rs (ONE test, default config, no flips): replays the real vertical probe (ROM 0x430-0x444: cursor sprite fe fe fe fe 0a 1f @0x9D4, draw (28,29,n=6) clips rows 32-34, draw (22,2,n=2), 85F0 LD V5,VF) + comparison pair 0x480-0x484 (6000/4500/6001) via 11x step(). PINS observed values: VF=0 after both draws, V5=0, V0=1 (ON), pc=0x216 (no skip), 21 then 35 lit px. FINDING: comparison 1 is NOT the divergence point (V5=0 -> ON matches ref); divergence must be comparisons 2-4 or the wrap check (wrap:OFF -> wrap probe off-screen -> V9=0!=4 -> V0=7 ERR2 — analysis, unverified, 2b-c's job). No CHECKS.md bullet: unit pin test, not a ROM/reference compare.
  Evidence: `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 1 passed; 0 failed". Red proven twice: first run RED (0xFE = bits 7..1 -> cols 0-6 -> px 28-34, my initial px 29-35 assert failed); scratch copy with clip-break disabled (`if false && py >= 32`) -> "test result: FAILED. 0 passed; 1 failed". `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; `cargo test --workspace` -> 45x "test result: ok".
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-b — all claims true, goal met (pin only; divergence verdict deferred to 2b-c as stated). | - git show --stat HEAD: NOTES.md +2, PLAN.md +12, chip8-core/tests/clip_probe_replay.rs +87 (only ONE new file). | - cargo test -p chip8-core --test clip_probe_replay -> "test result: ok. 1 passed; 0 failed"; ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; cargo test --workspace -> 45x "test result: ok", 0 FAILED. | - Red proof reproduced: /tmp/opencode/qa-red copy with lib.rs:268 clip-break set to `if false && py >= 32` -> "test result: FAILED. 0 passed; 1 failed" (exact claimed result), so the pins genuinely depend on clip behaviour (not vacuous). | - ROM bytes verified with xxd: sprite fefe fefe fefe 0a1f @file 0x7D4 (=0x9D4) and opcodes a9d4 601c 611d d016 6016 6102 d012 85f0 @0x230 (=0x430) + 6000 4500 6001 @0x280 (=0x480) match the test's replayed program exactly; pins V5=0, V0=1, VF=0, pc=0x216, 21->35 lit px all pass on default config. | - ACCEPTANCE.md unchanged by commit; check-milestones.sh: PASS M1/M2/M3/M4-corax/M4-quirks-menu/M4-quirks-result(diff 24<=24)/M5/M6/M9, FAIL M4-4-flags 99% + M7x2 + M8 — matches ACCEPTANCE.md's recorded state; no on-screen claim in this increment so 4b N/A.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-1 Added ONE wrap:ON test to tests/clip_probe_replay.rs
  (emu.quirks.wrap=true, the only flip; no source edits). PINS observed: 35 lit after the
  wrap draw (rows 29-31 px 28-34 + wrapped rows 0-2 from sprite 0xFE/0x0A/0x1F), VF=0 on
  both draws (draw-2 row-2 px 22-28 vs wrapped px 31-35 do not overlap), 49 lit after draw 2,
  V5=0, V0=1 (ON), pc=0x216. VERDICT INPUT for c-4: wrap:ON leaves comparison 1 UNCHANGED
  (V5=0 -> ON, identical to clip/default) — wrap only relocates overflow pixels, VF
  unaffected; divergence must be comparisons 2-4 / the wrap check (V9) or another config.
  Evidence: `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 2 passed;
  0 failed". Red proven in /tmp/opencode/qa-red-2bc1 copy (lib.rs:268 clip forced
  `if py >= 32` regardless of quirks): "test result: FAILED. 1 passed; 1 failed" — the wrap
  test genuinely depends on wrap behaviour (clip-mode test still passes there). `cargo fmt
  --all` + `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK".
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-1 (wrap:ON pin; no on-screen claims, 4b N/A). | - `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 2 passed; 0 failed" (both pins incl. wrap:ON 35/49 lit, VF=0, V5=0, V0=1, pc=0x216 pass). | - `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" (clippy+fmt clean); `git show --stat HEAD`: NOTES/PLAN/test file only, +84/-1, no source edits. | - Red proof reproduced in /tmp/opencode/qa-red-2bc1 (lib.rs:268 clip forced `if py >= 32`): "test result: FAILED. 1 passed; 1 failed" — wrap test genuinely depends on wrap behaviour, not vacuous; verdict claim "wrap:ON leaves comparison 1 unchanged" is supported (V0=1 identical under both configs). | - `bash scripts/check-milestones.sh` -> PASS M1/M2/M3/M4-corax/M4-quirks/M4-quirks-result(diff 24<=24)/M5/M6/M9, FAIL M4-4-flags 99% + M7x2 + M8 — matches ACCEPTANCE.md's recorded state; this diagnostic increment changes no milestone.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-2 Added ONE logical_vf_reset:OFF test to tests/clip_probe_replay.rs (quirks.logical_vf_reset=false, the only flip; default is TRUE, lib.rs:37; no source edits). ALL pinned values are IDENTICAL to the default-config pins: 21 lit after the clip draw, 35 after the second, VF=0 both draws, V5=0, V0=1 (ON), pc=0x216. VERDICT INPUT for c-4: logical_vf_reset only arms the 8xy1/2/3 paths (lib.rs:399, x!=0xF) and the probe contains none (85F0 is 8xy0; draw VF is written unconditionally) — this dimension is RULED OUT for comparison 1, same shape as c-1's wrap ruling. Evidence: `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 3 passed; 0 failed"; non-vacuity: temp pin v[5]==1 -> "FAILED. 2 passed; 1 failed", reverted -> green. `cargo fmt --all` + `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK".
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-2 — all claims true, goal met (diagnostic pin only; no on-screen claims, 4b N/A). | - `git show --stat HEAD`: NOTES.md +1, PLAN.md 1-line checkbox, clip_probe_replay.rs +57 only — no source edits, as claimed. | - `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 3 passed; 0 failed"; new test flips ONLY quirks.logical_vf_reset=false (lib.rs default true confirmed) and pins 21/35 lit, VF=0, V5=0, V0=1, pc=0x216 — identical to default, matching the claimed ruling-out (probe has no 8xy1/2/3; lib.rs:399 arm gated by quirk && x!=0xF, verified by sed). | - Non-vacuity reproduced in /tmp/opencode/qa-2bc2 (temp pin v[5]==1): "test result: FAILED. 2 passed; 1 failed" — exactly as claimed, so the new test's asserts genuinely execute. | - `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" (clippy+fmt clean); `bash scripts/check-milestones.sh` -> "4 milestone(s) FAIL" (M4-flags 99% + M7x2 + M8) — matches ACCEPTANCE.md's recorded state; this increment changes no milestone, as stated.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-3 Added ONE throttle-timing test to
  tests/clip_probe_replay.rs (same program, driven via run_frame; dt/st preset 5, no
  quirk flips). PINS the frame split: f1 pc=0x208 (break at D016, 21 lit, VF=0), f2
  pc=0x20E (break at D012, 35 lit, VF=0), f3 V5=0 / V0=1 (ON) / pc=0x222 (4 real
  instrs + 6 zero no-op slots consume the budget), dt/st 5->4->3->2 (one tick/frame).
  VERDICT INPUT for c-4: the d-5b throttle changes WHEN instructions run, not values —
  comparison 1 is unchanged (V5=0 -> ON); wrap:ON (c-1), logical-off (c-2) and the
  throttle all pin V0=1, so comparison 1 is NOT the divergence under any tested config.
  Evidence: `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 4
  passed; 0 failed". Red proven in /tmp/opencode/qa-2bc3 with the run_frame 0xD break
  disabled: "test result: FAILED. 3 passed; 1 failed" (non-vacuous), copy deleted.
  `cargo test --workspace` -> 45x "test result: ok"; `./verify.sh` -> "evidence: OK
  nonblank=1560 >= evidence.min=1560 / verify: OK". Gotcha: the first pin attempt used
  pc=0x216 for f3 and FAILED (0x222 observed) — run_frame's leftover budget executes
  zero-padded no-ops (0x0000 hits `_ => {}`, no 0nnn SYS arm in lib.rs), each advancing
  pc by 2; the corrected pin is 0x222.
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-3 (throttle-timing pin; no on-screen claims, 4b N/A) | - `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 4 passed; 0 failed" (incl. new throttle test: f1 pc=0x208/21 lit, f2 pc=0x20E/35 lit, f3 V5=0/V0=1/pc=0x222, dt/st 5->4->3->2). | - `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; `cargo test --workspace` -> 45x "test result: ok" — both exactly as claimed. | - Red proof reproduced in /tmp/opencode/qa-2bc3 (run_frame 0xD break forced off, lib.rs:374): "test result: FAILED. 3 passed; 1 failed" — matches claim; test is non-vacuous and genuinely depends on the throttle; copy deleted after. | - `git show --stat HEAD`: NOTES/PLAN/test file only (+73 test lines), no source edits; `bash scripts/check-milestones.sh` -> PASS M1/M2/M3/M4-corax/M4-quirks/M4-quirks-result/M5/M6/M9, FAIL M4-4-flags 99% + M7x2 + M8 — matches ACCEPTANCE.md's recorded state; diagnostic increment changes no milestone, as stated.
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a-2b-c-4 Append the verdict to NOTES.md from c-1/c-2/c-3's pinned" failed: y` -> "4 passed" (all configs pin V5=0/V0=1, lines 85/147/204/270); `./verify.sh` -> "verify: OK"; `bash scripts/check-milestones.sh` -> M4-quirks-result PASS diff 24<=24 + "4 milestone(s) FAIL" as claimed; commit touches only NOTES.md/PLAN.md; wrap hypothesis explicitly UNVERIFIED. | Fix: correct the diffstat citation in NOTES.md (and note the PLAN.md Done annotation); no behavioural change needed.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-4a Verdict paragraph 1 from the c-1/c-2/c-3 pins
  (NOTES.md only, one append, no test/source edits; split from the failed c-4 attempt —
  its verdict entry never landed, see the failure note above and its fix directive).
  COMPARISON 1 (0x480-0x484) IS NOT THE DIVERGENCE POINT: it already yields the ref's
  V0=1 (ON) under EVERY pinned config in chip8-core/tests/clip_probe_replay.rs — default
  (2b-b), wrap:ON (c-1: V5=0 -> V0=1 identical to clip/default; wrap only relocates
  overflow px to rows 0-2, VF unaffected), logical_vf_reset:OFF (c-2: all pins identical
  to default; the quirk only arms the 8xy1/2/3 paths, lib.rs:399 x!=0xF, and the probe
  contains none — 85F0 is 8xy0, draw VF is written unconditionally), and the d-5b
  throttle via run_frame (c-3: the throttle changes WHEN instructions run, not values;
  f3 V5=0/V0=1/pc=0x222 = 4 real instrs + 6 zero no-op slots). All four configs pin
  V5=0, V0=1 (ON), VF=0 after both draws, pc=0x216 (throttle f3 0x222). Cited
  verdict-input lines (NOTES.md entries, not re-run): 2b-b "test result: ok. 1 passed;
  0 failed", c-1 "ok. 2 passed; 0 failed", c-2 "ok. 3 passed; 0 failed", c-3 "ok. 4
  passed; 0 failed". Divergence candidates (comparisons 2-4 at 0x486-0x490, wrap check
  V9!=4 -> V0=7 under wrap:OFF) are c-4b's paragraph 2 and stay explicitly UNVERIFIED.
  Evidence (run today): `cargo test -p chip8-core --test clip_probe_replay` -> "test
  result: ok. 4 passed; 0 failed"; `./verify.sh` -> "evidence: OK nonblank=1560 >=
  evidence.min=1560 / verify: OK". Diffstat of THIS commit, actual `git show --stat`: NOTES.md +22/-0 (`git show --stat HEAD`: 1 file changed, 22 insertions(+), 0 deletions(-)).
  The failed c-4 attempt's "NOTES.md +13" citation was wrong (QA-measured real: NOTES.md
  +17/-0, PLAN.md +5/-1) and is not reused; the PLAN.md tick + (Done:) annotation for
  this chain is c-4c's job, not this increment's.
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-4a (verdict paragraph 1 in NOTES.md; no on-screen claims, 4b N/A). | `git show --stat 62c771c` -> "NOTES.md | 22 ++++++, 1 file changed, 22 insertions(+)" — matches claimed +22/-0, NOTES-only, no test/source edits. | `cargo test -p chip8-core --test clip_probe_replay` -> "test result: ok. 4 passed; 0 failed"; grep confirms v[0]==1 asserts at lines 85/147/204/270 (default, wrap:ON, logical-off, throttle) — verdict "comparison 1 not the divergence" supported by real passing pins. | `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK"; `bash scripts/check-milestones.sh` -> PASS M1/M2/M3/M4-corax/M4-quirks/M4-quirks-result(24<=24)/M5/M6/M9, FAIL M4-4-flags 99% + M7x2 + M8 ("4 milestone(s) FAIL") — matches ACCEPTANCE.md's recorded state, unchanged by this increment. | Diffstat-correction claim verified against reflog: discarded failed-c-4 commit c009615 numstat = NOTES.md 17/0 + PLAN.md 5/1, exactly as claimed (prior QA's `git diff --stat dc39593..HEAD` measurement, openloop.log:903).
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-4b Verdict paragraph 2, appended to the c-4 verdict
  entry from c-4a (NOTES.md only, one append; zero new runs, zero test/source edits —
  analysis only, per PLAN c-4b). REMAINING DIVERGENCE CANDIDATES — both explicitly
  UNVERIFIED (no replay run exists for either; chip8-core/tests/clip_probe_replay.rs
  replays ONLY comparison 1): (1) the wrap check 0x492 `3904` SKIP_EQ V9,04 + 0x494
  `6007` LD V0,07 — under our default wrap:OFF the wrap probe draw (110,50,n=6) is fully
  off-screen (it would wrap to 46,18 under wrap:ON) and the four follow-up draws
  (40,17),(52,17),(52,23),(40,23) n=2 never collide with each other, so V9=0 != 4 ->
  V0=7 (ERR2) — matches the observed "OURS ERR*" row-4 symptom, but UNVERIFIED (2b-b's
  FINDING is analysis only, never replayed). (2) comparisons 2-4 at 0x486-0x490: `5560`/
  `5570`/`5580` SKIP_EQ (V5,V6 / V5,V7 / V5,V8) + `6006` LD V0,06 -> V0=6 (ERR1) on any
  mismatch; later comparisons overwrite earlier ones (last match wins), then 0x496
  `A85E` + 0x498 `F055` STORE V0 -> mem[0x85E] — this lo-res range's stored domain is
  {0,1,6,7}; 8=ERR3 comes only from the hires re-compare path outside this range.
  Cited verdict inputs (NOTES.md entries, NOT re-run): i-1a-2a record (comparisons 2-4,
  wrap check, store, last-match-wins, domain) and 2b-b "wrap:OFF -> wrap probe off-screen
  -> V9=0!=4 -> V0=7 ERR2, analysis only, unverified". THIS VERDICT IS i-1a-3'S INPUT
  (decide (a) unflipped quirk dimension / (b) VF logical_vf_reset interaction / (c) d-5b
  throttle timing + name the ONE edit site in `step`). M4 quirks NOT re-claimed: reference
  diff stays 24; lower quirks-ratchet.min in the same commit as any fix that shrinks the
  measured diff, never raise it. Evidence (run today): `./verify.sh` -> "evidence: OK
  nonblank=1560 >= evidence.min=1560 / verify: OK". Diffstat of THIS commit, actual
  `git show --stat`: NOTES.md +26/-0 (`git show --stat HEAD`: 1 file changed, 26
  insertions(+), 0 deletions(-)). Learned: the whole lo-res comparison chain stores into
  mem[0x85E] with last-match-wins, so a single wrap:OFF V9=0 already explains the ERR
  mark without any 8xy-family bug — i-1a-3 should test that hypothesis first.
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-4b (NOTES.md-only verdict append; analysis-only, no on-screen claims, 4b N/A). | git show --stat HEAD / git diff --numstat HEAD~1 HEAD -> "NOTES.md | 26 ++++, 1 file changed, 26 insertions(+)" / "26 0 NOTES.md" — matches claimed +26/-0, NOTES-only. | ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK" — matches claim; ACCEPTANCE.md state unchanged (M1/M2/M3/M4-corax/M4-quirks-menu/M5/M6/M9 pass; M4-flags/M7/M8 still fail as recorded). | Honesty spot-check: cited inputs exist — NOTES.md:118 (2b-b FINDING "wrap:OFF -> V9=0!=4 -> V0=7 ERR2 — analysis, unverified"), NOTES.md:72 (i-1a-2a disasm record); clip_probe_replay.rs replays only comparison 1 (line 30: 0x480-0x484), so both divergence candidates are correctly marked UNVERIFIED. Goal (verdict paragraph as i-1a-3 input, no unearned fix claims) met.
- [openloop] 2.12c-iii-d-5d-i-1a-2b-c-4c done: PLAN.md ONLY one edit — c-4 ticked + Done annotation (c-4a verdict commit 62c771c `git show --stat` -> NOTES.md +22/-0; c-4b verdict commit 20103fb -> NOTES.md +26/-0, both re-verified today); wrap hypothesis stays UNVERIFIED — i-1a-3 decides (a)/(b)/(c) next; zero source/test edits, M4 not re-claimed (diff 24 <= ratchet). ./verify.sh -> "verify: OK".
- Learned: 559088f ticked c-4b in PLAN.md WITHOUT a Done annotation — the chain's record is c-4c's annotation; the failed c-4 attempt's "NOTES.md +13" diffstat citation is superseded by the QA-measured real numbers (NOTES.md +17/-0 + PLAN.md +5/-1, reflog-verified).
- [qa] QA PASS 2.12c-iii-d-5d-i-1a-2b-c-4c (PLAN.md tick+Done annotation; no on-screen claims, 4b N/A). | git show HEAD -- PLAN.md -> c-4 ticked `- [x]` + Done annotation present, wrap UNVERIFIED stated; `git show --stat 62c771c` -> "NOTES.md | 22 ++++, 1 file changed, 22 insertions(+)"; `git show --stat 20103fb` -> "NOTES.md | 26 ++++, 26 insertions(+)" — both cited diffstats exact; `git show --numstat c009615` -> "17 0 NOTES.md / 5 1 PLAN.md" — corrected failed-attempt citation matches reflog commit. | cargo test -p chip8-core --test clip_probe_replay -> "test result: ok. 4 passed; 0 failed" (annotation's quoted claim); ./verify.sh -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK", exit 0; i-1a-3 still `- [ ]`, ACCEPTANCE.md untouched (no M4 re-claim). | Scope nuance (not a fail): "PLAN.md ONLY" label is loose — commit actually changed 2 files: PLAN.md +12/-1 plus NOTES.md +2 (standard done-record + Learned line, undisclosed in the annotation); zero source/test edits, goal (tick + honest Done annotation, wrap stays UNVERIFIED for i-1a-3) met.
- [openloop] attempt 1 on "2.12c-iii-d-5d-i-1a-3 Explain WHY it diverges and name the exact fix site: from" failed: session failed or timed out (increment likely too big): aborted after no model output for 6m0s
- [openloop] 2.12a-0a done: fetched the suite's flags screen ONCE — `curl -s -o roms/ref/flags-ref.png https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/flags.png` -> rc=0, 12733 bytes, `file`: "PNG image data, 768 x 384, 8-bit/color RGBA, non-interlaced"; `git check-ignore roms/ref/flags-ref.png` confirms ignored (never committed). Fresh run `target/debug/chip8-cli --frames 5000 --screenshot /tmp/opencode/flags-now.ppm roms/4-flags.ch8` -> rc=0, 6157-byte PPM. Measured 2.12a sampled-px diff (quirks_ref_diff method: 12x block-centre, R>200) of flags-now.ppm vs roms/ref/flags-ref.png = **16**: row 12 cols 9-57, row 13 cols 11-59, row 23 cols 9-57, row 24 cols 11-59 (4 px each — the four flag glyph bands, consistent with the intentional d-5c flip). Control that the measure can fail: same frame vs a deliberately all-white 768x384 ref -> diff 1553 (not vacuous). Checker/verify unchanged as PLAN required: `bash scripts/check-milestones.sh` -> still "4 milestone(s) FAIL" with "FAIL M4 4-flags golden FAIL (match 99% < goldens.min=100)" (the arm is untouched; the ratchet rewrite is 2.12a-0b); `./verify.sh` -> "evidence: OK nonblank=1560 >= evidence.min=1560 / verify: OK", exit 0. 2.12a-0b initializes `flags-ratchet.min` at 16 (measured today, never raised). Zero tracked-file edits beyond this record + the PLAN tick.
