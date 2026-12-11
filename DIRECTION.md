# DIRECTION.md — qwenchip-8

**Focus:** the ONE unchecked `fix:` item — the consolidated `--help`/tui.rs
paddle-docs item (first unchecked item in PLAN.md; M1–M8 and T1 are all closed
and every ground-truth check ran green in run 28). Prove it with `cargo build
-p chip8-cli && python3 tests/test_paddle_docs.py` exiting 0, assertions RED
against the pre-change tree FIRST, asserting the EXACT --tui line content (both
keys '7'/'9' and their directions), never a substring that can pass on
pre-change code.

**Parked:** the [devops] CI item, the three [ux] clone items and the final
regression (post-MVP polish — do not queue ahead of the docs fix); do not retry
the blocked `- [!]` part-1a assertion shape as-is (the consolidated item
subsumes it); 5-quirks is a non-goal; add no new fix/re-verify/[ux] items while
unchecked ones of those kinds exist (the docs fix is the one).

**Watch:** 8+ attempts on the docs item were rejected on TDD ("tests pass on
the code from before this change") — the defect is the assertion SHAPE, not
the stale binary (fixed and QA-PASSed); harness: read exit codes via
redirection, never through a pipe. tui-pty raw bytes remain WEAK as frontend
proof (run 26 ruling); t1-screen (tmux capture vs headless reference) is the
frontend ground truth — it PASSED in run 27 and re-verified green in run 28,
where all 11 checks (evidence.sh, verify.sh, m1–m8.sh, t1-screen.sh) ran once
each, all exit 0.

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
- (2026-12-11, run 24; m8 clause consumed) ACCEPTANCE M7's "craft sits low and
  shoots upward while bullets descend" is ruled out — contradicted by the
  unmodified CC0 ROM (two QA-PASSed [ux] M7 reports: craft y=7..11, bullets
  horizontal/left, no player-fire code, 2-frame XOR blink ROM-faithful);
  ACCEPTANCE.md M7 is rewritten to the ROM's real behaviour — do not
  re-litigate.
- (2026-12-11, run 27) T1 is CLOSED: both PLAN increments are green + QA-PASS
  and the ticket check `sh scripts/checks/t1-screen.sh && cargo test -p
  chip8-cli --test tui_pty` ran exit 0 this run, so TICKETS T1 is marked
  `- [x]`; M8 is verified closed by its full check (verify.sh + m8.sh + the
  three version greps, all exit 0) — do not reopen either. The run-20/26
  ruling is dropped as no longer applying: its "do not reopen M6" clause was
  superseded by T1, whose resolution now PROVES M6's SSH claim (t1-screen
  passes), and its m8 version-leg ownership clause is consumed (M8 closed);
  its factual content (the old m8 check was unsatisfiable as written; the
  corrected per-file check) is preserved verbatim in PLAN.md's `- [x]` M8 item
  and CHECKS.md runs 20–25.
