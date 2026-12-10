# CHECKS.md — ground-truth checks (exit 0 = pass; tagged with the milestone each proves)

Status 2026-12-10 (lead pass): **no ground-truth check passes yet.** The repo has no code:
`./verify.sh` prints `FAIL: no Cargo.toml — the workspace ... has not been bootstrapped yet`;
`scripts/evidence.sh` does not exist (`sh scripts/evidence.sh` → "cannot open"); no
`scripts/checks/m*.sh` exist. Nothing below is proven — each bullet becomes a real pass only
when its command exits 0 and the output is pasted into NOTES.md.

## Checks to come (command, milestone, strength judgement)

- **verify-gate** (M1): `./verify.sh` — fmt + build + test + clippy (+ evidence ratchet once
  present). Strong only because it includes `cargo test` and the evidence step; by itself it
  proves nothing about emulation. Currently FAILS: no Cargo.toml.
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
