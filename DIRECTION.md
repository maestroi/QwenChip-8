# DIRECTION.md — qwenchip-8

**Focus:** the ONE urgent ticket T2 (filed this run; ABOVE all other unchecked
work): the TUI key map must become the exact COSMAC VIP layout so a person
plays Br8kout with A/D and Danm8ku with WASD, and every doc must name
keyboard keys instead of hex codes. Proof in order: `sh scripts/checks/t2-keys.sh`
exits 1 RED on today's tree (reproduce increment), then `sh scripts/checks/t2-keys.sh
&& cargo test -p chip8-cli --test tui_key_map && python3 tests/test_tui_paddle_keys.py
&& python3 tests/test_tui_hold_key.py` exit 0 (fix increment), then `python3
-m unittest tests.test_paddle_docs` exit 0 (docs increment). The t2-keys.sh
reference is the headless hex-7/9 hold run — never the TUI's own bytes.

**Parked:** the [devops] CI item, the three [ux] clone items and the final
regression (post-MVP polish — must not queue ahead of T2); the deleted
consolidated docs item is NOT revived (its work is T2 increment 3); do not
retry the blocked `- [!]` part-1a assertion shape as-is; 5-quirks is a
non-goal.

**Watch:** the key map has been reworked three times (hex paddle keys 7/9 ->
digit '5'/'8' arms -> T2's full VIP map) and each rework left the docs naming
the OLD keys — that doc lag is exactly what the user hit. T2's increments must
land map + tests + docs together; after them no doc may name hex paddle keys
again. All 11 ground-truth checks ran green once each this run (run 29), so
T2 is the only open work.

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
- (2026-12-11, run 29) T2 (user ticket, urgent) supersedes the key-map state:
  the run-18 "do not reopen the '7'/'9' mapping" clause is dropped — its facts
  stand (7=LEFT, 9=RIGHT, a held key stays down until 8 frames after the last
  press, the headless hex ground truth and m5/m6/m7 are unchanged). The map is
  now exactly COSMAC VIP (1234 -> 1/2/3/C, QWER -> 4/5/6/D, ASDF -> 7/8/9/E,
  ZXCV -> A/0/B/F, both cases, no digit keys, no aliases); ACCEPTANCE M6/M7,
  roms/LICENSES.md, --help and the tui.rs doc must name keyboard keys (A/D,
  WASD); the CHECKS.md paddle-docs and tui-key-map bullets pin the OLD
  mapping and are rewritten by T2's increments. README.md does not exist — T2
  increment 3 creates it. The former consolidated docs `fix:` item is deleted
  from PLAN.md as superseded (its assertion-shape lessons carry into T2
  increment 3).
