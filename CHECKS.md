# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

- **verify-bootstrap** (M1, WEAK): `sh verify.sh` — exit 0. WEAK: with no Cargo.toml it only
  proves cargo is on PATH and the repo gate runs; it proves no milestone. It becomes a real M1
  check once the workspace exists (then it builds, tests, fmts, clippys and runs evidence.sh).

No ROM/reference check passes yet: no emulator binary exists, so `chip8-cli --frames N
--screenshot` cannot run any ROM in `roms/` (checked 2026-12-10, bootstrap state). The
`scripts/checks/m*.sh` runner and per-milestone checks are Phase 0 increments; each must report
FAIL until its milestone is met. Golden/reference frames do not exist yet — per LESSONS.md, record
a reference only against something outside our own output (Timendus documented pass screens,
REFERENCES.md), and use a ratchet (mismatch may not grow) while a screen is known-wrong.
