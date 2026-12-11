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
over SSH (paddle hex keys 7/9, ball bounces, bricks vanish, Esc restores the
terminal; the ROM draws NO score per the QA-PASSed M6 ruling of 2026-12-11, so
GOAL #1's "score changes" clause is unobservable on this ROM and dropped from
the MVP wording), proven headless without a person. The MVP is reached at M6; M1–M5
are the correctness and evidence work beneath it, M7 extends playability to
Danm8ku, and M8 plus polish/conformance harden the finished product. Later
phases deepen correctness milestone by milestone; exact conformance (verify.sh
PASS wording, unsafe-free, deps minimal, quirks documented, LICENSES complete,
evidence pasted) comes last, in M8.

## Phase 2 — Milestones M1–M4: buildable, correct core, measured


## Phase 3 — Milestones M5–M6: Br8kout (the MVP) — CLOSED 2026-12-11 (M6 [ux]
re-check green + QA-PASS, commit 434dc84); the open `fix:` item below is
post-MVP polish, not an MVP blocker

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
- [!] fix: `chip8-cli --help` names the paddle keys (part 1a: the --tui line
  mentions the paddle, from a binary built fresh inside the test) — extend
  tests/test_paddle_docs.py with a test that FIRST runs
  `cargo build -p chip8-cli` via subprocess with check=True and NEVER trusts
  the checked-in ./target/debug/chip8-cli: measured 2026-12-11 that binary is
  stale (built 06:24:38, before the 06:25:21 source revert) and its --help
  says "paddle moves with the keys" while the word "paddle" appears nowhere in
  chip8-cli/src/main.rs — that stale binary is the recorded trap that made
  every attempt's test pass on pre-change code. The test then captures
  `./target/debug/chip8-cli --help` via subprocess and asserts the line
  starting with "--tui" contains "paddle". Run it on the current tree FIRST
  and paste its RED failure (the source USAGE --tui line says only
  "interactive half-block TUI (Esc exits)"); if it passes on the current tree
  the harness still read the stale binary — make the subprocess build
  mandatory and non-skippable. Then edit the USAGE constant in
  chip8-cli/src/main.rs so the --tui line says the paddle moves with keys —
  the red and the fix land in this one increment so verify.sh passes
  afterwards. (check: `cargo build -p chip8-cli && python3
  tests/test_paddle_docs.py` exits 0)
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
- [!] fix: the --help paddle assertion exists, red-first, and is wired into
  tests/test_paddle_docs.py (prerequisite for the durability item below —
  the `- [!]` part 1a item above never landed, so the durability item has no
  assertion to prove durable and its test passes on pre-change code) — extend
  tests/test_paddle_docs.py with a test that FIRST runs
  `cargo build -p chip8-cli` via subprocess with check=True and NEVER trusts
  the checked-in ./target/debug/chip8-cli (measured 2026-12-11 stale — that
  trap is what made every prior attempt's test pass on pre-change code),
  captures `./target/debug/chip8-cli --help` via subprocess, and asserts the
  line starting with "--tui" contains "paddle"; run it on the current tree
  FIRST and paste its RED (the USAGE constant in chip8-cli/src/main.rs says
  only "interactive half-block TUI (Esc exits)" — "paddle" appears nowhere in
  the file); then edit the USAGE constant in chip8-cli/src/main.rs so the
  --tui line says the paddle moves with keys — red and fix land in this one
  increment so verify.sh passes afterwards. (check: `cargo build -p
  chip8-cli && python3 tests/test_paddle_docs.py` exits 0)
- [!] fix: the --help paddle assertion is proven able to fail and to reject
  staleness (part 1a durability) — extend tests/test_paddle_docs.py with (a)
  a freshness guard: after the subprocess `cargo build -p chip8-cli`, fail
  loudly ("stale binary — the docs probe would be fooled") if
  ./target/debug/chip8-cli is older than chip8-cli/src/main.rs, and (b) a
  negative control (the durability-item pattern used for the paddle-key
  items): clone the repo to /tmp/opencode, revert the --tui USAGE line to
  "interactive half-block TUI (Esc exits)", build there, and run the --help
  assertion against the clone's fresh binary — it must FAIL with the real
  message (the --tui line does not mention the paddle); the in-repo test
  stays green, so verify.sh passes after the increment.
  (check: `cargo build -p chip8-cli && python3 tests/test_paddle_docs.py`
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
- [ ] [ux] re-check: after the '5'/'8' digit arms land, re-run the M7 TUI
  session (harness in .git/openloop-evidence/ux-m7-tui/): digit '5' starts
  play, digit '8' moves the craft, '7'/'9' unchanged, Esc restores the
  terminal; append the real output to NOTES.md as a bullet starting
  "- [ux] M7 TUI re-check".
- [ ] fix: M7 closed but the ux report found a real defect in Danm8ku play or
  rendering — fix that one defect and re-run the report. Only after M7 closes.

## Phase 5 — Milestone M8: polish and exact conformance (last)

- [ ] M8 Done: `./verify.sh` prints "PASS: format, build, tests, clippy,
  evidence ratchet" and exits 0; every ROM's source+licence recorded in
  `roms/LICENSES.md`; quirks defaults documented; no `unsafe` and no external
  emulation crates; version `0.1.0` recorded in all three `Cargo.tomls`
  (2026-12-11 run 20 correction: root has no version line — `grep -c '^version'`
  gives 0 root / 1 core / 1 cli — and the OLD check was unsatisfiable as
  written: `grep -c` on multiple files emits per-file `file:count` lines
  (1/1/1), so `| grep -q 3` never matches even after the line is added
  (verified by simulation in /tmp/opencode/vtest); and `! grep -rn unsafe
  --include='*.rs'` fails on the existing doc comments that say "no unsafe" —
  the criterion is "no unsafe outside comments", which
  `scripts/checks/m8.sh` grades correctly today. Cargo accepts a top-level
  `version` key in a virtual manifest (build verified), so the M8 work is:
  add `version = "0.1.0"` to the root Cargo.toml and correct m8.sh's version
  leg the same way. NOTES.md contains pasted real evidence output per
  milestone. (check: `./verify.sh && sh scripts/checks/m8.sh && grep -q
  '^version = "0.1.0"' Cargo.toml && grep -q '^version = "0.1.0"'
  chip8-core/Cargo.toml && grep -q '^version = "0.1.0"' chip8-cli/Cargo.toml`
  exits 0)
- [ ] fix: `chip8-cli --help` and the tui.rs module doc name the paddle keys
  '7'/'9' with their directions (ONE consolidated item — subsumes the two
  blocked `- [!]` part-1a assertion items above and the earlier parts
  1b/2/tui.rs-doc legs, whose wording depended on the never-landed 1a line;
  an unmet goal after a block is one item with one check, not a chain; placed
  below M7 and M8 because it is post-MVP polish — M7 is GOAL success item #2
  and M8 is the only failing ground-truth check, run 23: m8.sh exit 1 on the
  version leg) — extend tests/test_paddle_docs.py so the fresh-built `--help`'s
  --tui line names BOTH hex keys '7' and '9' and their measured directions
  (hold 7 -> LEFT, hold 9 -> RIGHT; QA-PASSed 2026-12-11), and the module doc
  comment in chip8-cli/src/tui.rs names '7'/'9' and no longer calls 'a'/'d'
  "the paddle keys Br8kout and Danm8ku use". Every new assertion must be RED
  against the pre-change tree FIRST (measured run 22: the current --tui line is
  "interactive half-block TUI (Esc exits)" — names neither paddle nor keys)
  and must assert the EXACT expected --tui line content, never a substring
  that can pass on pre-change code: the 2026-12-11 attempts on this area
  (8+, all rejected the same way — "the new tests PASS on the code from
  before this change", plus two context-overflow ABORTs) had the stale-binary
  cause fixed and QA-PASSed, so the rejection is in the assertion shape —
  build via a mandatory subprocess `cargo build -p chip8-cli` (never trust
  the checked-in ./target/debug/chip8-cli), capture --help via subprocess,
  and keep the increment small. Then land the USAGE constant in
  chip8-cli/src/main.rs and the tui.rs doc comment so red and fix land
  together. (check: `cargo build -p chip8-cli && python3
  tests/test_paddle_docs.py` exits 0)
- [ ] [devops] CI pipeline, build from a fresh clone, versioning: CI config
  runs `./verify.sh` offline (zero deps), the workspace builds from a clean
  clone of committed state (nothing untracked required), `Cargo.lock`
  committed. (Versioning merged into M8 above: M8's check requires the three
  version lines, so setting them is M8 work, not a later CI item.) Moved here
  from Phase 0.5:
  devops polish is not in GOAL.md/ACCEPTANCE.md and must not queue ahead of the
  MVP. (check: `test -f .github/workflows/ci.yml && rm -rf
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
