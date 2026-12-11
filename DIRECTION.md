# DIRECTION.md — qwenchip-8

**Focus:** M4 — raise `evidence.min` from 1 to a meaningful raise-only floor
(logo frame measures 1573 non-zero bytes; e.g. >= 1000) and keep the
raise-only spot check honest, so `evidence: ok` stops proving almost nothing.
Proof: `sh scripts/evidence.sh && ./verify.sh` exits 0 with the PASS line
containing ", evidence ratchet", `cat evidence.min` shows the raised floor, and
a temporarily higher floor in a `/tmp/opencode` copy makes evidence.sh fail.
Then M5: create `keys.txt` (paddle A/D press/release) and make m5/m6 prove the
paddle moves in the bottom rows.

**Parked:** M7 craft/shooting playability (m7.sh proves the headless input leg
only); M8 polish, [devops] CI, the [ux] reports (each waits for its
milestone); `5-quirks.ch8` (non-goal); conditional `fix:` items stay shut
until their milestone's check is actually failing or weak.

**Watch:** No repeat code-failure pattern — m5/m6/m8 fail on missing fixtures
(keys.txt, version lines), not broken code, and each has an equivalent
unchecked item. Do not read "m4: PASS" as a meaningful floor: `evidence.min`
is still 1 until M4 raises it. m6.sh delegates to m5.sh, so M6's alive leg is
unproven until m6.sh compares successive headless frames itself (noted in the
M6 item). Trap: capping verbose cargo output with `head` in a pipe can fake a
cargo exit 101 (SIGPIPE) — confirm with redirection before planning a fix.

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
- (2026-12-11) No `keys.txt` exists in the repo; creating it (paddle A/D
  script) is part of the M5 milestone, not a separate increment.
- (2026-12-11) A check run under a `head`/pipe cap can report a spurious
  cargo exit 101 (SIGPIPE truncating verbose output); pipe-induced failures
  are harness artifacts — confirm with redirection before planning a fix.
- (2026-12-11, run 4) M2's conditional fix item is closed ([x], commit
  015a5fb — the audit proved its check strong: 0-px ratchet, byte-identical
  upstream refs, discriminative probes); do not reopen it.
- (2026-12-11, run 5) M3 closed and archived; ground truth re-run once each:
  evidence/m1/m2/m3/m4/m7 exit 0 (both logos and corax+/flags pixel-match the
  upstream refs), m5/m6 exit 1 on missing keys.txt and m8 exit 1 on missing
  version lines — every failure has an equivalent unchecked item, so no new
  increments were added; next work is M4 (raise the evidence floor), then M5.