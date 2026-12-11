# DIRECTION.md — qwenchip-8

**Focus:** the MVP's last leg — the first unchecked PLAN item, "[ux] Tester
plays Br8kout in the real TUI over SSH". The tester runs `chip8-cli --tui
roms/br8kout.ch8` (pty/SSH-style run is fine), plays with hex keys 7/9, breaks
a brick, sees the score, presses Esc, and appends the real observed output to
NOTES.md as a bullet starting "- [ux] M6 TUI-over-SSH report". Proof command:
`grep -q '^- \[ux\] M6 TUI-over-SSH report' NOTES.md && grep -A25
'^- \[ux\] M6 TUI-over-SSH report' NOTES.md | grep -q 'Esc'`. Then M7.

**Parked:** M8 + all of Phase 5 (m8 exits 1 solely on the missing root version
line — the equivalent unchecked M8 item names it; stays after the MVP);
5-quirks (non-goal); conditional `fix:` items stay shut until their
milestone's check is actually failing or weak; M7 playability sharpening is the
M7 item's own scope, not separate work.

**Watch:** Run 11 ground truth: evidence.sh, verify.sh and m1–m7 all exit 0;
m8 exits 1 on the known one-line version fix — no new increment (equivalent
unchecked item exists). Contradiction caught and ruled: the [ux] items' old
`test -s reports/*.md` checks were unreachable (the [ux] role may only write
NOTES.md/PLAN.md — proven by the failed M1–M4 ux attempt); all three rewritten
to NOTES.md marker greps. Do not read m7's PASS as playability proof — it
proves input reaches the core, not that play starts.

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
- M2's conditional fix item is closed ([x], commit 015a5fb — the audit proved
  its check strong: 0-px ratchet, byte-identical upstream refs, discriminative
  probes); do not reopen it.
- Per-check evidence artifacts keep check-prefixed naming with `.ppm`/`.txt`
  extensions (e.g. `m2-chip-8-logo.ppm`): `.ppm` is the project's only image
  format (CLI writes P6, no external crates) and GOAL.md itself names
  `frame.ppm` — no rename increment; the generic `.png` evidence convention
  yields to GOAL. Dropped the stale-`*.rlib` ruling: the pre-bootstrap
  artifacts are gone and `/target/` stays ignored via .gitignore.
- (2026-12-11, run 10) Ground truth re-run once each: evidence.sh, verify.sh
  and m1–m7 all exit 0; m8 exits 1 (root Cargo.toml has no version line).
  Decisions: m6.sh passes end-to-end now (keys.txt landed with M5) — the M6
  item stays unchecked until a session re-runs the check and closes it via the
  green/QA flow; the lead does not self-mark increments. The stale
  "- [ ] fix: M5 check weak / isolate the paddle region" item was deleted —
  m5.sh already diffs the bottom 6 rows only (36 bytes, row 30 x30-35 ->
  x38-43, QA-verified), so its condition was met. m8's single failure has an
  equivalent unchecked M8 item naming the version lines — no new increment;
  M8 stays after the MVP per the first ruling. Dropped the run-9 bullet (its
  m5/m6-fail status and doc-fix decisions are stale) and the M5 keys.txt
  ruling (keys.txt exists and QA-verified). Next work: M6 close, then the [ux]
  M6 leg, then M7. (Run 11: M6 close has since happened via the green/QA flow.)
- (2026-12-11, run 11) The [ux] role cannot create `reports/` (may only write
  NOTES.md/PLAN.md — proven by the failed M1–M4 ux attempt), so the three
  `test -s reports/*.md` checks were unreachable: the M6/M7/Final-regression
  [ux] items now grep NOTES.md marker bullets instead (marker existence is a
  weak check — QA reviewing the pasted output is the strengthener, noted in
  CHECKS.md). The Phase-5 clone-based checks now bootstrap the clone + build
  when /tmp/opencode/ux-clone is missing. Run 11 ground truth unchanged from
  run 10 (m1–m7/evidence/verify exit 0, m8 exit 1 on the version lines, no new
  increment). Next work: the M6 [ux] leg, then M7.
