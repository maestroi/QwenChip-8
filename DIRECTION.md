# DIRECTION.md — qwenchip-8

**Focus:** the MVP's last blocking defect: TUI key handling. The first two
unchecked items map typed '7'/'9' to CHIP-8 keys 0x7/0x9 and fix held-key
release scheduling in chip8-cli/src/tui.rs; proof commands
`python3 tests/test_tui_paddle_keys.py && python3 tests/test_tui_hold_key.py`
(both exit 0), then the [ux] re-check item. Until they land, a player
following roms/LICENSES.md cannot move the paddle in the TUI at all — GOAL
success item 1 is unmet in the real frontend even though every headless check
is green.

**Parked:** M7 Danm8ku and all of Phase 5 (M8 version line, CI, clone polish)
stay after the MVP; m8.sh's single failure (missing root `version` line) has
an equivalent unchecked Phase-5 item naming it — do not pull it forward and do
not add a duplicate. 5-quirks is a non-goal. Conditional `fix:` items stay
shut until their milestone's check is actually failing or weak.

**Watch:** All headless ground truth green while the real frontend is broken —
every repeat failure is in tui.rs key handling (7/9 unmapped, held keys toggle
off every 8 frames, TUI key-7 direction opposite to headless): a frontend gap,
not a core gap, so do not touch the CPU for it. Second pattern: score rendering
never observed (rows 0-1 empty all session) and no automated check covers
brick-vanish/score — the new score fix item must decide whether ACCEPTANCE M6's
score clause is achievable before anyone polishes M6 claims.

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
