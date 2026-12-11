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

Progress must be measured, not claimed. Before milestone work begins, build the
checks that will grade each ACCEPTANCE.md milestone, so every session can run
the real command and see pass/fail.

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

- [x] Checks harness: `scripts/checks.sh` plus `scripts/checks/m1.sh` …
  `m8.sh`, one per ACCEPTANCE.md milestone, each running that milestone's
  check command and exiting non-zero on failure; milestone sessions run the
  matching script to measure their own progress. (check: `sh
  scripts/checks.sh --list` exits 0 and lists M1–M8, and every
  `scripts/checks/m*.sh` file exists)

## Phase 1 — MVP (what "really usable" means here)

MVP: real programs run in the intended frontend — Br8kout is played in the TUI
over SSH (paddle A/D, ball bounces, bricks vanish, score rises, Esc restores
the terminal), proven headless without a person. The MVP is reached at M6; M1–M5
are the correctness and evidence work beneath it, M7 extends playability to
Danm8ku, and M8 plus polish/conformance harden the finished product. Later
phases deepen correctness milestone by milestone; exact conformance (verify.sh
PASS wording, unsafe-free, deps minimal, quirks documented, LICENSES complete,
evidence pasted) comes last, in M8.

## Phase 2 — Milestones M1–M4: buildable, correct core, measured

- [ ] M1 Workspace builds and the CLI exists: `cargo build --workspace`
  compiles chip8-cli and `chip8-cli --help` prints usage. (check: `./verify.sh
  && ./target/debug/chip8-cli --help`)
- [ ] M2 Logo test ROMs render: `chip8-cli --frames 30 --screenshot out.ppm`
  on `roms/1-chip8-logo.ch8` and `roms/2-ibm-logo.ch8` exits 0, frames are
  non-blank, and pixel-match the documented logo screens. References (verified
  to exist, upstream suite's own pictures):
  `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/chip-8-logo.png`
  and `.../pictures/ibm-logo.png`, stored under `scripts/checks/refs/`; match
  ratcheted (see REFERENCES.md). (check: `sh scripts/checks/m2.sh`)
- [ ] fix: M2 closed but its check is weak (e.g. match ratchet stuck low or the
  reference frames are not faithful to the documented logo screens) — repair
  the reference/comparison so the match ratchets honestly. Only after M2 closes.
- [ ] M3 Opcode tests pass: `3-corax+` and `4-flags` render their documented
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
- [ ] M4 Evidence gate exists and ratchets: `scripts/evidence.sh` runs the CLI
  headless on known input, writes `.git/openloop-evidence/frame.ppm` +
  `evidence.txt`, fails below `evidence.min` (raise-only), and verify.sh
  prints "Evidence ratchet". The floor is weak today: `evidence.min` is 1, so
  "evidence: ok" proves almost nothing — raise it to a meaningful raise-only
  floor (2026-12-11: the logo frame has 1573 non-zero bytes; e.g. >= 1000).
  (check: `sh scripts/evidence.sh && ./verify.sh` exits 0 with the PASS line
  containing ", evidence ratchet"; plus a raise-only spot check: with a
  temporarily higher `evidence.min` in a `/tmp/opencode` copy, the script
  exits non-zero; plus `cat evidence.min` shows the raised floor)
- [ ] [ux] Tester runs the real product like a user after M1–M4: fresh clone,
  build, headless-run every test ROM and game title, open the PPMs by eye,
  try `--tui` briefly, and write findings. (check: `test -s
  reports/ux-after-m1-m4.md`)

## Phase 3 — Milestones M5–M6: Br8kout (the MVP)

- [ ] M5 Br8kout headless proof: create `keys.txt` (frame number + key
  press/release per GOAL.md, paddle A/D — no such file exists in the repo
  yet, 2026-12-11); title frame non-blank; with `--input
  keys.txt` the frame after scripted paddle input differs from the frame before
  it *in the paddle region* (bottom rows), not merely anywhere. QA noted
  2026-12-11 that br8kout PPMs with and without `--input keys.txt` were
  byte-identical — input may not reach the core; prove it does. (check: `sh
  scripts/checks/m5.sh`)
- [ ] fix: M5 closed but its check is weak (frame diff proves "something
  moved", not "the paddle moved") — sharpen the check to isolate the paddle
  region. Only after M5 closes.
- [ ] M6 Br8kout alive headless (proxy for the human check): successive
  headless frames differ over time — the ball moves, the game is alive — on top
  of M5's paddle proof. (check: `sh scripts/checks/m6.sh`)
- [ ] [ux] Tester plays Br8kout in the real TUI over SSH: `chip8-cli --tui
  roms/br8kout.ch8` shows bricks, paddle, ball, score; paddle moves with A/D,
  ball bounces, hit bricks vanish and score rises; Esc exits cleanly and the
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
- [ ] [ux] Final regression: tester runs the whole product fresh (clone,
  build, both games in the TUI, all test ROMs headless) and confirms the M1–M7
  ux reports' issues are resolved. (check: `test -s reports/ux-final.md`)
