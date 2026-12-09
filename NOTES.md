# NOTES.md

## 0.1 check-milestones.sh (2026-12-09)

Added `scripts/check-milestones.sh`: one function per M1..M9 running the real
ACCEPTANCE.md commands; golden compares SKIP until `roms/ref/` exists; exit 1 on
any FAIL. Added to CHECKS.md as a ground-truth check.

Evidence — real run today (all FAIL expected, no code yet; exit 1):

```
$ ./scripts/check-milestones.sh
FAIL M1 cargo build failed or target/debug/chip8-cli missing
FAIL M2 target/debug/chip8-cli missing
FAIL M3 target/debug/chip8-cli missing
FAIL M4 target/debug/chip8-cli missing
FAIL M5 no scripted input roms/inputs/keypad.txt yet
FAIL M6 target/debug/chip8-cli missing
FAIL M7 target/debug/chip8-cli missing
FAIL M8 target/debug/chip8-cli missing
FAIL M9 scripts/evidence.sh missing
----
9 milestone(s) FAIL
exit=1
```

Self-check of the trickiest helper (`nonblank`, PPM validation) on synthetic
files — blank rejected, drawn accepted:

```
blank: correctly rejected
drawn: correctly accepted
```

`./verify.sh` still exits 0 (bootstrap state, no Cargo.toml).

Learned / notes:
- No TDD test file added: this is a bash script, not Rust/Go/Python source; the
  repo has no bash test harness (TOOLS.md: cargo tests only). The all-FAIL run
  above and the nonblank sanity check are the verification the plan asked for.
- `nonblank` assumes the exact 13-byte header `P6\n64 32\n255\n` our own CLI will
  emit (noted as a shortcut in the script).
- M5/M7 liveness uses two runs (fewer vs more frames) compared with `cmp`; will
  need real frame counts once the input files land in increment 3.x.
- Dead end: none; first run already behaved as planned.- [qa] QA PASS — increment 0.1 (ce7926c): scripts/check-milestones.sh checker for M1..M9. | ./verify.sh -> "no Cargo.toml yet - bootstrap state", exit=0 (as claimed). | ./scripts/check-milestones.sh -> 9 FAIL lines (M1..M9) + "9 milestone(s) FAIL", exit=1; byte-identical to NOTES.md evidence, correct for bootstrap state (no false PASS). | nonblank() self-check on synthetic PPMs -> "blank: correctly rejected" / "drawn: correctly accepted" (claim reproduced). | CHECKS.md line 3 lists scripts/check-milestones.sh as a ground-truth check (claim true); script is executable.
