# PLAN.md — qwenchip-8 (CHIP-8 emulator in Rust)

How this plan is worked: pick the first unchecked `- [ ]` item and stay on it
until its `(check: ...)` command passes for real — a session works on one item
until the check passes, and it may take several sessions. Never slice an item
into internal steps: the item closes only when its check command, run exactly
as written, exits 0 with real output pasted into NOTES.md. `evidence.min`
ratchets up only, never down. `- [ ] fix:` items are conditional: open one only
for a single failing or weak check *after* the milestone it belongs to closed.

## Urgent — T2 (user bug, 2026-12-11 09:33; ABOVE all other unchecked work)

T2: in the TUI over SSH the Br8kout paddle does not move with A or D. The TUI
must use exactly the standard COSMAC VIP map (1234 -> 1/2/3/C, QWER ->
4/5/6/D, ASDF -> 7/8/9/E, ZXCV -> A/0/B/F, lower AND upper case; no digit
keys, no extra aliases), the docs must name keyboard keys (A/D, WASD) instead
of hex codes, and a real-TUI check must prove it. Measured 2026-12-11: tui.rs
key_from_byte maps b'a' => Some(0xA), b'd' => Some(0xD), plus digit-key arms
'1'-'9' and an 'r' alias — the bug is real. These three increments subsume the
former consolidated --help/tui.rs docs `fix:` item (deleted from Phase 5, run
29: its hex '7'/'9' docs wording is superseded by this ticket); the headless
keys.txt (hex) path and m5/m6/m7 checks are unaffected.

- [x] (T2) reproduce: create scripts/checks/t2-keys.sh — tmux harness (pane
  seeded with shell text, `chip8-cli --tui roms/br8kout.ch8`), capture-pane
  before and after `tmux send-keys` 'a' in a burst (~20 taps over ~1s, the
  tests/test_tui_paddle_keys.py pattern), and compare the paddle row span
  against a KNOWN-GOOD headless reference (`--input` script holding hex 7 =
  LEFT, the direction proven by m5/m6/t1 — never the TUI's own bytes); then
  the same for 'd' vs held hex 9 = RIGHT. On today's tree it MUST exit 1 (the
  'a' paddle span is unchanged — b'a' maps to 0xA, inert for the ROM) and the
  exact RED output is pasted into NOTES.md; add the bullet to CHECKS.md's
  failing section. (check: `sh scripts/checks/t2-keys.sh` exits 1 on the
  pre-fix tree with the exact RED output pasted into NOTES.md)
- [x] (T2) fix: the exact COSMAC VIP key map — rewrite key_from_byte in
  chip8-cli/src/tui.rs to 1234 -> 1/2/3/C, QWER -> 4/5/6/D, ASDF -> 7/8/9/E,
  ZXCV -> A/0/B/F (both cases), dropping the digit-key arms and the 'r' alias
  ('a' -> 0x7, 'd' -> 0x9, 'x' -> 0x0, 'r' -> 0xD, 'f' -> 0xE, 'z'/'c' ->
  0xA/0xB). Red-first: rewrite chip8-cli/tests/tui_key_map.rs so the exact
  per-key assertions FAIL on the pre-change code (real wrong values, not
  compile errors), and switch the e2e scripts that drive digit '7'/'9'
  (tests/test_tui_paddle_keys.py, tests/test_tui_hold_key.py) to keyboard
  'a'/'d', keeping the same span/direction/wall assertions.
  (check: `sh scripts/checks/t2-keys.sh && cargo test -p chip8-cli --test
  tui_key_map && python3 tests/test_tui_paddle_keys.py && python3
  tests/test_tui_hold_key.py` exits 0)
