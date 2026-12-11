# DIRECTION.md — qwenchip-8

**Focus:** M5 — create `keys.txt` (paddle A/D press/release per
roms/LICENSES.md) and make `sh scripts/checks/m5.sh` prove the bottom-row
paddle region changes under `--input keys.txt` (QA saw byte-identical PPMs
with/without input — prove input reaches the core). Then M6: m6.sh must
compare successive headless frames itself, not delegate to m5.sh.

**Parked:** M7 playability beyond its input leg; M8 conformance (version
lines), CI, all [ux] report items (each waits for its milestone); 5-quirks
(non-goal); conditional `fix:` items stay shut until their milestone's check
is actually failing or weak.

**Watch:** m5/m6/m8 fail on missing fixtures (keys.txt, version lines), not
broken code — each already has an equivalent unchecked item, so no new
increments; do not read m7's PASS as playability proof, and remember m6.sh
delegates to m5.sh. Trap: piping a check script into `tail`/`head` masks its
exit code (judge by its failure lines, or redirect) — and a pipe can fake a
cargo exit 101 (SIGPIPE); confirm with redirection before planning a fix.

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
- (2026-12-11) No `keys.txt` exists in the repo; creating it (paddle A/D
  script) is part of the M5 milestone, not a separate increment.
- (2026-12-11) A check run under a `head`/pipe cap can report a spurious
  cargo exit 101 (SIGPIPE truncating verbose output); pipe-induced failures
  are harness artifacts — confirm with redirection before planning a fix.
- (2026-12-11) M2's conditional fix item is closed ([x], commit
  015a5fb — the audit proved its check strong: 0-px ratchet, byte-identical
  upstream refs, discriminative probes); do not reopen it.
- (2026-12-11, run 6) Ground truth re-run once each: evidence/m1/m2/m3/m4/m7
  exit 0 (M4's floor 1500 is now real); m5/m6 exit 1 on missing keys.txt and
  m8 exit 1 on missing version lines — every failure has an equivalent
  unchecked item, so no new increments were added; next work is M5.
- (2026-12-11, run 6) Per-check evidence artifacts keep check-prefixed naming
  with `.ppm`/`.txt` extensions (e.g. `m2-chip-8-logo.ppm`): `.ppm` is the
  project's only image format (CLI writes P6, no external crates) and GOAL.md
  itself names `frame.ppm` — no rename increment; the generic `.png` evidence
  convention yields to GOAL. Dropped the stale-`*.rlib` ruling: the
  pre-bootstrap artifacts are gone and `/target/` stays ignored via .gitignore.