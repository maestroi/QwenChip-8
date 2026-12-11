# DIRECTION.md — qwenchip-8

**Focus:** TUI paddle keys — the MVP's last blocking defect. First unchecked
item: make the '7' response durable/reproducible (`python3
tests/test_tui_paddle_keys.py` exits 0, with the stability control and a
negative control — RED in a /tmp clone with the `b'7'` arm removed), then the
'9' mapping and the held-key release fix (`python3 tests/test_tui_hold_key.py`
exits 0), then the [ux] re-check; GOAL success item 1 is unmet in the real
frontend until then, although every headless check is green.

**Parked:** M7 Danm8ku and all of Phase 5 stay after the MVP; m8.sh's single
failure (missing root `version` line, run 14 again) already has an equivalent
unchecked Phase-5 item — do not pull it forward, do not duplicate it.
5-quirks is a non-goal. Conditional `fix:` items stay shut until their
milestone's check is actually failing or weak. No wiring increment is owed:
the ROMs run end to end headless and the TUI draws and exits cleanly.

**Watch:** run 14, each ground truth once: evidence.sh, verify.sh, m1–m7 exit
0; m8 exit 1 solely on the version lines (open item exists). Pattern unchanged:
all headless ground truth green while TUI key handling is the open defect, and
three earlier pty attempts were rejected as trivially green — require
deterministic red-green unit tests plus negative controls before trusting any
pty test. PLAN.md needed no change this run.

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
- A check run under a `head`/pipe cap can report a spurious cargo exit 101
  (SIGPIPE truncating verbose output); pipe-induced failures are harness
  artifacts — confirm with redirection before planning a fix.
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
  when /tmp/opencode/ux-clone is missing. Run 11 ground truth unchanged from
  run 10 (m1–m7/evidence/verify exit 0, m8 exit 1 on the version lines, no new
  increment). Next work: the M6 [ux] leg, then M7.
- (2026-12-11, run 12) Ground truth re-run once each: evidence.sh, verify.sh
  and m1–m7 all exit 0; m8 exits 1 solely on the missing root Cargo.toml
  version line — equivalent unchecked Phase-5 item exists, no new increment.
  Carried from run 10: the lead does not self-mark increments — sessions close
  items via the green/QA flow. Settled this run: the generic "- [ ] fix: M6
  closed but the ux report found a real defect" item was deleted as a
  duplicate (its key defects are already the two specific fix items atop the
  queue) and replaced by a specific score item, because GOAL #1's "score
  changes" was never observed ("CANNOT TELL" in the ux report) and no
  automated check covers it; that item decides whether br8kout draws score
  and either fixes the rendering or edits ACCEPTANCE M6 — do not chase
  pixel-exact score proof beyond its ruling. The TUI key fixes are ruled
  MVP-blocking: they sit above M7 and all Phase-5 work.
- (2026-12-11, run 14) Ground truth re-run once each: evidence.sh, verify.sh,
  m1–m7 exit 0; m8 exits 1 solely on the version lines — equivalent item
  exists, no new increment, PLAN.md unchanged (dependency order still holds).
  Settled: dropped the M2 "do not reopen" ruling — its fix item is archived in
  PLAN-archive.md and no longer referenced in PLAN.md (no referent left;
  CHECKS.md already documents the audit that closed it). Settled: invocation
  form is part of a check — bare `scripts/evidence.sh` exits 126 (not
  executable) and bare `verify.sh` exits 127; run `sh scripts/evidence.sh` and
  `./verify.sh` exactly as CHECKS.md names them; invocation failures are
  harness artifacts, never product failures (same family as the SIGPIPE
  ruling). Next work: the durability '7' item, then '9', then held-key
  release.
