# PLAN.md — qwenchip-8 (CHIP-8 emulator in Rust)

How this plan is worked: pick the first unchecked `- [ ]` item and stay on it
until its `(check: ...)` command passes for real — a session works on one item
until the check passes, and it may take several sessions. Never slice an item
into internal steps: the item closes only when its check command, run exactly
as written, exits 0 with real output pasted into NOTES.md. `evidence.min`
ratchets up only, never down. `- [ ] fix:` items are conditional: open one only
for a single failing or weak check *after* the milestone it belongs to closed.

## Phase 0 — Walking skeleton (thinnest path through every module)

The goal of this phase is that the product runs end to end early, with every
module in ARCHITECTURE.md present and minimally alive, from input to what the
user sees:

- Root `Cargo.toml` (members `chip8-core`, `chip8-cli`, resolver 2, edition
  2021, zero deps) and `.gitignore` gains `/target/` (TOOLS.md gotcha).
- `chip8-core/src/cpu.rs`: `Cpu::new/step/tick/framebuffer/set_key/beep` with
  the *smallest* opcode subset that can put pixels on screen (at least: 00E0
  clear, DXYN draw, and a couple of basic ops); `chip8-core/src/quirks.rs`:
  the `Quirks` struct and `game_defaults()` with stub values. No I/O, no
  unsafe, std-only.
- `chip8-cli/src/main.rs`: args `--frames N --screenshot out.ppm [--input
  keys.txt] ROM` and `--tui`; `render.rs`: `write_ppm`; `input.rs`:
  `parse_key_script` fixing the keys.txt format (frame number + key
  press/release) and `run_headless`; `tui.rs`: half-block render of the same
  framebuffer, raw mode, Esc restores the terminal.
- `scripts/evidence.sh` is created *now*, minimally, per GOAL.md ("before any
  feature work"): it runs the CLI headless on a known ROM, saves
  `frame.ppm` + `evidence.txt` into `.git/openloop-evidence/`, and exits
  non-zero on failure. M4 later turns it into the full ratchet.


## Phase 0.5 — Early increments: measurement and pipeline

Progress must be measured, not claimed. Before milestone work begins, build the
checks that will grade each ACCEPTANCE.md milestone, so every session can run
the real command and see pass/fail.



## Phase 1 — MVP (what "really usable" means here)

MVP: real programs run in the intended frontend — Br8kout is played in the TUI
over SSH (paddle hex keys 7/9, ball bounces, bricks vanish, score rises, Esc
restores the terminal), proven headless without a person. The MVP is reached at M6; M1–M5
are the correctness and evidence work beneath it, M7 extends playability to
Danm8ku, and M8 plus polish/conformance harden the finished product. Later
phases deepen correctness milestone by milestone; exact conformance (verify.sh
PASS wording, unsafe-free, deps minimal, quirks documented, LICENSES complete,
evidence pasted) comes last, in M8.

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] fix: roms/LICENSES.md line 9 documents the br8kout paddle as "A and D",
  but the 2026-12-11 ux probe (.git/openloop-evidence/ux-clone-smoke/step5-
  allkeys-probe.txt) measured that only hex keys 7 and 9 move the paddle (hold
  7 -> paddle row 30 x58-63, hold 9 -> x2-7; a/d byte-identical to no-input).
  Rewrite roms/LICENSES.md line 9 to name the hex paddle keys 7 and 9 so TUI
  players and the M5 keys.txt use keys that actually react, and create
  tests/test_paddle_docs.py asserting roms/LICENSES.md documents "7 and 9" and
  not "paddle: A and D" — per NOTES 2026-12-11 the test must first be seen
  failing on the old line, then the doc edit makes it pass, both in this one
  increment so verify.sh stays green. (check: `python3 -m unittest
  tests.test_paddle_docs` exits 0 and `! grep -rn 'A and D' roms/LICENSES.md
  && grep -rn '7 and 9' roms/LICENSES.md`)