- [ ] (T2) docs milestone: rework the whole key-naming docs surface as one
  area — every user-facing text names the keyboard keys of the landed COSMAC
  VIP map (key_from_byte in chip8-cli/src/tui.rs, commit 4381c7c) instead of
  hex codes: the USAGE constant in chip8-cli/src/main.rs (the --tui line names
  Br8kout paddle A/D, Danm8ku WASD), the chip8-cli/src/tui.rs module doc
  comment, roms/LICENSES.md, ACCEPTANCE.md (M6/M7 key wording), and a NEW
  README.md (none exists — lead ruling 2026-12-11) carrying the full key table
  (1234 -> 1/2/3/C, QWER -> 4/5/6/D, ASDF -> 7/8/9/E, ZXCV -> A/0/B/F, both
  cases). NOTES.md shows this area already took 8+ rejected attempts, all for
  the same recorded reason — tests/test_paddle_docs.py's assertions passed on
  pre-change code, so the problem is the whole docs+assertion area, not one
  piece: this milestone reworks the docs and rewrites tests/test_paddle_docs.py
  together so the test is genuinely red-first — assert the EXACT expected --tui
  line content (the new keyboard-key wording, never a substring that also
  matches the pre-change line), run a mandatory non-skippable subprocess
  `cargo build -p chip8-cli` before every --help capture (never trust the
  checked-in ./target/debug/chip8-cli), and land the red test and the docs fix
  in this one increment so verify.sh passes afterwards. (check: `python3 -m
  unittest tests.test_paddle_docs` exits 0)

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
re-check green + QA-PASS, commit 434dc84); the former open docs `fix:` item was
merged into "Urgent — T2" (run 29: T2's keyboard-key wording supersedes its hex
'7'/'9' wording), so only the blocked `- [!]` part-1a lines remain below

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

- [x] [ux] re-check: after the '5'/'8' digit arms land, re-run the M7 TUI
  session (harness in .git/openloop-evidence/ux-m7-tui/): digit '5' starts
  play, digit '8' moves the craft, '7'/'9' unchanged, Esc restores the
  terminal; append the real output to NOTES.md as a bullet starting
  "- [ux] M7 TUI re-check".
- [x] fix: M7 closed but the ux report found a real defect in Danm8ku play or
  rendering — fix that one defect and re-run the report. Only after M7 closes.

## Urgent — T1 (user bug, 2026-12-11; ABOVE all other unchecked work)

- [x] re-verify: M6 "Br8kout playable in the TUI over SSH" (T1, urgent) — the
  user ran `chip8-cli --tui roms/br8kout.ch8` in a real terminal over SSH: the
  screen is NEVER cleared, so bricks are drawn on top of the old shell text,
  rows land in the wrong places, and the shell is left with pieces after
  exit. The QA-PASSed tui-pty check cannot see this (it reads raw bytes only,
  not screen state — ruled WEAK in CHECKS.md run 26), so the closed M6 claim
  is unproven against a real screen. Reproduce FIRST: create
  scripts/checks/t1-screen.sh — tmux harness exactly per TICKETS T1:
  `tmux new-session -d -s ui -x 100 -y 40 'ls -la /; seq 30; exec bash'`,
  send the TUI command, read `tmux capture-pane -p -t ui`, compare it row by
  row with the headless `--frames N --screenshot` reference of the same frame
  (a known-good reference, never the TUI's own bytes), then send Esc and
  require a clean, working prompt. On today's tree this check MUST exit 1 and
  the RED output (screen not cleared / rows misplaced) must be pasted into
  NOTES.md. (check: `sh scripts/checks/t1-screen.sh` exits 1 on the pre-fix
  tree with the exact RED output pasted into NOTES.md)
- [x] (T1) TUI playable over SSH again: the TUI takes over the whole screen —
  alternate screen (or a full clear) on start, every framebuffer row drawn at
  its exact terminal position, and on Esc the terminal is restored with a clean,
  working shell prompt and no leftover pieces. This restores GOAL success #1
  (the intended frontend); the raw-bytes tui_pty test must stay green.
  (check: `sh scripts/checks/t1-screen.sh && cargo test -p chip8-cli --test
  tui_pty` exits 0)

## Phase 5 — Milestone M8: polish and exact conformance (last)

- [x] M8 Done: `./verify.sh` prints "PASS: format, build, tests, clippy,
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
- [ ] [ux] re-check: in the fresh clone re-run the paddle probe (hold hex 7 vs
  hex 9 via keys.txt vs no-input, compare bottom rows — headless hex input is
  unaffected by T2) and confirm the docs now name the keyboard keys (A/D, WASD
  per T2); append results to NOTES.md. Moved from Phase 2 (run 9); the
  docs-grep leg rewritten run 29: after T2 the docs MUST name keyboard keys,
  so the old `! grep 'A and D'` leg is replaced by a positive grep for the
  T2-landed wording. Depends on T2 increment 3 landing first.
  (check: `[ -d /tmp/opencode/ux-clone ] || git clone -q .
  /tmp/opencode/ux-clone; cd /tmp/opencode/ux-clone && cargo build --workspace
  && grep -q 'A/D' roms/LICENSES.md && for k in 7 9; do printf '5 %s press\n'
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
