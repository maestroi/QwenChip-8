# DIRECTION.md — qwenchip-8

**Focus:** M3 — download the corax+/flags reference PNGs from REFERENCES.md
(`pictures/corax+.png`, `pictures/flags.png`) into `scripts/checks/refs/`
and wire `sh scripts/checks/m3.sh` to compare the rendered screens against
them in the M2 pattern (luminance-binarised, mismatch ratchet from a real
ceiling, never re-record a golden from our own output), plus the M3 item's
other legs (6-keypad key under scripted input, beep flag observable in headless
CLI output — grep 2026-12-11 confirms `beep` exists only in chip8-core).
Proof: `sh scripts/checks/m3.sh` exits 0.

**Parked:** M7 craft/shooting playability (m7.sh proves the headless input leg
only); M8 polish, [devops] CI, the [ux] reports (each waits for its
milestone); `5-quirks.ch8` (non-goal); conditional `fix:` items stay shut
until their milestone's check is actually failing or weak.

**Watch:** No repeat code-failure pattern — m3/m5/m6/m8 fail on missing
fixtures (refs, keys.txt, version lines), not broken code; every failure has
an equivalent unchecked item. Do not read "evidence: ok" as correctness:
`evidence.min` is 1 until M4 raises it. m6.sh delegates to m5.sh, so M6's
alive leg is unproven until m6.sh is sharpened (noted in the M6 item). New
trap: capping verbose cargo output with `head` in a pipe can fake a cargo
exit 101 (SIGPIPE) — confirm any such failure with output redirected to a
file before adding a fix item.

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
  picture decides — no separate fix item; the CLI must expose the beep flag.
- (2026-12-11) No `keys.txt` exists in the repo; creating it (paddle A/D
  script) is part of the M5 milestone, not a separate increment.
- (2026-12-11) A check run under a `head`/pipe cap can report a spurious
  cargo exit 101 (SIGPIPE truncating verbose output); pipe-induced failures
  are harness artifacts — confirm with redirection before planning a fix.
- (2026-12-11, run 4) M2's conditional fix item is closed ([x], commit
  015a5fb — the audit proved its check strong: 0-px ratchet, byte-identical
  upstream refs, discriminative probes); do not reopen it. Ground truth re-run
  once each: evidence/m1/m2/m4/m7/verify exit 0; m3/m5/m6/m8 exit 1 on missing
  fixtures, each with an equivalent unchecked item — next work is M3's
  reference fixtures.
