# DIRECTION.md — qwenchip-8

**Focus:** The MVP's last blocking defect: TUI held-key direction. First unchecked
item — write tests/test_tui_hold_key.py and make
`python3 tests/test_tui_hold_key.py && ./verify.sh` exit 0: held '7' repeats move
the paddle monotonically >=8px in 1s, SAME direction as headless hold-7 (RIGHT,
x58-63), no stalls. The scheduling fix and '7'/'9' mapping are landed; find and fix
the direction defect (measure first — both paths send key 0x7, so the cause is not
yet proven to be the TUI). Then the score item, then the [ux] M6 re-check.

**Parked:** M7 Danm8ku and all of Phase 5 stay after the MVP. m8.sh's single
failure (missing root `version` line) already has an equivalent unchecked M8 item —
do not pull it forward, do not duplicate it. The --help / tui.rs docs item is polish
and stays below all MVP-blocking work. 5-quirks is a non-goal. No wiring increment
is owed: the ROMs run end to end headless and the TUI draws and exits cleanly. Do
not reopen the landed held-key scheduling fix or the '7'/'9' mapping.

**Watch:** run 17, each ground truth once: evidence.sh, verify.sh, m1–m7 exit 0;
m8 exit 1 solely on the version lines (open item exists — no new increment).
Pattern unchanged: all headless ground truth green while the TUI e2e key direction
is the only open MVP defect. The TUI key area has consumed five sessions (three
rejected paddle-key attempts, one hold-key attempt, then the landed fix) — the
remaining defect is one focused fix; do not re-investigate the landed legs.

**Rulings:**
- MVP is M6 (Br8kout played in the TUI, proven headless); M1–M5 are the
  correctness/evidence work beneath it; M7, M8 and CI come after the MVP.
- `5-quirks.ch8` is excluded (GOAL non-goal): choose quirks defaults that make
  the games in `roms/` play, document them, do not chase the quirks ROM.
- M2/M3 references are the upstream suite's own documented screens
  (`pictures/*.png` + README, URLs verified, stored under `scripts/checks/refs/`);
  never record a golden from our own output until it matches those references —
  ratchet the mismatch first, lower it as fixes land.
- Evidence naming follows GOAL.md (`frame.ppm` + `evidence.txt` in
  `.git/openloop-evidence/`); GOAL outranks LESSONS' per-check naming — per-check
  naming applies when a check produces multiple artifacts.
- Per-check evidence artifacts keep check-prefixed naming with `.ppm`/`.txt`
  extensions (e.g. `m2-chip-8-logo.ppm`): `.ppm` is the project's only image
  format (CLI writes P6, no external crates) and GOAL.md itself names
  `frame.ppm` — no rename increment; the generic `.png` evidence convention
  yields to GOAL. Dropped the stale-`*.rlib` ruling: the pre-bootstrap
  artifacts are gone and `/target/` stays ignored via .gitignore.
- (2026-12-11, run 11) The [ux] role cannot create `reports/` (may only write
  NOTES.md/PLAN.md — proven by the failed M1–M4 ux attempt), so the three
  `test -s reports/*.md` checks were unreachable: the M6/M7/Final-regression
  [ux] items now grep NOTES.md marker bullets instead (marker existence is a
  weak check — QA reviewing the pasted output is the strengthener, noted in
  CHECKS.md). The Phase-5 clone-based checks now bootstrap the clone + build
  when /tmp/opencode/ux-clone is missing.
- (2026-12-11, run 12) The lead does not self-mark increments — sessions close
  items via the green/QA flow. The generic "M6 closed but ux found a defect"
  item was replaced by the specific score item, because GOAL #1's "score
  changes" was never observed ("CANNOT TELL" in the ux report) and no
  automated check covers it; that item decides whether br8kout draws score
  and either fixes the rendering or edits ACCEPTANCE M6 — do not chase
  pixel-exact score proof beyond its ruling. The TUI key fixes are ruled
  MVP-blocking: they sit above M7 and all Phase-5 work.
- (2026-12-11, run 14) Invocation form is part of a check — bare
  `scripts/evidence.sh` exits 126 (not executable) and bare `verify.sh` exits
  127; run `sh scripts/evidence.sh` and `./verify.sh` exactly as CHECKS.md
  names them; invocation failures are harness artifacts, never product
  failures (same family as the SIGPIPE ruling).
- (2026-12-11, run 16) Ground truth re-run once each: evidence.sh, verify.sh,
  m1–m7 exit 0; m8 exits 1 solely on the version lines — equivalent item
  exists, no new increment. Settled: Phase 3 reordered by GOAL #1
  dependency — held-key fix, then score fix (both MVP-blocking defects of
  GOAL success item 1), then the [ux] M6 re-check (so it observes the fixed
  product once), and the --help/tui.rs docs item demoted below them as polish.
  Next work: held-key release, then score, then the re-check.
- (2026-12-11, run 17) Ground truth once each: evidence.sh, verify.sh, m1–m7
  exit 0; m8 exits 1 solely on the missing version lines — the open M8 item
  covers it, so no new increment and no re-plan (PLAN.md unchanged this run).
  The held-key scheduling fix and '7'/'9' mapping are landed and QA-verified:
  do not reopen them. The single open MVP defect is the e2e direction (TUI
  held '7' drives toward the LEFT wall; headless hold-7 reaches the RIGHT wall
  x58-63); the first unchecked item owns it, its negative control reverts the
  scheduling fix, and the cause must be measured before fixing (both paths send
  key 0x7). Order unchanged: direction -> score -> [ux] re-check -> docs -> M7.
  Dropped two discharged rulings to hold the 10-bullet cap: the "CI moved to
  Phase 5" ruling (its placement and rationale live in PLAN.md Phase 5) and the
  SIGPIPE ruling (preserved verbatim in LESSONS.md and subsumed by run 14).
