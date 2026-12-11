# DIRECTION.md — qwenchip-8

**Focus:** M7 [ux] item (first unchecked): a tester plays Danm8ku in the real
TUI over a pty (title visible, key press starts play, craft moves/fires, Esc
restores the terminal) and appends the real output to NOTES.md as
"- [ux] M7 TUI report"; proof: that item's grep check exits 0 with QA
reviewing the pasted content (marker alone is weak — see CHECKS.md). The prior
m7.sh-sharpening focus is CONSUMED: run 23 measured m7.sh PASS on the strong
legs (title band 5 px vs reference, craft moves x2->8, bullets fire; increment
c743078, QA-PASS). Next after the ux report: M8 (the only failing check —
root version line + m8.sh version leg), then the docs fix (moved below M8).

**Parked:** CI, the Phase-5 [ux] clone items, and the consolidated
`--help`/tui.rs docs fix (now ONE unchecked item BELOW M8) stay parked; the
M7-conditional "ux report found a defect" fix waits for the report. Do not
retry the blocked part-1a assertion shape as-is. 5-quirks is a non-goal; the
TUI key area, held-key scheduling and the no-score ruling are closed.

**Watch:** The docs area drew 8+ identical TDD rejections ("new tests PASS on
pre-change code") plus two context-overflow ABORTs; the stale-binary cause is
fixed and QA-PASSed, so the rejection is the assertion shape — the consolidated
item demands exact-line assertions verified RED on a pre-change checkout, kept
small. New this run: piping a check script into head/tail masks its exit code
(hit on m8: `| tail` reported 0 while the script exits 1) — read exit codes by
redirection, never through a pipe.

**Rulings:**
- `5-quirks.ch8` is excluded (GOAL non-goal): choose quirks defaults that make
  the games in `roms/` play, document them, do not chase the quirks ROM.
- M2/M3 references are the upstream suite's own documented screens
  (`pictures/*.png` + README, URLs verified, stored under `scripts/checks/refs/`);
  never record a golden from our own output until it matches those references —
  ratchet the mismatch first, lower it as fixes land.
- Evidence naming: follows GOAL.md (`frame.ppm` + `evidence.txt` in
  `.git/openloop-evidence/`); GOAL outranks LESSONS' per-check naming — per-check
  naming applies when a check produces multiple artifacts, and those keep
  check-prefixed naming with `.ppm`/`.txt` extensions (e.g. `m2-chip-8-logo.ppm`):
  `.ppm` is the project's only image format (CLI writes P6, no external crates)
  and GOAL.md itself names `frame.ppm` — no rename increment; the generic `.png`
  evidence convention yields to GOAL. The stale-`*.rlib` ruling is dropped: the
  pre-bootstrap artifacts are gone and `/target/` stays ignored via .gitignore.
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
  (Run 19's order directive for the MVP remainder is consumed — superseded by
  run 22.)
- (2026-12-11, run 20) MVP (M6) is CLOSED: the [ux] M6 re-check went green +
  QA-PASS (commit 434dc84, archived) — do not reopen M6. Also settled: the old
  M8 check was unsatisfiable as written — `grep -c` on multiple files emits
  per-file counts, so `| grep -q 3` never matches even after the version line
  is added (verified by simulation; re-confirmed run 22), and `! grep -rn
  unsafe` fails on doc comments that say "no unsafe" — PLAN's M8 item carries
  the corrected check. (Run 20's "docs fix -> M7 -> M8/CI/Phase-5" order
  directive is superseded by run 22.)
- (2026-12-11, run 23) Run-22 rulings re-confirmed, one amended: ground truth
  run once each — evidence.sh, ./verify.sh, m1–m7 PASS; m8 exits 1 solely on
  the version leg, owned by the open M8 item (no new increment). The
  consolidated `--help`/tui.rs docs item remains the ONE docs fix (subsumes the
  two blocked `- [!]` part-1a items and parts 1b/2/tui.rs-doc legs; exact-line
  assertions verified RED on a pre-change checkout) but its placement moves
  from "below M7" to BELOW M8: m8 is the only failing ground-truth check and a
  small concrete fix, so it goes ahead of repeatedly-rejected docs polish.
  (This bullet supersedes the run-22 bullet's placement directive; its other
  content lives on in the PLAN item itself.)
