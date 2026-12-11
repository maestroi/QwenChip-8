# DIRECTION.md — qwenchip-8

**Focus:** M3 — download the corax+/flags reference PNGs from REFERENCES.md
(`pictures/corax+.png`, `pictures/flags.png`) into `scripts/checks/refs/` and
wire `sh scripts/checks/m3.sh` to compare the rendered screens against them in
the M2 pattern (luminance-binarised, mismatch ratchet from a real ceiling,
never re-record a golden from our own output), plus the M3 item's other legs
(6-keypad key under scripted input, beep flag observable in headless CLI
output). Proof: `sh scripts/checks/m3.sh` exits 0.

**Parked:** M7 craft/shooting playability (m7.sh proves the headless input leg
only); M8 polish, [devops] CI, the [ux] reports (each waits for its milestone);
`5-quirks.ch8` (non-goal); the conditional `fix:` items stay shut until their
milestone's check is actually failing or weak (M2's closed at 0 mismatch px —
its fix item's condition is not met).

**Watch:** No repeat code-failure pattern — every failing check (m3, m5, m6,
m8) fails on a missing fixture (refs, keys.txt, version lines), not broken
code; the code paths pass everything they can currently prove. Do not read
"evidence: ok" as correctness: `evidence.min` is 1 until M4 raises it. New
trap: capping verbose cargo output with `head` in a pipe can fake a cargo
exit 101 (SIGPIPE) — m1.sh showed one today; confirm any such failure with
output redirected to a file before adding a fix item.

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
- (2026-12-11, run 3) Ground-truth checks re-run once each: evidence.sh, m1,
  m2, m7, verify PASS; m3/m5/m6/m8 exit 1 on missing fixtures (corax+ ref,
  keys.txt, version lines) — every failure has an equivalent unchecked item,
  so PLAN.md is unchanged; next work is M3's reference fixtures. (Supersedes
  the earlier run-record bullet, whose "m2 exit 1 / next is M2" no longer
  holds: M2 closed at 0 mismatch px.)
- (2026-12-11) A check run under a `head`/pipe cap can report a spurious
  cargo exit 101 (SIGPIPE truncating verbose output); m1.sh's 101 was proven
  an artifact by a file-redirect re-run exiting 0. Pipe-induced failures are
  harness artifacts — confirm with redirection before planning a fix.
