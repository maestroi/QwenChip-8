# CHECKS.md — ground-truth checks (exit 0 = pass; tagged with the milestone each proves)

Status 2026-12-10 (lead run; real outputs in NOTES.md): **only verify-gate passes.**
`./verify.sh` exits 0 ("== PASS: format, build, tests, clippy") on the lib-only workspace
(WS1a). No ROM can run yet: `cargo run -p chip8-cli -- --frames 10 --screenshot
/tmp/opencode/m2.ppm roms/1-chip8-logo.ch8` exits 101 ("package(s) `chip8-cli` not found in
workspace") — the same root cause blocks m3–m6. `sh scripts/evidence.sh` exits 2 ("cannot
open scripts/evidence.sh: No such file"); no `scripts/checks/m*.sh` exist. Each bullet below
becomes a real pass only when its command exits 0 and the output is pasted into NOTES.md.

## Checks to come (command, milestone, strength judgement)

- **verify-gate** (M1, half met): `./verify.sh` — fmt + build + test + clippy (+ evidence
  ratchet once present). PASSES since WS1a (lead run 2026-12-10: exit 0, "== PASS: format,
  build, tests, clippy"). Proves format/build/test/clippy on the lib-only workspace — nothing
  about emulation; chip8-cli became a workspace member in WS1b (gate prereq 1, 2026-12-10:
  `cargo run -p chip8-cli` prints `chip8-cli 0.1.0`), but no emulation code exists yet.
- **evidence-logo** (WS-WIRE gate; part of M2/M3): `sh scripts/evidence.sh` — headless
  `--frames 1` on `roms/1-chip8-logo.ch8` writes `.git/openloop-evidence/frame.ppm`, and
  the pixel-match (luminance >= 128 binarized, 2048 px) against the committed UPSTREAM
  reference `tests/refs/ibm-logo.png` (Timendus suite, GPL-3.0) is reported in
  `evidence.txt` and ratcheted by `evidence.min` (82.96 today = blank stub frame vs the
  reference background). Proven able to fail (2026-12-10): wrong reference (all-white
  dummy) → "FAIL: pixel-match 0.00% < evidence.min 82.96%" exit 1; `evidence.min` raised
  to 83.00 → exit 1; restored → exit 0.
- **m2-headless-logo** (M2): `sh scripts/checks/m2.sh` — headless run of
  `roms/1-chip8-logo.ch8`, PPM magic + pixel count above threshold. WEAK as planned: pixel
  count alone never proves rendering (GOAL.md) — must become pixel-match vs the upstream
  reference image (PLAN.md "Strengthen the weak checks").
- **m3-ibm-logo** (M3): `sh scripts/checks/m3.sh` — pixel-match percentage of the IBM logo
  screen against the committed upstream reference (`tests/refs/ibm-logo.png`, Timendus
  suite, GPL-3.0). Strong when it asserts the match against the reference; ratchet, never
  re-record from our own output.
- **m4-corax-flags** (M4): `sh scripts/checks/m4.sh` — corax+ and flags pass screens vs the
  upstream-documented output. Strong against the reference; ANY cross/ERR on the screen is a
  FAIL, never a golden (run 2 burned ~17h here — keep it behind the MVP).
- **m5-br8kout** (M5): `sh scripts/checks/m5.sh` — br8kout frames before/after scripted A/D
  input differ in the paddle region (alive-check per GOAL.md) + human TUI confirmation.
  Moderate: proves motion and input wiring, not game correctness.
- **m6-danm8ku** (M6): `sh scripts/checks/m6.sh` — title frame non-blank + frame after
  scripted input differs. WEAK as planned ("non-blank" proves little) — strengthen with the
  documented title layout once a reference exists.
- **m7-evidence-ratchet** (M7): `sh scripts/checks/m7.sh` — `sh scripts/evidence.sh && echo
  OK` prints OK, and the ratchet provably fails when `evidence.min` is moved past the
  measured value. Proves the ratchet is real, not decorative.
- **fresh-clone** (devops): `sh scripts/fresh-clone.sh` — clean clone builds and verifies;
  proves nothing committed-but-missing sneaks through.

## Weak checks (lead judgement, 2026-12-10)

- m2 threshold + evidence "pixel count": weak (GOAL.md: a pixel/colour count alone is never
  proof) — replace with pixel-match against an upstream reference; ratchet the match.
- m6 "title non-blank": weak — add exact comparison against a reference once captured.
- Naming rule: evidence files follow `<check>.ppm / <check>.ref.ppm / <check>.txt` in
  `.git/openloop-evidence/`; `scripts/evidence.sh` keeps GOAL.md's `frame.ppm`/`evidence.txt`
  (GOAL.md outranks LESSONS.md — ruled 2026-12-10).
