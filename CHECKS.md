# CHECKS.md — ground-truth checks, one bullet per check that passes

State as of 2026-12-11 (lead run): **no ground-truth check passes right now.** The repo
has no code yet (`git ls-files`: docs + roms only); `sh ./verify.sh` fails closed with
`verify.sh: FAIL: no Cargo.toml` (real output, run once). No binary exists, so no ROM /
reference compare can run; `scripts/evidence.sh` does not exist yet. Bullets are added as
checks start passing, tagged with the milestone they prove.

Weak checks to watch (criterion alone proves little):

- **m2-nonblank** (M2, planned): the original M2 criterion "pixels are not all one value"
  is weak per GOAL.md (blank frame / colour count is never proof); PLAN.md M2 now requires a
  pixel-match ratchet against the suite's reference picture `pictures/chip-8-logo.png`.
- **evidence-exit0** (M3, planned): `scripts/evidence.sh` exiting 0 with a ratchet number is
  only meaningful once the number is a match against a reference, not a self-recorded hash.
- **self-recorded-goldens** (M4/M5, planned): a golden frame hash recorded from this program's
  own output freezes bugs; for test ROMs the reference is the suite's published pictures
  (REFERENCES.md). Goldens may only be recorded after the screen is verified against them.