- [x] fix: ACCEPTANCE.md claims the br8kout paddle uses A/D in TWO places —
  line 6 ("paddle keys A and D (per LICENSES.md)") and M6 ("paddle moves with
  A/D") — while roms/LICENSES.md now documents the hex keys 7 and 9 (the ux
  probe measured that only 7/9 move the paddle; a/d byte-identical to
  no-input; QA noted the line-6 contradiction 2026-12-11). Rewrite BOTH lines
  to name the hex keys 7 and 9 (rest unchanged) and extend
  tests/test_paddle_docs.py to assert ACCEPTANCE.md contains no "A and D" and
  no "paddle moves with A/D" and names "7 and 9" — the new assertions must be
  seen failing on the old text before the edit, in the same increment.
  (check: `python3 -m unittest tests.test_paddle_docs` exits 0 and
  `! grep -rn 'A and D' ACCEPTANCE.md && ! grep -rn 'paddle moves with A/D'
  ACCEPTANCE.md && grep -rn '7 and 9' ACCEPTANCE.md`)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

- [x] M5 Br8kout headless proof: create `keys.txt` (frame number + key
  press/release per GOAL.md; use the hex paddle keys 7 and 9 — the 2026-12-11
  ux probe measured that only 7/9 move the paddle and A/D are byte-identical
  to no-input; the A/D doc fixes are done ([x] above; paddle-docs check
  passes) — keys.txt does not exist in the repo yet); title frame non-blank; with `--input
  keys.txt` the frame after scripted paddle input differs from the frame before
  it *in the paddle region* (bottom rows), not merely anywhere. (The earlier
  QA suspicion that --input might not reach the core is RESOLVED by the
  qa-fix session 2026-12-11: input works — matched-frame-count press+release
  on a reacting key changes the frame; the old probes used inert keys or bare
  holds. keys.txt must script press AND release on paddle keys 7/9, and m5.sh
  must isolate the bottom-row paddle region rather than diff anywhere.)
  (check: `sh scripts/checks/m5.sh`)
  (The earlier "- [ ] fix: M5 check weak / isolate the paddle region" item
  was removed 2026-12-11 run 10: its condition is already met — m5.sh diffs
  the bottom 6 rows only ("36 bytes changed in bottom 6 rows", paddle row 30
  moves x30-35 -> x38-43, QA-verified), so the check is not weak.)
- [x] M6 Br8kout alive headless (proxy for the human check): successive
  headless frames differ over time — the ball moves, the game is alive — on top
  of M5's paddle proof. (2026-12-11 run 10: `sh scripts/checks/m6.sh` exits 0
  end to end — "frames at 30, 60 and 90 all differ — Br8kout is alive
  headless / m6: PASS"; keys.txt landed with M5, so the m5.sh leg passes and
  the alive leg is measured. Session: re-run the check exactly, paste real
  output into NOTES.md, and close the item; do not self-mark it done.)
  (check: `sh scripts/checks/m6.sh`)
- [x] [ux] Tester plays Br8kout in the real TUI over SSH: `chip8-cli --tui
  roms/br8kout.ch8` shows bricks, paddle, ball, score; paddle moves with hex
  keys 7/9, ball bounces, hit bricks vanish and score rises; Esc exits cleanly and the
  terminal is restored. Findings appended to NOTES.md as a bullet starting
  "- [ux] M6 TUI-over-SSH report" quoting the real observed output. (The old
  `test -s reports/ux-after-m6.md` check was unreachable — the [ux] role may
  only write NOTES.md/PLAN.md, proven by the failed M1–M4 ux attempt; ruled
  2026-12-11 run 11. Content strength comes from QA reviewing the pasted
  output.) (check: `grep -q '^- \[ux\] M6 TUI-over-SSH report' NOTES.md &&
  grep -A25 '^- \[ux\] M6 TUI-over-SSH report' NOTES.md | grep -q 'Esc'`)
