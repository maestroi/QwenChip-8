# DIRECTION.md — qwenchip-8

**Focus:** MVP is met headless (evidence + m1–m7 all green this run); the one
remaining MVP item is the first unchecked: `- [ ] [ux] re-check` — re-run the M6
TUI play session over a pty after the key fixes (7/9 move the paddle matching
headless ground truth, held key smooth, ball/bricks animate, Esc restores).
Proof: `python3 tests/test_tui_paddle_keys.py && python3
tests/test_tui_hold_key.py && grep -q '^- \[ux\] M6 TUI re-check' NOTES.md`.
Then the --help/tui.rs docs item, then M7 (sharpen m7.sh so it proves play
starts, not just that input changes the frame).

**Parked:** M7 and everything in Phase 5 (CI, fresh-clone ux items, M8) stay
after the MVP. m8.sh's version-lines failure is covered by the open M8 item —
do not pull it forward or duplicate it. Do not reopen the landed '7'/'9'
mapping or held-key scheduling, and do not re-investigate TUI direction or the
score: both closed (7=LEFT, 9=RIGHT; the ROM draws no score). 5-quirks is a
non-goal.

**Watch:** run 19 ground truth once each: evidence.sh, m1–m7 PASS; m8 fails
solely on the version lines (open M8 item — no new increment). No repeated
failure pattern: the six-session TUI key area and the score ruling are both
closed; nothing is being polished over an open root cause. The only standing
weaknesses are the known ones (m7.sh input-leg, [ux] marker-greps), each
already owned by an open item or a ruling.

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
- The lead does not self-mark increments — sessions close items via the
  green/QA flow.
- (2026-12-11, run 14) Invocation form is part of a check — bare
  `scripts/evidence.sh` exits 126 (not executable) and bare `verify.sh` exits
  127; run `sh scripts/evidence.sh` and `./verify.sh` exactly as CHECKS.md
  names them; invocation failures are harness artifacts, never product
  failures (same family as the SIGPIPE ruling).
- (2026-12-11, run 18) The TUI key area is CLOSED: the held '7' direction item
  went green test-only (increment c7e82e4, QA-PASS, archived) — the "defect"
  was a post-wrap f90 sample; true directions 7=LEFT, 9=RIGHT, TUI agrees.
  The held-key scheduling fix and '7'/'9' mapping are landed and QA-verified:
  do not reopen them. LESSONS.md line 33 ("OPEN MVP defect ... held '7' drives
  LEFT") is stale — DIRECTION outranks it; the playbook should refresh it.
- (2026-12-11, run 19) GOAL #1's "score changes" clause is settled: GOAL.md is
  not editable, and the QA-PASSed no-score ruling (ROM byte-identical to the
  chip8Archive reference, no digit sprites, rows 0-1 max 4 lit px = ball trail,
  pinned by tests/test_br8kout_score_ruling.py and ACCEPTANCE M6) is the final
  word — no further reconciliation work; PLAN's MVP wording now drops it.
  Ground truth re-run once each: evidence.sh + m1–m7 PASS, m8 fails solely on
  the version lines (open M8 item — no new increment, confirming run 18).
  Order for the MVP remainder: [ux] M6 re-check -> docs polish -> M7.
