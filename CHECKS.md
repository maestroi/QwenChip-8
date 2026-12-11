# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

No ground-truth check passes right now (fresh bootstrap: no code exists, no binary).
The repo gate `./verify.sh` fails with `verify.sh: FAIL: no Cargo.toml` — the expected
fresh-state failure recorded in ACCEPTANCE.md M1, already covered by the unchecked
`[skeleton]` and `[M1]` items in PLAN.md. No ROM or reference-compare check can run
until `chip8-cli` exists.

When a check passes, add a bullet in this format, tagged with the milestone it proves:

- **verify** (M1): `./verify.sh` — exits 0 printing `PASS: fmt, build, tests, clippy`.

Weak-check notes (checks to strengthen or not trust as sole proof):

- The `[skeleton]` check (`chip8-cli --headless --frames 300 --screenshot ... roms/br8kout.ch8`
  exits 0, PPM header `P6 64 32`) is weak by design — exit-0/file-exists class: it proves the
  binary runs, not that the ROM emulates. Behavioural proof lives in M3 (paddle/ball/brick
  pixels move between screenshots) and M5 (test-ROM screens vs the REFERENCES.md pictures).
  Any milestone whose only check is of this class gets a strengthening increment (compare
  against a known-good reference, assert exact values) before it is trusted.
- Evidence files, when produced, must be named per check: `<check>.png/.ppm` (our frame),
  `<check>.ref.png` (reference), `<check>.txt` (text report), under the git dir's
  `openloop-evidence/` — overwrite, never numbered copies (LESSONS.md).
