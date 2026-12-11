# DIRECTION.md — qwenchip-8

**Focus:** close the first unchecked item — `fix: the --help paddle assertion
exists, red-first, and is wired into tests/test_paddle_docs.py`: extend the
test with a mandatory subprocess `cargo build -p chip8-cli` (never trust the
checked-in binary), assert the fresh `--help` --tui line contains "paddle",
paste the RED on the current tree first, then fix the USAGE constant in
chip8-cli/src/main.rs so red and fix land together; proof:
`cargo build -p chip8-cli && python3 tests/test_paddle_docs.py` exits 0. The
red-first path is unblocked: working tree clean, the test has no --help
assertion yet, USAGE says no "paddle" (run 21 verified). Then M7: sharpen
`sh scripts/checks/m7.sh` so it proves play actually starts (craft moves /
fires), not just that input changes the frame. MVP (M6) is CLOSED — do not
reopen it.

**Parked:** M8/CI/Phase-5 [ux] items stay after M7. The m8 version-lines
failure (root Cargo.toml has no `version = "0.1.0"`; m8.sh reports
"version lines missing") is owned by the open M8 item, which names both the
root version line and the m8.sh version-leg fix — do not add a duplicate fix
item or pull it forward. TUI '7'/'9' mapping, held-key scheduling, direction
and the no-score ruling are closed; 5-quirks is a non-goal.

**Watch:** run 21, each check once: evidence.sh/verify.sh/m1–m7 all PASS; m8
fails solely on the version lines (owned). The run-20 log pattern — 8 failed
attempts on the --help docs items, all "the new test passes on pre-change
code" — had the stale checked-in binary as its cause; that prerequisite is
closed + QA-PASSed, so if the next attempt is TDD-rejected again, suspect the
harness reading a stale binary and enforce the subprocess build.

**Rulings:**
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
- (2026-12-11, run 20) MVP (M6) is CLOSED: the [ux] M6 re-check went green +
  QA-PASS (commit 434dc84, archived) and this run's ground truth (each run
  once) was evidence.sh + ./verify.sh + m1–m7 all PASS, m8 failing solely on
  the version lines (owned by the open M8 item). All remaining PLAN work is
  post-MVP; order per run 19: docs fix -> M7 -> M8/CI/Phase-5. Ruling 1
  (MVP-is-M6 boundary) retired as consumed by this state. Also settled: the
  old M8 check was unsatisfiable as written — `grep -c` on multiple files
  emits per-file counts, so `| grep -q 3` never matches even after the version
  line is added (verified by simulation), and `! grep -rn unsafe` fails on doc
  comments that say "no unsafe" — PLAN's M8 item now carries a corrected check
  and names the m8.sh version-leg fix (add the root version line; Cargo
  accepts a top-level `version` key in a virtual manifest, build verified).