- [x] fix: TUI paddle key '7' is mapped in the frontend — deterministic leg.
  Diagnosis already in NOTES.md (2026-12-11 ux report: chip8-cli/src/tui.rs
  key_from_byte has no '7'/'9' arms — only `b'r' => Some(0x7)` — evidence
  .git/openloop-evidence/ux-m6-tui/probe2-key-experiments.txt); do NOT
  re-investigate. Write the unit test FIRST (#[cfg(test)] module in
  chip8-cli/src/tui.rs, or chip8-cli/tests/ following the beep_report.rs
  pattern if key_from_byte is reachable there) asserting key_from_byte(b'7')
  == Some(0x7) and key_from_byte(b'r') == Some(0x7); run it on the current
  tree and see it RED (b'7' unmapped -> None), then add the `b'7' =>
  Some(0x7)` arm in key_from_byte (keep the existing 'r' alias) and see it
  green. This deterministic red-then-green unit test is the guard against the
  rejection that killed attempts 1-3 (a new test passing on the pre-change
  code). (check: `cargo test -p chip8-cli` exits 0 and `./verify.sh` exits 0)
- [ ] fix: TUI paddle key '7' visibly moves the paddle — end-to-end leg. Write
  tests/test_tui_paddle_keys.py: a python3 pty harness (TERM set, 80x24,
  absolute-deadline idle drain — the two gotchas the ux report records) that
  builds and drives `chip8-cli --tui roms/br8kout.ch8`, decodes half-block
  frames into a 64x32 grid, and asserts TWO things: (a) a stability control —
  two consecutive no-key captures give the IDENTICAL lit row-30 span (a
  spuriously drifting span is exactly how the earlier trivially-green test
  passed on the pre-change code), and (b) after a '7' burst the row-30 span
  DIFFERS from the baseline — never assert "moves and comes back" or any form
  that holds when the key is inert. The increment above already maps '7', so
  prove the test is not trivially green before landing it: copy it into a
  /tmp clone with the `b'7'` arm temporarily removed, run it there and see it
  RED (by (a) the spans are stable, so with the arm removed the burst span
  equals the baseline and (b) fails), then restore and run it green on the
  repo. (check: `python3 tests/test_tui_paddle_keys.py` exits 0 and
  `./verify.sh` exits 0)
- [ ] fix: TUI paddle key '7' response is durable and reproducible — extend
  tests/test_tui_paddle_keys.py with three assertions: (a) the shifted row-30
  span persists >=1s after the burst ends (no snap-back to baseline), (b) a
  fresh second pty session reproduces the shift, (c) a 15-press burst shifts
  the span further than a single tap. Because the repo at this point already
  maps '7', prove the extension is not trivially green before landing it:
  copy the extended test into a /tmp clone with the `b'7'` arm temporarily
  removed, run it there and see it RED (the negative-control red attempt 1
  never produced), restore, then run it green on the repo. (check:
  `python3 tests/test_tui_paddle_keys.py` exits 0)
- [ ] fix: TUI paddle key '9' visibly moves the paddle the other way — extend
  tests/test_tui_paddle_keys.py with a '9'-burst assertion (row-30 span moves
  off the '7'-shifted position; headless ground truth: hold 9 -> paddle
  x2-7), seen RED on the previous increment's code ('9' still unmapped), then
  map '9' -> CHIP-8 key 0x9 in chip8-cli/src/tui.rs key_from_byte. (check:
  `python3 tests/test_tui_paddle_keys.py` exits 0)
- [ ] fix: `chip8-cli --help` and the tui.rs module doc comment name the keys
  the TUI actually accepts — extend tests/test_paddle_docs.py FIRST with an
  assertion that the --help output names the TUI paddle keys '7'/'9' (RED on
  the current --help), then update the USAGE text and the module doc comment
  in chip8-cli/src/tui.rs so a player following roms/LICENSES.md sees which
  keys work. (check: `python3 tests/test_paddle_docs.py` exits 0)
- [ ] fix: TUI held-key handling is jerky and contradicts headless — each
  stdin byte schedules its own release 8 frames later and a re-press never
  cancels the pending release, so a held/repeated key toggles off every 8
  frames (measured: single 'r' tap = two 4px steps then nothing; 'r' at 30Hz
  = 4 jerky steps in 1.5s with stalls; TUI key-7 moves the paddle LEFT while
  headless key-7 held moves it RIGHT x58-63). One focused change: in
  chip8-cli/src/tui.rs track per-key held state so re-pressing a key
  cancels/reschedules its pending release (a key stays down until its own
  release fires), then confirm the TUI paddle direction for key 7 matches
  the headless keys.txt direction. (check: `python3 tests/test_tui_hold_key.py`
  exits 0 — pty test sending key repeats at ~30Hz asserts the paddle moves
  monotonically >=8px within 1s in the same direction as `--input` key-7 held)
