# DIRECTION.md — qwenchip-8

**Focus:** M6 — the MVP's headless leg. keys.txt landed with M5, so
`sh scripts/checks/m6.sh` exits 0 today (frames 30/60/90 all differ, "Br8kout
is alive headless"). Re-run it once, paste the real output into NOTES.md, and
close the M6 item via the normal green/QA flow; then the [ux] TUI-over-SSH leg
(check: `test -s reports/ux-after-m6.md`).

**Parked:** M8 (m8.sh exits 1 solely on the missing root version line — the
equivalent unchecked M8 item already names it; it stays after the MVP); M7
playability sharpening beyond its input leg; CI; all [ux] clone-polish items
(re-check, all-ROMs, tui-pty, final regression); 5-quirks (non-goal);
conditional `fix:` items stay shut until their milestone's check is actually
failing or weak.

**Watch:** Many increments green while m8 fails on a one-line version fix —
benign: the equivalent unchecked item exists, do not queue it ahead of MVP
work. Do not read m7's PASS as playability proof — it proves input reaches the
core, not that play starts. This run removed a stale conditional fix item
whose condition (isolate the paddle region) was already met by m5.sh.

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
  M6 leg, then M7.
