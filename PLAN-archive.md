# Plan archive (finished increments moved out of PLAN.md)

## Phase 0 — Walking skeleton (thinnest path through every module)

- [x] Skeleton: every module in ARCHITECTURE.md exists and the thinnest
  end-to-end path runs — a ROM goes input → core → framebuffer → user-visible
  output both headless (PPM) and in the TUI. Files: root `Cargo.toml`
  (members `chip8-core`, `chip8-cli`), `chip8-core/src/cpu.rs` +
  `chip8-core/src/quirks.rs`, `chip8-cli/src/main.rs` + `render.rs` +
  `input.rs` + `tui.rs`, `scripts/evidence.sh`. (check: `cargo build
  --workspace && ./target/debug/chip8-cli --frames 30 --screenshot
  /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test -s
  /tmp/opencode/skeleton.ppm && sh scripts/evidence.sh`)

## Phase 0.5 — Early increments: measurement and pipeline

- [x] re-verify: Skeleton end-to-end claim ("every ROM goes input → core →
  framebuffer → user-visible output") — the real ROM `roms/danm8ku.ch8`
  renders a BLANK frame: probe `./target/debug/chip8-cli --frames 60
  --screenshot /tmp/opencode/danm8ku.ppm roms/danm8ku.ch8` exits 0 but the
  PPM holds only the 13-byte header (13 non-zero bytes; same at 20 frames),
  while its title screen must show. Diagnose which opcodes/timers danm8ku
  needs that the CPU lacks, fix the core, and confirm Br8kout (already
  alive: frames differ at 30 vs 60) is unaffected. (check: `./target/debug/
  chip8-cli --frames 60 --screenshot /tmp/opencode/danm8ku.ppm
  roms/danm8ku.ch8 && test "$(tr -d '\000' < /tmp/opencode/danm8ku.ppm |
  wc -c)" -gt 100`)

## Phase 0.5 — Early increments: measurement and pipeline

- [x] Checks harness: `scripts/checks.sh` plus `scripts/checks/m1.sh` …
  `m8.sh`, one per ACCEPTANCE.md milestone, each running that milestone's
  check command and exiting non-zero on failure; milestone sessions run the
  matching script to measure their own progress. (check: `sh
  scripts/checks.sh --list` exits 0 and lists M1–M8, and every
  `scripts/checks/m*.sh` file exists)

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] M1 Workspace builds and the CLI exists: `cargo build --workspace`
  compiles chip8-cli and `chip8-cli --help` prints usage. (check: `./verify.sh
  && ./target/debug/chip8-cli --help`)

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] M2 Logo test ROMs render: `chip8-cli --frames 30 --screenshot out.ppm`
  on `roms/1-chip8-logo.ch8` and `roms/2-ibm-logo.ch8` exits 0, frames are
  non-blank, and pixel-match the documented logo screens. References (verified
  to exist, upstream suite's own pictures):
  `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/chip-8-logo.png`
  and `.../pictures/ibm-logo.png`, stored under `scripts/checks/refs/`; match
  ratcheted (see REFERENCES.md). (check: `sh scripts/checks/m2.sh`)

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] fix: M2 closed but its check is weak (e.g. match ratchet stuck low or the
  reference frames are not faithful to the documented logo screens) — repair
  the reference/comparison so the match ratchets honestly. Only after M2 closes.

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] M3 Opcode tests pass: `3-corax+` and `4-flags` render their documented
  pass screens (references verified to exist:
  `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/corax+.png`
  and `.../pictures/flags.png`, plus the suite README's per-test expectations;
  stored as reference), `6-keypad` lights a key under scripted input, `7-beep`
  sets the beep flag (observable in headless output — 2026-12-11: the core
  tracks it via `Cpu::beep()`, but `chip8-cli` prints nothing about it, grep
  for beep in `chip8-cli/src` is empty, so the CLI must expose it; also
  `7-beep`'s frame was blank at 60 frames, which is NOT yet a verdict — the
  suite README says the speaker icon flashes in SOS morse pattern, so the
  reference picture decides); quirks defaults chosen
  and documented in a comment/README section. (check: `sh
  scripts/checks/m3.sh`)

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] M4 Evidence gate exists and ratchets: `scripts/evidence.sh` runs the CLI
  headless on known input, writes `.git/openloop-evidence/frame.ppm` +
  `evidence.txt`, fails below `evidence.min` (raise-only), and verify.sh
  prints "Evidence ratchet". The floor is weak today: `evidence.min` is 1, so
  "evidence: ok" proves almost nothing — raise it to a meaningful raise-only
  floor (2026-12-11: the logo frame has 1573 non-zero bytes; e.g. >= 1000).
  (check: `sh scripts/evidence.sh && ./verify.sh` exits 0 with the PASS line
  containing ", evidence ratchet"; plus a raise-only spot check: with a
  temporarily higher `evidence.min` in a `/tmp/opencode` copy, the script
  exits non-zero; plus `cat evidence.min` shows the raised floor)

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [x] [ux] Fresh-clone user smoke: clone the repo to /tmp/opencode/ux-clone,
  `cargo build --workspace`, and run `./verify.sh` there like a new user;
  record the observed output in NOTES.md (2026-12-11: the earlier attempt at
  this increment failed because the tester may only write NOTES.md/PLAN.md —
  it tried to create reports/ux-after-m1-m4.md; all findings go in NOTES.md
  from here on). (check: `git clone -q . /tmp/opencode/ux-clone && cd
  /tmp/opencode/ux-clone && cargo build --workspace && ./verify.sh` exits 0
  with the "== PASS: format, build, tests, clippy, evidence ratchet" line)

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

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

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

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

