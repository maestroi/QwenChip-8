# DIRECTION.md — qwenchip-8

**Focus:** M8 (first unchecked item; the ONLY failing ground-truth check, runs 20–25) —
add `version = "0.1.0"` to the root Cargo.toml and fix m8.sh's version leg (the multi-file
`grep -c '^version' ... | grep -q 3` shape is unsatisfiable — check each file's line
individually); proof: `./verify.sh && sh scripts/checks/m8.sh && grep -q '^version = "0.1.0"'
Cargo.toml && grep -q '^version = "0.1.0"' chip8-core/Cargo.toml && grep -q '^version =
"0.1.0"' chip8-cli/Cargo.toml` exits 0 (run 25 verified core/cli already carry the line,
root has none, and the tree is clean — land the increment fresh, nothing partial exists).

**Parked:** the consolidated `--help`/tui.rs docs fix (the ONE unchecked `fix:` item, below
M8 — no other fix/re-verify/ux item may be added while it is open), the [devops]/[ux] clone
items and the final regression stay parked until M8 closes; do not retry the blocked
part-1a assertion shape as-is; 5-quirks is a non-goal and the M6 no-score ruling, the M7
wording ruling, the TUI key area and held-key scheduling are closed.

**Watch:** m8's version leg has been the sole failing check for runs 20–25 while other
increments went green — small, owned, do it first, nothing queues ahead; run 24's M8
attempt died mid-run (leftovers discarded) so do not assume any of its work exists.
Harness: read exit codes via redirection, never through a pipe.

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
- (2026-12-11, run 20) MVP (M6) is CLOSED: the [ux] M6 re-check went green +
  QA-PASS (commit 434dc84, archived) — do not reopen M6. Also settled: the old
  M8 check was unsatisfiable as written — `grep -c` on multiple files emits
  per-file counts, so `| grep -q 3` never matches even after the version line
  is added (verified by simulation; re-confirmed run 22), and `! grep -rn
  unsafe` fails on doc comments that say "no unsafe" — PLAN's M8 item carries
  the corrected check.
- (2026-12-11, run 24) The m8 version-leg failure is owned by the open M8 item
  (no new increment); run 23's placement directive is CONSUMED — the docs fix
  item sits below M8 in PLAN.md as written, and the consolidated docs item
  remains the ONE docs fix (subsumes the blocked `- [!]` part-1a items). New:
  ACCEPTANCE M7's "craft sits low and shoots upward while bullets descend" is
  ruled out — contradicted by the unmodified CC0 ROM (two QA-PASSed [ux] M7
  reports: craft y=7..11, bullets horizontal/left, no player-fire code, 2-frame
  XOR blink ROM-faithful); ACCEPTANCE.md M7 is rewritten to the ROM's real
  behaviour — do not re-litigate.
