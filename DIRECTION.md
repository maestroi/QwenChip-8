# DIRECTION.md — qwenchip-8

**Focus:** Land the Phase 0.5 checks harness (`scripts/checks.sh` +
`scripts/checks/m1.sh`…`m8.sh`, references stored under
`scripts/checks/refs/` from REFERENCES.md) so every milestone is graded by a
real command, then close M1 immediately (`./verify.sh &&
./target/debug/chip8-cli --help` already passes today) and start M2's logo
reference compares. Proof: `sh scripts/checks.sh --list` exits 0 and lists
M1–M8, and every `scripts/checks/m*.sh` exists.

**Parked:** Danm8ku *playability* (M7 — craft/shooting; title render is proven);
M8/CI polish and the final ux regression; `5-quirks.ch8` (non-goal). M2/M3
reference compares stay parked until the harness + refs land.

**Watch:** Two open leads already recorded in PLAN, do not let them slip:
br8kout PPMs were byte-identical with/without `--input keys.txt` (QA) — M5
must prove the paddle moves in the bottom rows; the CLI prints nothing about
the beep flag (M3 must expose `Cpu::beep()`). No new failure pattern: every
runnable ground-truth check passed on the 2026-12-11 re-run.

**Rulings:**
- MVP is M6 (Br8kout played in the TUI, proven headless); M1–M5 are the
  correctness/evidence work beneath it; M7, M8 and CI come after the MVP.
- The CI pipeline item moved from Phase 0.5 to Phase 5: it serves no GOAL.md
  acceptance item and would otherwise queue ahead of MVP work.
- `5-quirks.ch8` is excluded (GOAL non-goal): choose quirks defaults that make
  the games in `roms/` play, document them, do not chase the quirks ROM.
- M2/M3 references are the upstream suite's own documented screens
  (`pictures/*.png` + README, URLs verified, stored under `scripts/checks/refs/`);
  never record a golden from our own output until it matches those references —
  ratchet the mismatch first, lower it as fixes land.
- Evidence naming follows GOAL.md (`frame.ppm` + `evidence.txt` in
  `.git/openloop-evidence/`); GOAL outranks LESSONS' per-check naming — per-check
  naming applies when a check produces multiple artifacts.
- Stale `target/debug/*.rlib` files from the pre-bootstrap experiment are
  ignored build output; never commit them, keep `/target/` ignored.
- CHECKS.md starts with zero passing bullets — SUPERSEDED 2026-12-11: skeleton,
  tui-pty, verify-gate (M1) and evidence-ratchet (M4) now pass and are recorded.
- (2026-12-11) The blank danm8ku frame contradicts the skeleton's `[x]`
  end-to-end claim, so it becomes a `- [ ] re-verify:` item ABOVE the checks
  harness; it is core correctness, not M7 playability — the MVP ruling stands.
- (2026-12-11) 7-beep's blank frame at 60 frames is inconclusive (the suite
  README: the icon flashes in SOS morse, gaps are normal); the M3 reference
  picture decides — no separate fix item; the CLI must expose the beep flag.
- (2026-12-11) No `keys.txt` exists in the repo; creating it (paddle A/D
  script) is part of the M5 milestone, not a separate increment.
- (2026-12-11) All runnable ground-truth checks re-run once each and pass
  (verify.sh PASS, evidence ok, danm8ku_title ref-compare ok, tui_pty ok,
  danm8ku probe 919>100): no failing check, no wiring gap, so PLAN.md is
  unchanged — the harness remains the first unchecked item and M1 can close
  on its first session without extra work.