- [x] M6 Br8kout alive headless (proxy for the human check): successive
  headless frames differ over time — the ball moves, the game is alive — on top
  of M5's paddle proof. (2026-12-11 run 10: `sh scripts/checks/m6.sh` exits 0
  end to end — "frames at 30, 60 and 90 all differ — Br8kout is alive
  headless / m6: PASS"; keys.txt landed with M5, so the m5.sh leg passes and
  the alive leg is measured. Session: re-run the check exactly, paste real
  output into NOTES.md, and close the item; do not self-mark it done.)
  (check: `sh scripts/checks/m6.sh`)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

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

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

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

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

- [x] fix: TUI paddle key '7' visibly moves the paddle — end-to-end leg. Write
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

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

- [x] fix: TUI paddle key '7' response is durable and reproducible — extend
  tests/test_tui_paddle_keys.py with three assertions: (a) the shifted row-30
  span persists >=1s after the burst ends (no snap-back to baseline), (b) a
  fresh second pty session reproduces the shift, (c) a 15-press burst shifts
  the span further than a single tap. Because the repo at this point already
  maps '7', prove the extension is not trivially green before landing it:
  copy the extended test into a /tmp clone with the `b'7'` arm temporarily
  removed, run it there and see it RED (the negative-control red attempt 1
  never produced), restore, then run it green on the repo. (check:
  `python3 tests/test_tui_paddle_keys.py` exits 0)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP) — CLOSED 2026-12-11 (M6 [ux]

- [x] fix: TUI paddle key '9' visibly moves the paddle the other way — extend
  tests/test_tui_paddle_keys.py with a '9'-burst assertion (row-30 span moves
  off the '7'-shifted position; headless ground truth: hold 9 -> paddle
  x2-7), seen RED on the previous increment's code ('9' still unmapped), then
  map '9' -> CHIP-8 key 0x9 in chip8-cli/src/tui.rs key_from_byte. (check:
  `python3 tests/test_tui_paddle_keys.py` exits 0)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP) — CLOSED 2026-12-11 (M6 [ux]

- [x] fix: TUI held-key release scheduling is deterministic — diagnosis is
  already recorded (NOTES 2026-12-11 [ux]): each stdin byte in chip8-cli/src/tui.rs
  schedules its own release 8 frames later and a re-press never cancels the
  pending release, so a held/repeated key toggles off every 8 frames. Extract
  the pending-release bookkeeping into a pub/testable unit in chip8-cli/src/tui.rs
  (no behaviour change, like the key_from_byte pub step), then write
  chip8-cli/tests/tui_hold_key.rs FIRST and see it RED on the current code with a
  real wrong value (press a key, re-press 4 frames later, assert the key is still
  down at frame 8 — old scheduling releases it), then fix so a re-press
  cancels/reschedules that key's pending release. (check:
  `cargo test -p chip8-cli --test tui_hold_key && ./verify.sh` both exit 0)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP) — CLOSED 2026-12-11 (M6 [ux]

- [x] fix: TUI held key '7' visibly moves the paddle the right way, smoothly —
  write tests/test_tui_hold_key.py (pty harness like tests/test_tui_paddle_keys.py:
  TERM=xterm 80x24, absolute-deadline drains, half-block frames decoded to the
  64x32 grid): (a) stability control — no-key row-30 span unchanged; (b) ~30Hz key
  repeats of '7' for 1s move row 30 >=8px in the same direction as headless key-7
  held (`--input` ground truth: x30-35 -> x58-63, RIGHT) with no stalls (every
  successive 250ms window moves the same way — the old code's jerky LEFT steps
  with stalls fail this). Land it with the proven negative control (PLAN's
  durability-item pattern): /tmp clone with the release-scheduling fix reverted ->
  the test RED on a real wrong value, restore, then green on the repo; if after the
  scheduling fix the e2e direction still disagrees with headless, fix
  chip8-cli/src/tui.rs until it does. (check:
  `python3 tests/test_tui_hold_key.py && ./verify.sh` both exit 0)
- [x] fix: Br8kout "score changes" (GOAL success item 1 / ACCEPTANCE M6) has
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
- [x] [ux] re-check: after both key fixes land, re-run the M6 TUI play
  session over SSH (pty, harness like
  .git/openloop-evidence/ux-m6-tui/ux-m6-harness.py): documented '7'/'9' move
  the paddle (direction matching the headless ground truth), a held key moves
  it smoothly, ball/bricks still animate, Esc restores the terminal; append
  the real output to NOTES.md as a bullet starting "- [ux] M6 TUI re-check".
  (check: `python3 tests/test_tui_paddle_keys.py && python3
  tests/test_tui_hold_key.py && grep -q '^- \[ux\] M6 TUI re-check'
  NOTES.md`)
- [x] prerequisite: rebuild the stale working-tree binary so it tells the
  truth about --help — target/debug/chip8-cli is stale (measured
  2026-12-11: binary mtime 06:44:01 predates the chip8-cli/src/main.rs
  revert at 06:45:16, and the binary's --help still prints "paddle moves
  with keys" while the USAGE constant in chip8-cli/src/main.rs says only
  "interactive half-block TUI (Esc exits)"); that stale binary is the
  recorded trap that made every prior attempt's --help test pass on
  pre-change code, so force a real relink from the current source (`touch
  chip8-cli/src/main.rs && cargo build -p chip8-cli`, or rm -f
  target/debug/chip8-cli first — cargo must not skip the relink) and paste
  the resulting `./target/debug/chip8-cli --help` in NOTES.md: its --tui
  line must say "interactive half-block TUI (Esc exits)" and "paddle" must
  appear nowhere in the output. target/ is gitignored, so this repairs the
  working-tree artifact the probe reads without changing any tracked file;
  user-visible: the binary now matches the source, so the --help assertion
  below can be honestly red-first. (check: `cargo build -p chip8-cli &&
  ./target/debug/chip8-cli --help | grep -- '--tui' | grep -q 'Esc exits'
  && ! ./target/debug/chip8-cli --help | grep -- '--tui' | grep -q paddle`
  exits 0)

## Phase 4 — Milestone M7: Danm8ku

- [x] M7 Danm8ku headless proof (proxy for the human check): title frame
  non-blank and shows its title; a frame after a scripted key press differs
  from the title frame — play starts, craft moves and fires. (2026-12-11:
  `m7.sh` passes on the input-changes-frame leg alone — the post-start screen
  is a sparse bullet pattern, so craft movement/firing is NOT yet proven;
  M7 closes only when the check shows play actually starting, sharpening
  `m7.sh` if needed. The blank-frame core fix landed 2026-12-11 — see
  CHECKS.md danm8ku-title.) (check: `sh scripts/checks/m7.sh`)
- [x] [ux] Tester plays Danm8ku in the real TUI over SSH: title visible, key
  press starts play, craft sits low and shoots upward while bullets descend.
  Findings appended to NOTES.md as a bullet starting "- [ux] M7 TUI report"
  (same NOTES.md ruling as the M6 [ux] item; QA reviews the content).
  (check: `grep -q '^- \[ux\] M7 TUI report' NOTES.md &&
  grep -A25 '^- \[ux\] M7 TUI report' NOTES.md | grep -q 'Esc'`)
- [x] fix: TUI ignores the digit keys '5' and '8' — Danm8ku's own control
  digits are half-dead in the TUI (2026-12-11 [ux] M7 report measured: digit
  '5' and '8' leave the title band at 307 px with no craft, while '7'/'9' and
  'w' start play; chip8-cli/src/tui.rs key_from_byte has no b'5'/b'8' arms and
  nothing user-facing documents the 'w'/'s' hex-keypad aliases). Add
  `b'5' => Some(0x5)` and `b'8' => Some(0x8)` arms, keeping 'w'/'s'; do NOT
  reopen the closed '7'/'9' mapping, held-key scheduling or direction items.
  TDD red-first: extend chip8-cli/tests/tui_key_map.rs (assertions
  key_from_byte(b'5') == Some(5) and key_from_byte(b'8') == Some(8)) and see
  them RED on the pre-change mapping before adding the arms; e2e leg: the
  ux-m7-tui pty probe (.git/openloop-evidence/ux-m7-tui/harness2.py shape)
  then shows digit '5' clearing the title band and spawning the craft.
  (check: `cargo test -p chip8-cli --test tui_key_map` exits 0)
