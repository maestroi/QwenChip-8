# DIRECTION.md — qwenchip-8

**Focus:** Close M1 for free (`sh scripts/checks.sh m1` already exits 0), then
M2: store the logo reference PNGs from REFERENCES.md under
`scripts/checks/refs/` and make `sh scripts/checks/m2.sh` pixel-compare
against them (ratchet the mismatch, lower it as fixes land). Proof:
`sh scripts/checks/m2.sh` exits 0.

**Parked:** M7 craft/shooting playability (m7.sh's input leg passes, play
start not yet proven); M8 polish, [devops] CI, the [ux] reports (each waits
for its milestone); `5-quirks.ch8` (non-goal); the conditional `fix:` items
stay shut until their milestone closes.

**Watch:** No repeat failure pattern — evidence.sh, M1 and M7 all pass; the
open gaps are missing fixtures (refs, keys.txt), not broken code. Do not read
"evidence: ok" as correctness: `evidence.min` is 1 until M4 raises it.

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
- (2026-12-11) 7-beep's blank frame at 60 frames is inconclusive (the suite
  README: the icon flashes in SOS morse, gaps are normal); the M3 reference
  picture decides — no separate fix item; the CLI must expose the beep flag
  (grep 2026-12-11 confirms `beep` exists only in chip8-core/src/cpu.rs).
- (2026-12-11) No `keys.txt` exists in the repo; creating it (paddle A/D
  script) is part of the M5 milestone, not a separate increment.
- (2026-12-11) Ground-truth checks re-run once each: evidence.sh ok, M1 PASS,
  M7 PASS; m2/m3 exit 1 (refs not stored), m5 exit 1 (keys.txt missing),
  M8 version grep 0/1/1. Every failure already has an equivalent unchecked
  item, so no new `- [ ]` increment was added; PLAN.md changed only to merge
  the version clause into M8 (its check needs the lines; the devops item sat
  below M8) and to require M4 to raise the weak `evidence.min` floor (1;
  logo frame = 1573 non-zero bytes).
- (2026-12-11) Dropped the superseded CHECKS.md-skeleton and danm8ku
  re-verify rulings (both items closed) and the stale "harness is the first
  unchecked item" ruling (harness landed and QA-passed).
