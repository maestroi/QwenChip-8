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
- [x] [ux] Fresh-clone user smoke: clone the repo to /tmp/opencode/ux-clone,
  `cargo build --workspace`, and run `./verify.sh` there like a new user;
  record the observed output in NOTES.md (2026-12-11: the earlier attempt at
  this increment failed because the tester may only write NOTES.md/PLAN.md —
  it tried to create reports/ux-after-m1-m4.md; all findings go in NOTES.md
  from here on). (check: `git clone -q . /tmp/opencode/ux-clone && cd
  /tmp/opencode/ux-clone && cargo build --workspace && ./verify.sh` exits 0
  with the "== PASS: format, build, tests, clippy, evidence ratchet" line)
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
- [ ] fix: M5 closed but its check is weak (frame diff proves "something
  moved", not "the paddle moved") — sharpen the check to isolate the paddle
  region. Only after M5 closes.
- [ ] M6 Br8kout alive headless (proxy for the human check): successive
  headless frames differ over time — the ball moves, the game is alive — on top
  of M5's paddle proof. (2026-12-11 run 9: m6.sh does compare successive
  frames itself — f30/f60/f90 must all differ byte-wise — but it runs m5.sh
  first, so until keys.txt exists it exits at "m5: keys.txt missing" and the
  alive leg is unmeasured; M6 closes only when `sh scripts/checks/m6.sh`
  exits 0 end to end.) (check: `sh scripts/checks/m6.sh`)
- [ ] [ux] Tester plays Br8kout in the real TUI over SSH: `chip8-cli --tui
  roms/br8kout.ch8` shows bricks, paddle, ball, score; paddle moves with hex
  keys 7/9, ball bounces, hit bricks vanish and score rises; Esc exits cleanly and the
  terminal is restored. Findings written. (check: `test -s
  reports/ux-after-m6.md`)
- [ ] fix: M6 closed but the ux report found a real defect (rendering, keys,
  terminal restore, game behaviour) — fix that one defect and re-run the
  report. Only after M6 closes.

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
  Findings written. (check: `test -s reports/ux-after-m7.md`)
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
  ahead of M5/M6. (check: `cd /tmp/opencode/ux-clone && ! grep -rn 'A and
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
  (check: `cd /tmp/opencode/ux-clone && for r in roms/*.ch8; do n=$(basename
  "$r" .ch8); ./target/debug/chip8-cli --frames 60 --screenshot
  "/tmp/opencode/ux-$n.ppm" "$r" && test -s "/tmp/opencode/ux-$n.ppm" || exit
  1; done` exits 0)
- [ ] [ux] Try `--tui` briefly from the fresh clone on a real terminal: drive
  `chip8-cli --tui roms/br8kout.ch8` under a python3 pty harness (keys + Esc,
  like QA's pty runs), confirm half-block glyphs render, exit 0, and the
  terminal's ECHO/ICANON are restored; append findings to NOTES.md. Moved from
  Phase 2 (run 7): the pty leg already passes today (CHECKS.md tui-pty) and
  the M6 [ux] item covers the real-frontend proof; this is clone-polish only.
  (check: `cd /tmp/opencode/ux-clone && cargo test -p chip8-cli --test
  tui_pty` exits 0 with 1 passed)
- [ ] [ux] Final regression: tester runs the whole product fresh (clone,
  build, both games in the TUI, all test ROMs headless) and confirms the M1–M7
  ux reports' issues are resolved. Moved to the end of Phase 5 (run 9): it
  grades the finished product, so it must run after all other work.
  (check: `test -s reports/ux-final.md`)