- [ ] [ux] re-check: after both key fixes land, re-run the M6 TUI play
  session over SSH (pty, harness like
  .git/openloop-evidence/ux-m6-tui/ux-m6-harness.py): documented '7'/'9' move
  the paddle (direction matching the headless ground truth), a held key moves
  it smoothly, ball/bricks still animate, Esc restores the terminal; append
  the real output to NOTES.md as a bullet starting "- [ux] M6 TUI re-check".
  (check: `python3 tests/test_tui_paddle_keys.py && python3
  tests/test_tui_hold_key.py && grep -q '^- \[ux\] M6 TUI re-check'
  NOTES.md`)
- [ ] fix: Br8kout "score changes" (GOAL success item 1 / ACCEPTANCE M6) has
  never been observed — the 2026-12-11 [ux] M6 report measured rows 0-1
  lit=0 for the whole TUI session and ruled "score rises CANNOT TELL"
  (evidence .git/openloop-evidence/ux-m6-tui/harness-report.txt), and no
  automated check mentions score (grep m5.sh/m6.sh). Decide what
  roms/br8kout.ch8 (199 B) actually draws — inspect its data against the
  chip8Archive reference for this ROM — then either make score digits
  appear (if the ROM draws them: a rendering/quirks defect) or record the
  ruling that the ROM has no visible score and edit ACCEPTANCE.md M6
  accordingly. (check: `sh scripts/checks/m6.sh` exits 0, and the
  increment's NOTES.md bullet pastes either a measured score-region pixel
  change after a scripted brick hit or the accepted ROM-data ruling —
  closed by QA-PASS)

## Phase 4 — Milestone M7: Danm8ku

- [ ] M7 Danm8ku headless proof (proxy for the human check): title frame
  non-blank and shows its title; a frame after a scripted key press differs
  from the title frame — play starts, craft moves and fires. (2026-12-11:
  `m7.sh` passes on the input-changes-frame leg alone — the post-start screen
  is a sparse bullet pattern, so craft movement/firing is NOT yet proven;
  M7 closes only when the check shows play actually starting, sharpening
  `m7.sh` if needed. The blank-frame core fix landed 2026-12-11 — see
  CHECKS.md danm8ku-title.) (check: `sh scripts/checks/m7.sh`)
- [ ] [ux] Tester plays Danm8ku in the real TUI over SSH: title visible, key
  press starts play, craft sits low and shoots upward while bullets descend.
  Findings appended to NOTES.md as a bullet starting "- [ux] M7 TUI report"
  (same NOTES.md ruling as the M6 [ux] item; QA reviews the content).
  (check: `grep -q '^- \[ux\] M7 TUI report' NOTES.md &&
  grep -A25 '^- \[ux\] M7 TUI report' NOTES.md | grep -q 'Esc'`)
- [ ] fix: M7 closed but the ux report found a real defect in Danm8ku play or
  rendering — fix that one defect and re-run the report. Only after M7 closes.

## Phase 5 — Milestone M8: polish and exact conformance (last)

- [ ] M8 Done: `./verify.sh` prints "PASS: format, build, tests, clippy,
  evidence ratchet" and exits 0; every ROM's source+licence recorded in
  `roms/LICENSES.md`; quirks defaults documented; no `unsafe` and no external
  emulation crates; version `0.1.0` recorded in all three `Cargo.tomls`
  (2026-12-11: `grep -c '^version'` gives 0 root / 1 core / 1 cli — the root
  virtual manifest has no version line, so the check's `grep -q 3` fails
  until one is added); NOTES.md contains pasted real evidence output per
  milestone. (check: `./verify.sh && ! grep -rn unsafe --include='*.rs'
  chip8-core chip8-cli && grep -c '^version' Cargo.toml chip8-core/Cargo.toml
  chip8-cli/Cargo.toml | grep -q 3`)
