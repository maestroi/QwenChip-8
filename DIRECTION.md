# DIRECTION.md — qwenchip-8

**Focus:** The last open MVP defect: Br8kout "score changes" (GOAL #1 / ACCEPTANCE
M6) — the first unchecked item. Decide what roms/br8kout.ch8 actually draws (inspect
its data against the chip8Archive reference for this ROM): either score digits appear
after a scripted brick hit (measured score-region pixel change pasted in NOTES.md) or
record the no-score ruling and edit ACCEPTANCE M6. Proof: `sh scripts/checks/m6.sh`
exits 0 plus the NOTES.md bullet; QA-PASS closes it. Then the [ux] M6 re-check, then
the docs item.

**Parked:** M7 Danm8ku, the --help/tui.rs docs polish and all of Phase 5 stay after
the MVP. m8.sh's version-line failure is covered by the open M8 item — do not pull it
forward, do not duplicate it. Do not reopen the landed '7'/'9' mapping or held-key
scheduling fix, and do not re-investigate TUI direction: resolved as a post-wrap f90
measurement artifact (true: 7=LEFT, 9=RIGHT; the TUI agrees). 5-quirks is a non-goal.

**Watch:** run 18, each ground truth once: evidence.sh, verify.sh, m1–m7 exit 0; m8
exit 1 solely on the version lines (open item — no new increment). The TUI key area
consumed six sessions and is now closed; the score leg (rows 0-1 never lit in the M6
session) is the only unproven GOAL #1 claim left. LESSONS.md line 33 still calls the
direction an OPEN MVP defect — stale; the playbook should refresh it (DIRECTION
outranks it meanwhile).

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
- (2026-12-11, run 18) The TUI key area is CLOSED: the held '7' direction item
  went green test-only (increment c7e82e4, QA-PASS, archived) — the "defect"
  was a post-wrap f90 sample; true directions 7=LEFT, 9=RIGHT, TUI agrees.
  The held-key scheduling fix and '7'/'9' mapping are landed and QA-verified:
  do not reopen them. The last open MVP defect is the score item (first
  unchecked); order: score -> [ux] M6 re-check -> docs -> M7. LESSONS.md line
  33 ("OPEN MVP defect ... held '7' drives LEFT") is stale — DIRECTION
  outranks it; the playbook should refresh it. Dropped the run 17 ruling: its
  direction-defect content and "first unchecked item owns direction" are
  discharged by this run's green increment.
