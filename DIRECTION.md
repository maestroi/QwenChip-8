# DIRECTION.md — qwenchip-8

**Focus:** M5 then M6 — the MVP. Create `keys.txt` (press AND release on hex
keys 7/9, matched frame counts), then `sh scripts/checks/m5.sh` must exit 0
(bottom-6-row paddle region differs under scripted input). Then M6:
`sh scripts/checks/m6.sh` must exit 0 end to end (it runs m5.sh, then requires
frames 30/60/90 all to differ — the alive leg). Paste real output into NOTES.md.

**Parked:** M7 playability beyond its input leg; M8 conformance (version
lines); CI; all [ux] clone-polish items (re-check, all-ROMs, tui-pty, final
regression); 5-quirks (non-goal); conditional `fix:` items stay shut until
their milestone's check is actually failing or weak.

**Watch:** m5/m6 exit 1 on the missing keys.txt fixture and m8 on the missing
root version line — not broken code; each has an equivalent unchecked item
(M5/M6/M8), so no new increments. Do not read m7's PASS as playability proof —
it proves input reaches the core, not that play starts. Pipe-capped runs can
mask exit codes; the printed failure lines plus script exit paths already
settle m5/m6/m8 — do not re-run them to chase codes.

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
- M5's `keys.txt` must use hex keys 7/9 (ux probe: only 7/9 move the paddle,
  a/d byte-identical to no-input) after the doc fix rewrites the A/D claims;
  the two generic [ux] clone-polish items moved from Phase 2 to Phase 5 so they
  cannot queue ahead of MVP work.
- Per-check evidence artifacts keep check-prefixed naming with `.ppm`/`.txt`
  extensions (e.g. `m2-chip-8-logo.ppm`): `.ppm` is the project's only image
  format (CLI writes P6, no external crates) and GOAL.md itself names
  `frame.ppm` — no rename increment; the generic `.png` evidence convention
  yields to GOAL. Dropped the stale-`*.rlib` ruling: the pre-bootstrap
  artifacts are gone and `/target/` stays ignored via .gitignore.
- (2026-12-11, run 9) Ground truth re-run once each: evidence.sh, verify.sh,
  m1/m2/m3/m4/m7 exit 0; m5/m6 exit 1 (keys.txt missing) and m8 exit 1 (root
  Cargo.toml has no version line) — every failure has an equivalent unchecked
  item, so no new increments; next work is M5, then M6 (MVP). Decisions this
  run: the stale "paddle A/D" text in PLAN.md (Phase 1 header, M6 [ux] item)
  now says hex keys 7/9; the M6 item's stale claim corrected (m6.sh does
  compare f30/f60/f90 itself — its only blocker is keys.txt via m5.sh); the
  [ux] paddle re-check moved from Phase 2 to Phase 5 (docs already QA-verified,
  must not queue ahead of MVP); the [ux] report file-existence checks ruled
  acceptable as-is (QA reproduces every report's claims and CHECKS.md already
  flags them weak; m6.sh/m7.sh strengthen their own milestones) — no extra
  increments; the run-8 bullet above was dropped (its doc-fix work is done).