- [ ] [devops] CI pipeline, build from a fresh clone, versioning: CI config
  runs `./verify.sh` offline (zero deps), the workspace builds from a clean
  clone of committed state (nothing untracked required), `Cargo.lock`
  committed. (Versioning merged into M8 above: M8's check requires the three
  version lines, so setting them is M8 work, not a later CI item.) Moved here
  from Phase 0.5:
  devops polish is not in GOAL.md/ACCEPTANCE.md and must not queue ahead of the
  MVP. (check: `test -f .github/workflows/ci.yml && grep -l '^version'
  Cargo.toml chip8-core/Cargo.toml chip8-cli/Cargo.toml && rm -rf
  /tmp/opencode/fresh && git clone . /tmp/opencode/fresh && cd
  /tmp/opencode/fresh && ./verify.sh`)
- [ ] [ux] re-check: in the fresh clone re-run the paddle probe (hold 7 vs hold
  9 vs no-input, compare bottom rows) and confirm the docs now say 7/9; append
  results to NOTES.md. Moved from Phase 2 (run 9): the A/D docs are fixed and
  QA-verified (paddle-docs check), so this is clone polish and must not queue
  ahead of M5/M6. (check: `[ -d /tmp/opencode/ux-clone ] || git clone -q .
  /tmp/opencode/ux-clone; cd /tmp/opencode/ux-clone && cargo build --workspace
  && ! grep -rn 'A and
  D' roms/LICENSES.md ACCEPTANCE.md && for k in 7 9; do printf '5 %s press\n'
  "$k" > /tmp/opencode/ux-r$k.txt; ./target/debug/chip8-cli --frames 90
  --input /tmp/opencode/ux-r$k.txt --screenshot /tmp/opencode/ux-r$k.ppm
  roms/br8kout.ch8 >/dev/null; done && ! cmp -s /tmp/opencode/ux-r7.ppm
  /tmp/opencode/ux-r9.ppm`)
- [ ] [ux] Headless-run every ROM in the fresh clone like a user: for each
  `roms/*.ch8`, run `chip8-cli --frames 60 --screenshot` into /tmp/opencode/,
  open each PPM by eye (convert to PNG), confirm the logo/title screens render
  correctly and are not blank/garbage; append findings to NOTES.md. Moved from
  Phase 2 (run 7): independent of M5/M6, must not queue ahead of MVP work.
  (check: `[ -d /tmp/opencode/ux-clone ] || git clone -q . /tmp/opencode/ux-clone;
  cd /tmp/opencode/ux-clone && cargo build --workspace && for r in roms/*.ch8; do
  n=$(basename
  "$r" .ch8); ./target/debug/chip8-cli --frames 60 --screenshot
  "/tmp/opencode/ux-$n.ppm" "$r" && test -s "/tmp/opencode/ux-$n.ppm" || exit
  1; done` exits 0)
- [ ] [ux] Try `--tui` briefly from the fresh clone on a real terminal: drive
  `chip8-cli --tui roms/br8kout.ch8` under a python3 pty harness (keys + Esc,
  like QA's pty runs), confirm half-block glyphs render, exit 0, and the
  terminal's ECHO/ICANON are restored; append findings to NOTES.md. Moved from
  Phase 2 (run 7): the pty leg already passes today (CHECKS.md tui-pty) and
  the M6 [ux] item covers the real-frontend proof; this is clone-polish only.
  (check: `[ -d /tmp/opencode/ux-clone ] || git clone -q . /tmp/opencode/ux-clone;
  cd /tmp/opencode/ux-clone && cargo test -p chip8-cli --test
  tui_pty` exits 0 with 1 passed)
- [ ] [ux] Final regression: tester runs the whole product fresh (clone,
  build, both games in the TUI, all test ROMs headless) and confirms the M1–M7
  ux findings' issues are resolved, recording them in NOTES.md as a bullet
  starting "- [ux] Final regression report" (same NOTES.md ruling as the other
  [ux] items). Moved to the end of Phase 5 (run 9): it grades the finished
  product, so it must run after all other work. (check: `grep -q '^- \[ux\]
  Final regression report' NOTES.md`)
