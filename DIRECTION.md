# DIRECTION.md — qwenchip-8

**Focus:** Fix the one failing ROM: `danm8ku.ch8` renders a blank frame
(header-only PPM at 20 and 60 frames) while its title must show — diagnose the
CPU gap it exposes and fix the core (re-verify item, top of PLAN.md). Proof:
`./target/debug/chip8-cli --frames 60 --screenshot /tmp/opencode/danm8ku.ppm
roms/danm8ku.ch8 && test "$(tr -d '\000' < /tmp/opencode/danm8ku.ppm | wc -c)"
-gt 100` exits 0, then the Phase 0.5 checks harness lands so every milestone is
measured. Br8kout is alive (frames differ 30 vs 60) — protect that.

**Parked:** Danm8ku *playability* (M7 — waits for the core fix and the MVP);
M2/M3 reference compares until `scripts/checks/` + the reference pictures
under `scripts/checks/refs/` exist; `5-quirks.ch8` (non-goal); M8/CI polish.

**Watch:** Pattern: increments green (skeleton, QA, verify PASS) while a
shipped ROM's ground-truth probe fails — attack the cause, don't add more
green items. QA also saw br8kout PPMs identical with/without `--input` —
input may not reach the core; M5 must prove the paddle moves. The CLI has no
beep output at all (M3 must expose the core's `beep()` flag).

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
