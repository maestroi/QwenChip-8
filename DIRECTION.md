# DIRECTION.md — qwenchip-8

**Focus:** M5 — first close the expanded doc fix (ACCEPTANCE.md line 6 AND the
M6 line, both A/D -> hex keys 7/9, check asserts no "A and D" remains), then
create `keys.txt` (press+release on 7/9) and make `sh scripts/checks/m5.sh`
prove the bottom-row paddle region changes under `--input keys.txt`. Then M6:
m6.sh must compare successive headless frames itself, not delegate to m5.sh.

**Parked:** M7 playability beyond its input leg; M8 conformance (version
lines), CI, the relocated generic [ux] clone-polish items (Phase 5); 5-quirks
(non-goal); conditional `fix:` items stay shut until their milestone's check
is actually failing or weak.

**Watch:** m5/m6/m8 exit 1 on missing fixtures (keys.txt, version lines), not
broken code — each failure has an equivalent unchecked item, so no new
increments. Do not read m7's PASS as playability proof; m6.sh delegates to
m5.sh. The old "input may not reach the core" scare is resolved (qa-fix):
scripted press+release on reacting keys 7/9 changes frames at matched counts.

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
- (2026-12-11, run 8) Ground truth re-run once each: verify/evidence/m1/m2/m3/m7
  exit 0; m5/m6 exit 1 (keys.txt missing), m8 exit 1 (version lines missing) —
  every failure has an equivalent unchecked item, so no new increments; next
  work is the ACCEPTANCE.md doc fix, then M5. The doc-fix item was expanded to
  cover ACCEPTANCE.md line 6 as well as the M6 line (QA recorded the line-6
  "A and D (per LICENSES.md)" contradiction and the old grep could not catch
  it), and the M5 item's stale "input may not reach the core" note was marked
  resolved per the qa-fix session.
