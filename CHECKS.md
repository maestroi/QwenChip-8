# CHECKS.md — ground-truth checks (exit 0 = pass; tagged with the milestone each proves)

NOTE (lead run 2026-12-10, third pass): the status paragraph below and the "second pass"
section are stale — wiring is done (WS-WIRE2 archived) and frames render. See the
"third pass" section for today's measured state.
CORRECTION (A10a, 2026-12-10): the third/fourth-pass claim of a "missing text line" in
`2-ibm-logo.ch8` (119 ref px, rows 9–21) is WRONG — those pixels were invented by the
interpolating reference reduction, not by a missing opcode. The frame matches the
upstream reference exactly (see the evidence-logo bullet).

Status 2026-12-10 (WS-WIRE gate closed; real outputs in NOTES.md): **verify-gate and
evidence-logo pass.** `./verify.sh` exits 0 ("== PASS: format, build, tests, clippy,
evidence ratchet"); `cargo run -p chip8-cli -- --frames 10 --screenshot ...
roms/1-chip8-logo.ch8` exits 0 with P3 magic; `sh scripts/evidence.sh` exits 0
("pixel-match 82.96% >= evidence.min 82.96%"). The frame is still BLANK (frame() runs no
opcodes until Group A) — M2–M7 remain unmet; no `scripts/checks/m*.sh` exist yet. Each
bullet below becomes a real pass only when its command exits 0 and the output is pasted
into NOTES.md.

## Lead run 2026-12-10 (second pass) — real ROM/reference compare results

- **evidence-logo** (M7, part of M2/M3): PASS — `sh scripts/evidence.sh && echo OK` exit 0,
  "OK: pixel-match 82.96% >= evidence.min 82.96%". WEAK while frames are blank: the
  binarized reference is mostly dark background, so a blank stub frame scores 82.96% —
  the ratchet is real but only becomes meaningful once opcodes render (A1+).
- **m2-headless-logo** (M2): mechanical PASS — `cargo run -p chip8-cli -- --frames 10
  --screenshot /tmp/opencode/m2.ppm roms/1-chip8-logo.ch8` exit 0, P3 magic — but the frame
  is BLANK (lit px = 0): the logo is NOT shown. WEAK (exit-code/magic criterion).
- **m3-ibm-logo** (M3): FAIL — `2-ibm-logo.ch8` frame has 0 lit px vs the upstream reference
  `tests/refs/ibm-logo.png` with 349 lit px (64x32, luminance >= 128 binarized).
- **m4-corax-flags** (M4): FAIL — `3-corax+.ch8` frame has 0 lit px vs the non-blank
  `tests/refs/corax+.png` pass screen (NOTES QA: 732 lit px). flags compare cannot run yet
  (`tests/refs/flags.png` not committed — open PLAN item).
- **m5-br8kout / m6-danm8ku / m7-evidence-ratchet script**: cannot run today — no
  `scripts/checks/m*.sh` and no `tests/keys/*.txt` exist yet (open PLAN items).
- Root cause of every ROM failure: `Machine::frame()` runs no opcodes
  (`chip8-core/src/machine.rs`; `cpu.rs` stub nops all game opcodes) — PLAN.md WS-WIRE2 +
  Group A. All six checks fail for this ONE cause.

## Lead run 2026-12-10 (third pass) — measured, each command run once

Wiring is DONE (WS-WIRE2 archived); the "frames blank / frame() runs no opcodes" state above
is stale. Measured today: `sh scripts/evidence.sh` exit 0 ("OK: pixel-match 87.74% >=
evidence.min 87.74%"). `1-chip8-logo.ch8` renders: exit 0, P3, 520 lit px (10 frames) —
M2's frame shows the logo; criterion still WEAK (pixel count, no reference for this ROM).
`2-ibm-logo.ch8` vs `tests/refs/ibm-logo.png`: ours 230 / ref 349, overlap 230, extra 0 —
logo glyphs render, TEXT LINE MISSING (119 ref px, rows 9–21) → A10a. `3-corax+.ch8` (60
frames) vs `tests/refs/corax+.png`: ours 541 / ref 711, overlap 527 — PARTIAL → D2.
`br8kout.ch8` (30 frames): 13 lit px, title not drawn. `danm8ku.ch8` (30 frames): 0 lit px,
fully blank → C1. flags compare cannot run (`tests/refs/flags.png` not committed); m5/m6
cannot run (no `scripts/checks/*.sh`, no `tests/keys/*.txt`); loop checks m2–m7 fail only
because the check scripts do not exist yet (PLAN.md Phase 2 items). Root cause of the game
failures: Group A opcodes A6a–A9c are nops in `cpu.rs`.

## Lead run 2026-12-10 (fourth pass) — measured once, each command run once

`sh scripts/evidence.sh` → exit 0, "OK: pixel-match 87.74% >= evidence.min 87.74%"
(M7 ratchet holds). `1-chip8-logo.ch8` 10 frames → exit 0, P3, 520 lit px — WEAK
criterion (pixel count, no reference for this ROM). `2-ibm-logo.ch8` vs
`tests/refs/ibm-logo.png` → ours 230 / ref 349, overlap 230, extra 0, missed 119 —
text line still missing (A10a). `3-corax+.ch8` 60 frames vs `tests/refs/corax+.png`
→ ours 563 / ref 711, overlap 558, extra 5, missed 153 — improved from 541/527, still
partial (D2, after MVP). `br8kout.ch8` 30 frames → 205 lit px (was 13: A6+ opcodes
were the root cause; gameplay unproven — no `tests/keys/`, no `m5.sh`).
`danm8ku.ch8` 30 frames → 0 lit px, still blank (C1). flags compare cannot run
(`tests/refs/flags.png` not committed); m5/m6/m7 scripts do not exist — the loop's
m2–m7 failures are the missing scripts, not new emulator faults. Passing right now:
verify-gate, evidence-logo (see "Checks to come" bullets below for commands).

## Lead run 2026-12-10 (fifth pass) — measured once, each command run once

Group A is COMPLETE: ibm-logo and corax+ both match their upstream references EXACTLY with
the point-sampled reduction (`-filter point -resize 64x32!`, luminance >= 128 binarized).
- **evidence-logo** (M7): PASS — `sh scripts/evidence.sh` exit 0, "OK: pixel-match
  93.55% >= evidence.min 93.55%" (2026-12-10: `evidence.min` raised 87.74 → 93.55, the
  A10a-measured value; floor holds exactly, fail-proof wrong reference
  `tests/refs/corax+.png` → "FAIL: pixel-match 71.04% < evidence.min 93.55%" exit 1).
- **m3-ibm-logo** (M3): measured EXACT — `2-ibm-logo.ch8` 10 frames vs
  `tests/refs/ibm-logo.png`: ours 230 / ref 230, overlap 230, extra 0, missed 0. The loop
  check fails only because `scripts/checks/m3.sh` does not exist yet (top wiring increment).
- **m4-corax-flags** (M4): corax+ measured EXACT — `3-corax+.ch8` 60 frames vs
  `tests/refs/corax+.png`: ours 563 / ref 563, overlap 563, extra 0, missed 0. The old
  "ref 732 / missed 169 / partial" was the interpolating-reduce artifact A10a fixed for
  ibm-logo. flags compare cannot run (`tests/refs/flags.png` not committed). `m4.sh` now
  exists and passes (corax+ half, 2026-12-10 — see the m4 bullet below).
- **m2-headless-logo** (M2): PASS — `sh scripts/checks/m2.sh && echo OK` exit 0,
  "OK: m2 chip8-logo exact match — overlap 520, extra 0, missed 0 (ours 520 / ref 520)".
  Strengthened from the old WEAK count-only criterion: headless 10 frames of
  `1-chip8-logo.ch8` (exit 0 + P3) pixel-matched against the committed UPSTREAM
  `tests/refs/chip-8-logo.png` (point-sampled, luminance>=128 binarized) — exact match.
  Fail-proof: `sh scripts/checks/m2.sh tests/refs/corax+.png` →
  "FAIL: overlap 147 (want 520), extra 373 (want 0), missed 416 (want 0)" exit 1.
- **m5-br8kout** (M5): `br8kout.ch8` 30 frames = 205 lit px — no reference, gameplay
  unproven; needs WS7 input + `tests/keys/` + `m5.sh` (MVP path).
- **m6-danm8ku** (M6): `danm8ku.ch8` 30 frames = 152 lit px — IMPROVED from 0 (the
  "fully blank" note is stale); partial render, no reference; C1 re-diagnosis + `m6.sh`.
- The loop's m2–m7 failures were MECHANICAL: `scripts/checks/*.sh` and `tests/keys/` did
  not exist. Now scripted and passing: verify-gate, evidence-logo, m2/m3/m4/m7. Remaining:
  m1/m5/m6 (m5/m6 need WS7 input + `tests/keys/` — MVP path).

## Checks to come (command, milestone, strength judgement)

- **verify-gate** (M1 — now wrapped by `scripts/checks/m1.sh`; see the m1-gate bullet below): `./verify.sh` — fmt + build + test + clippy (+ evidence
  ratchet once present). PASSES since WS1a (lead run 2026-12-10: exit 0, "== PASS: format,
  build, tests, clippy"). Proves format/build/test/clippy on the lib-only workspace — nothing
  about emulation; chip8-cli became a workspace member in WS1b (gate prereq 1, 2026-12-10:
  `cargo run -p chip8-cli` prints `chip8-cli 0.1.0`), but no emulation code exists yet.
- **evidence-logo** (WS-WIRE gate; part of M2/M3; strengthened by A4a 2026-12-10):
  `sh scripts/evidence.sh` — headless `--frames 1` on `roms/2-ibm-logo.ch8` writes
  `.git/openloop-evidence/frame.ppm`, and the pixel-match (luminance >= 128 binarized,
  2048 px) against the committed UPSTREAM reference `tests/refs/ibm-logo.png` (Timendus
  suite, GPL-3.0) is reported in `evidence.txt` and ratcheted by `evidence.min`. A4a
  re-paired the run to the ROM the reference depicts (the old `1-chip8-logo.ch8` stopgap
  only passed while frames were blank: 82.96 = blank vs the reference's dark background);
  the ratchet ROSE to 87.74 (frame 1 draws the logo's first two glyphs; full 6-glyph frame
  at 10 frames matches 94.19% with overlap=230/extra=0). Proven able to fail (A4a):
  `evidence.min` raised to 88.00 → "FAIL: pixel-match 87.74% < evidence.min 88.00%"
  exit 1; wrong reference `sh scripts/evidence.sh tests/refs/corax+.png` → "FAIL:
  pixel-match 64.99%" exit 1; restored → exit 0. A10a (2026-12-10) fixed the reference
  reduction to `-filter point`: the default resize interpolates and invents 119 "on" px
  (`ibm-logo.png` is a crisp 12x scale — every 12x12 block uniform, 2 colours, 33120
  bright px / 144 = 230 true lit px, not the interpolated 349). The check now measures
  93.55% at 1 frame (was 87.74% interpolated), and the A10a compare at 10 frames is an
  EXACT match: ours 230 / ref 230, overlap 230, extra 0, missed 0. Re-proven able to
  fail: `sh scripts/evidence.sh tests/refs/corax+.png` → "FAIL: pixel-match 71.04%" exit 1.
  Ratchet raised to 93.55 (2026-12-10): the floor now equals the measured value exactly.
- **m2-headless-logo** (M2): `sh scripts/checks/m2.sh` — headless run of
  `roms/1-chip8-logo.ch8`, PPM magic + pixel count above threshold. WEAK as planned: pixel
  count alone never proves rendering (GOAL.md) — must become pixel-match vs the upstream
  reference image (PLAN.md "Strengthen the weak checks").
- **m3-ibm-logo** (M3): PASS — `sh scripts/checks/m3.sh` exit 0, "OK: m3 exact match —
  overlap 230, extra 0, missed 0 (ours 230 / ref 230)" (2026-12-10). Headless 10 frames of
  `roms/2-ibm-logo.ch8` vs the committed upstream reference `tests/refs/ibm-logo.png`
  (Timendus suite, GPL-3.0), reduced with `-filter point -resize 64x32!`, luminance>=128
  binarized; asserts the EXACT match (overlap==230, extra==0, missed==0) — never re-recorded
  from our own output. Proven able to fail: `sh scripts/checks/m3.sh tests/refs/corax+.png`
  → "FAIL: overlap 70 (want 230), extra 160 (want 0), missed 493 (want 0)" exit 1.
- **m4-corax-flags** (M4): PASS (corax+ half) — `sh scripts/checks/m4.sh` exit 0, "OK: m4
  corax+ exact match — overlap 563, extra 0, missed 0 (ours 563 / ref 563)" (2026-12-10).
  Headless 60 frames of `roms/3-corax+.ch8` vs the committed upstream reference
  `tests/refs/corax+.png` (Timendus suite, GPL-3.0), reduced with `-filter point
  -resize 64x32!`, luminance>=128 binarized; asserts the EXACT match (overlap==563,
  extra==0, missed==0) — never re-recorded from our own output. Proven able to fail:
  `sh scripts/checks/m4.sh tests/refs/ibm-logo.png` → "FAIL: overlap 70 (want 563),
  extra 493 (want 0), missed 160 (want 0)" exit 1. flags half still cannot run
  (`tests/refs/flags.png` not committed — PLAN.md).
- **m1-gate** (M1): PASS — `sh scripts/checks/m1.sh` exit 0, "OK: m1 — cargo build
  --workspace and ./verify.sh both exit 0" (2026-12-10). Runs `cargo build --workspace`
  and `./verify.sh` (fmt/build/test/clippy/evidence ratchet) and requires both exit 0 plus
  the "== PASS: format, build, tests, clippy, evidence ratchet" line; measured: 32
  "test result: ok", 0 FAILED, "OK: pixel-match 93.55% >= evidence.min 93.55%". Writes
  `.git/openloop-evidence/{m1.build.txt,m1.verify.txt,m1.txt}` (no .ppm — M1 has no
  frame). Proven able to fail: run on a clone with a deliberately broken
  `chip8-core/src/lib.rs` → "FAIL: cargo build --workspace exited nonzero" exit 1.
- **m5-br8kout** (M5): PASS — `sh scripts/checks/m5.sh` exit 0, "OK: m5 br8kout paddle
  responds to scripted input — 'a'(7) LEFT to x 22-27, 'd'(9) RIGHT to x 42-47 vs baseline
  [30-35]; alive-check passed" (2026-12-10). Three headless 140-frame runs of
  `roms/br8kout.ch8`: no keys (baseline), the key-7 lines of `tests/keys/br8kout.txt`
  ('a' in the TUI), the key-9 lines ('d'); asserts the exact measured row-30 paddle ranges
  (30-35 / 22-27 / 42-47 — measured + QA-reproduced; direction 7=LEFT/9=RIGHT cross-verified
  in B3a) and the GOAL alive-check (each keyed frame differs from baseline). Proven able to
  fail: `sh scripts/checks/m5.sh <1-frame-tap keys file>` → three FAIL lines (a-run frame
  equals baseline, range mismatch, not strictly LEFT) exit 1. Prints the human `--tui`
  confirmation prompt on pass. Moderate: proves motion + input wiring, not game correctness.
- **m6-danm8ku** (M6): `sh scripts/checks/m6.sh` — title frame non-blank + frame after
  scripted input differs. WEAK as planned ("non-blank" proves little) — strengthen with the
  documented title layout once a reference exists.
- **m7-evidence-ratchet** (M7): PASS — `sh scripts/checks/m7.sh && echo OK` exit 0, "OK: m7 —
  ratchet holds at 93.55 and fails when the floor is raised past the measured value"
  (2026-12-10). Runs `sh scripts/evidence.sh` at the committed floor (prints OK), then moves
  `evidence.min` to 99.99 (evidence.sh fails when pixel-match < min, so the fail proof must
  RAISE the floor — the PLAN item's "lower" wording was a slip) and requires a FAIL line,
  restores the floor via trap and re-runs evidence.sh so the evidence files hold the passing
  state. Real fail-proof output: "FAIL: pixel-match 93.55% < evidence.min 99.99%". Writes
  `.git/openloop-evidence/{m7.txt,m7.fail.txt}` (overwrite).
- **fresh-clone** (devops): `sh scripts/fresh-clone.sh` — clean clone builds and verifies;
  proves nothing committed-but-missing sneaks through.

## Weak checks (lead judgement, 2026-12-10)

- m2 threshold + evidence "pixel count": weak (GOAL.md: a pixel/colour count alone is never
  proof) — replace with pixel-match against an upstream reference; ratchet the match.
- m6 "title non-blank": weak — add exact comparison against a reference once captured.
- Naming rule: evidence files follow `<check>.ppm / <check>.ref.ppm / <check>.txt` in
  `.git/openloop-evidence/`; `scripts/evidence.sh` keeps GOAL.md's `frame.ppm`/`evidence.txt`
  (GOAL.md outranks LESSONS.md — ruled 2026-12-10).
