# PLAN.md — build plan for the qwenchip-8 goal

Builds the GOAL.md goal — a CHIP-8 emulator in Rust (`chip8-core` + `chip8-cli`) a
person plays in their terminal over SSH. The measure is ACCEPTANCE.md: every
milestone M1–M8 gets one `- [ ]` item below, in milestone order, each closed by
running its `(check: ...)` command and seeing its real output.

## Rules for every `- [ ]` item below

1. Items are in order. Each item is one milestone a user can see or run; a
   session works on it until its `(check: ...)` passes, which may take several
   sessions. Never slice a milestone into internal steps.
2. Checks are run, not trusted. Every `(check: ...)` names a command whose real
   output must be seen before the item is checked off. `./check.sh <target>`
   (built in phase 2) is the acceptance harness: one read-only, no-trust target
   per ACCEPTANCE.md milestone, each driving the real binary and inspecting real
   output. Scratch files go in `/tmp/opencode`.
3. `- [ ] fix: ...` items are added only after a milestone has closed, only for
   one failing or weak check, and stay small. None are pre-written here; none may
   be invented before a closed milestone's check actually fails or is weak.
4. Milestones whose only check is a person (M2, M3, M4, M7 — the game plays in a
   terminal) carry an automated proxy check in their item: headless screenshot
   pixels for the games (GOAL success item 4: every outcome also has a command
   that proves it without a terminal), and a pty-driven TUI run where GOAL
   specifies no headless command (M2, M7). The real check is the `[ux]` play
   after each group: a tester plays the real product in the real frontend like a
   person, blind to the author's notes.

## Phase 1 — Walking skeleton: the product runs end to end early

- [x] [skeleton] The thinnest path through every module in ARCHITECTURE.md, from
  ROM bytes in to what the user sees: root `Cargo.toml` workspace (members
  `chip8-core`, `chip8-cli`, resolver 2, edition 2021; `Cargo.lock` committed);
  `chip8-core` with the ARCHITECTURE interface (`Chip8::new` loading the ROM at
  0x0000 — all fixtures start with program code, no header — plus `step`,
  `screen`, `set_key`, `delay_timer`, `sound_timer`, `RomError` with one-line
  Display, no panics, zero I/O) and a first-cut implementation of the full
  opcode set, quirks off, correct enough that real ROMs run (exactness comes in
  phase 4); `chip8-cli` with argument parsing (`--help` carries the keypad
  map), the headless runner (60 Hz timers; per-ROM speed: br8kout 7, danm8ku
  1000, default 15, `--speed N` override; `--frames N --screenshot out.ppm
  [--keys keys.txt]`) and PPM writer (Netpbm P6, 64x32), the TUI (ROM list with
  title + one-line how-to; game view drawing the 64x32 screen as 64 columns x 16
  half-block rows plus a status line showing the game's keys, `P pause
  Esc back/quit`, and a beep marker while the sound timer is on; centred;
  terminal saved and restored on exit), the one COSMAC VIP keypad map everywhere
  (`1 2 3 4 / Q W E R / A S D F / Z X C V` = `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0
  B F`, lower and upper case), and the ROM metadata table. End to end: the same
  binary opens the list, starts a game, and proves runs headless.
  (check: `chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8`
  exits 0 and writes a PPM whose header is `P6 64 32`)

## Phase 2 — Measure progress and automate from early on

- [x] [checks] The acceptance harness `./check.sh` (POSIX sh, like verify.sh):
  one read-only target per ACCEPTANCE.md milestone, so progress is measured, not
  claimed. Each target runs the real binary and inspects real output:
  `m1` — `./verify.sh` exits 0 printing `PASS: fmt, build, tests, clippy`;
  `m2` — python3-pty-driven `chip8-cli`: the list shows every ROM in `roms/`
  with title + how-to line, arrows move the selection, Enter starts a game
  view, Esc/q quits with cursor visible, echo on, prompt on a clean line;
  `m3` — headless br8kout with a `--keys` script pressing A then D: paddle
  pixels moved, ball bounced, brick pixels cleared, score digits changed between
  screenshots; `m4` — headless danm8ku with a `--keys` script: title pixels, a
  key starts the game, WASD moves the ship, bullet pixels appear; `m5` —
  headless test ROMs against the pictures fetched from REFERENCES.md (not
  vendored): 2-ibm-logo matches ibm-logo.png, 3-corax+ and 4-flags end on
  all-checkmark screens matching corax+.png/flags.png, 6-keypad shows the
  16-key grid and each key lights when pressed (keys.txt drives all 16);
  `m6` — headless contract: valid run exits 0 and writes a `P6 64 32` PPM; a
  bogus path gives a one-line error, exit 1, and no "panicked" in output;
  `m7` — pty-driven navigation: Esc in a game returns to the list, Esc in the
  list quits, terminal clean after both; `m8` — CI workflow runs
  fmt/build/tests/clippy on push and PR; release workflow on a `v*` tag builds
  the linux x86_64 binary and publishes a GitHub Release with the CHANGELOG
  section as notes; tag matches the Cargo.toml version; README has install,
  how-to-play, key map; a fresh clone builds. Plus `--list` printing the
  targets. Every target fails closed until its milestone really passes.
  (check: `./check.sh --list` prints the eight milestone targets and exits 0)

- [x] [devops] CI and release early, so every push from here on is measured and
  the product can ship: `.github/workflows/ci.yml` on push and pull request
  running `./verify.sh` (fmt, build, tests, clippy `-D warnings`) on stable
  linux; `.github/workflows/release.yml` on a `v*` tag that verifies the tag
  matches the Cargo.toml version, builds the linux x86_64 binary
  (`cargo build --release --locked`), and publishes it as a GitHub Release with
  the matching CHANGELOG.md section as notes; workspace versioning (root
  version plus CHANGELOG.md with a section per version); and a fresh-clone build
  proof — `git clone` into /tmp/opencode and build there (zero-dependency crates
  build offline). `./check.sh devops` verifies all of it locally.
  (check: `./check.sh devops`)

## Phase 3 — MVP: a person can really use it

- [x] [M1] The workspace builds and the gate is green: root `Cargo.toml` with
  members chip8-core/chip8-cli exists, and `./verify.sh` prints
  `PASS: fmt, build, tests, clippy`, exit 0 — fmt clean, all targets build,
  tests green, clippy `-D warnings` clean, `Cargo.lock` committed. The
  skeleton's first-cut code is brought to gate quality.
  (check: `./verify.sh`)

- [x] [M2] The ROM list: a person runs `chip8-cli` with no arguments and sees a
  full-screen list of the ROMs in `roms/`, each with title + one-line
  how-to-play; arrow keys move, Enter starts one, Esc/q quits leaving the
  terminal exactly as before (cursor visible, echo on, prompt on a clean line).
  Item check is the automated pty proxy; the real check is the [ux] play after
  this group. (check: `./check.sh m2`)
- [x] fix: List is unreadable at narrow widths — at 100 cols the Br8kout and Danm8ku
  how-to lines truncate mid-sentence (a stray "." fragment lands on the next row) and
  the footer hint drops its first characters at both 100 and 140 cols (od -c:
  "a Up/Down move..." / "  Up/Down move..."). Fit or cleanly elide each description
  and keep the footer hint whole. (check: tmux 100x40 capture shows every description
  intact or cleanly elided and the footer hint beginning with its first key name)

- [x] [M3] Rework the br8kout acceptance area as a whole — this item has taken a
  QA reopening and a failed attempt, and the problem is wider than one piece:
  GOAL.md success item 1 (line 11) still demands "the score changes", which is
  unsourcable (br8kout has no score display — QA-verified against the ROM,
  chip8Archive programs.json and the reference gif), while ACCEPTANCE.md M3
  already carries the 2026-12-11 ruling dropping it. Bring GOAL.md success item
  1 in line with that ruling — drop "the score changes" and name the behaviour
  the acceptance must have: the game fills 64 columns x 16 half-block rows plus
  status line, centred; the paddle slides with A and D; the ball bounces off
  walls/paddle/bricks; bricks disappear when hit; brisk motion at 7
  instructions per frame, Octo-default quirks off; no score required — so
  GOAL.md, ACCEPTANCE.md, this plan and `./check.sh m3` (checks/pixels.py m3:
  paddle slides, ball reversals, bricks clear) all state one observable
  behaviour and none demands the unsourcable. Item check is the headless pixel
  proxy; the real check is the [ux] play after this group.
  (check: `./check.sh m3 && ! grep -q 'score changes' GOAL.md`)
- [x] fix: TUI holds keys forever (terminals send no key-release): one 'd' tap in
  br8kout slides the paddle ~40 px/s continuously for 8+ s, wrapping at the edges —
  the player cannot stop or place it — and edge-detecting ROMs (6-keypad) freeze
  their idle blink and never respond. Synthesise a release (auto-release after a
  short hold, or release on the next key event) so a tap nudges and a hold slides.
  (check: tmux 100x40, br8kout, single 'd' tap -> paddle moves a few px then stops
  within ~0.5 s; 6-keypad from the list responds to a tap)
- [x] fix: Losing the ball gives no feedback — the screen clears and bricks silently
  redraw. Show a brief "ball lost" indication before the restart. (check: tmux
  br8kout, let the ball drop -> a visible indication appears, then the game restarts)
- [x] [ux] re-check: re-run the blind play in tmux 100x40 after the fixes above — a
  single 'd' tap in br8kout stops the paddle within ~0.5 s (no 8 s slide/wrap), the
  6-keypad ROM responds to a tap, the 100-col list shows whole descriptions and an
  intact footer, and ball loss shows feedback. (check: manual tmux play, captures in
  .git/openloop-evidence)
- [ ] fix: 6-keypad (and any release-waiting ROM) ignores every key after the first tap in the
  TUI — the list promises "press each of the 16 keys to see it light", but 24 consecutive taps
  across two runs (0.4 s and 1.0 s cadence) produced zero pixel change after the first
  menu->grid tap, while headless press+release responds (137/328/535 lit-px states). Make the
  synthesised release reach the ROM for every tap. (check: tmux 100x40, 6-keypad, tap 1 2 3 4
  with ~0.5 s between — each tap must change the screen; extend checks/tui_tap.py to multi-key
  taps and see it red on the current binary first.)
- [ ] fix: `--screenshot` writes an invalid PPM — header "P6\n64 32\n255\n" followed by 2048
  bytes (1 byte/pixel; P6 needs 6144): `identify out.ppm` fails "unable to read image data" and
  PIL silently pads to a wrong image, so the README's "Netpbm P6 64x32 PPM" cannot be opened.
  Write real P6 (expand each pixel to RGB) or a header matching the data. (check:
  `./target/release/chip8-cli --headless --frames 60 --screenshot /tmp/opencode/x.ppm
  roms/br8kout.ch8 && identify /tmp/opencode/x.ppm` prints image info, rc=0; update check.sh
  m6's 2061-byte contract with it.)
- [ ] fix: danm8ku ignores space/Enter — the keys a person tries first to start a game — and the
  waiting screen shows no prompt (waves only), so the player must guess WASD from the status
  line. Accept the usual start keys or show an explicit "press a key to start" hint. (check:
  tmux 100x40, danm8ku, press space -> the ship appears in the mid-band or a start prompt is on
  screen; capture diff vs the waiting frame.)
- [ ] [ux] re-check: re-run the blind play in tmux 100x40 (isolated socket if 'ui' is contended) —
  6-keypad responds to every tap (1-4 light), `identify` opens the --screenshot PPM, space starts
  danm8ku or a start prompt shows, and br8kout/list/quit still behave as before. (check: manual
  tmux play, captures in .git/openloop-evidence)

- [ ] [ux] MVP user test: a tester, blind to the author's notes, runs the real
  product like a person — opens `chip8-cli` in a real terminal, picks a game
  from the list, plays br8kout with A and D, pauses with P, quits with Esc —
  and judges the experience a person expects from a terminal game (is the list
  discoverable, is the motion brisk and readable, is the terminal clean in and
  out), reporting verdict and findings in `UX1.md`. This play is the real check
  for M2 and M3; any weak or failing point becomes a small `- [ ] fix:` item
  here. (check: `test -s UX1.md && grep -q 'verdict: PASS' UX1.md`)

## Phase 4 — Deepen: correctness and completeness, milestone by milestone

- [ ] [M4] Danm8ku plays: the title screen shows the title drawn in blocks, a
  key press starts it, the ship moves with W A S D (hex 5 7 8 9 per the
  danm8ku.8o source), bullet waves appear, and after a hit it waits for a key
  again (1000 instructions per frame, Octo-default quirks). Item check is the
  headless pixel proxy; the real check is the [ux] play after this group.
  (check: `./check.sh m4`)

- [ ] [M5] The test ROMs show their documented pass screens: 2-ibm-logo draws
  the IBM logo; 3-corax+ and 4-flags end on an all-checkmarks pass screen;
  6-keypad shows the grid of the 16 hex keys and each lights when pressed on
  the COSMAC VIP map. Compared against the pictures in REFERENCES.md (fetched,
  not vendored). (check: `./check.sh m5`)

- [ ] [M6] Headless proof is a real contract: `chip8-cli --headless --frames N
  --screenshot out.ppm [--keys keys.txt] ROM` exits 0 and writes a Netpbm PPM
  of the 64x32 screen; keys.txt lines parse as frame number, keyboard key,
  press/release on the one keypad map; a missing or invalid file gives a
  one-line error, exit 1, never a panic (try a bogus path).
  (check: `./check.sh m6`)

- [ ] [M7] Navigation: Esc in a game returns to the list, Esc in the list
  quits; both leave the terminal clean (cursor visible, echo on, prompt on a
  clean line). Item check is the pty-driven proxy; the real check is the [ux]
  play after this group. (check: `./check.sh m7`)

- [ ] [ux] Deepening user test: a tester, blind to the author's notes, plays
  danm8ku in the real TUI (title, WASD movement, bullet waves, hit-and-wait),
  runs the test ROMs and watches their pass screens, and navigates
  game → list → quit with Esc; judges the whole experience a person expects
  from this kind of product — not only the milestones — and reports verdict and
  findings in `UX2.md`. This play is the real check for M4 and M7.
  (check: `test -s UX2.md && grep -q 'verdict: PASS' UX2.md`)

## Phase 5 — Polish and exact conformance last, then ship

- [ ] [M8] Done means: CI runs build/tests/clippy/fmt on push and pull request;
  pushing a `v*` tag builds the linux x86_64 binary and publishes a GitHub
  Release with the CHANGELOG section as notes, the tag matching the Cargo.toml
  version (the phase-2 [devops] increment built the pipeline; M8 proves it end
  to end, including a real tag); README documents install (Releases download or
  `cargo install --path chip8-cli`), how to play, and the key map.
  (check: `./check.sh m8`)

- [ ] [polish] Exact conformance sweep, last: the keypad map is identical
  everywhere — TUI status line, `--help`, `--keys` parser, README (`1 2 3 4 /
  Q W E R / A S D F / Z X C V` = `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower
  and upper case); status line exactly per GOAL (the game's keys plus
  `P pause  Esc back/quit`, beep marker while the sound timer is on, no audio
  output); rendering centred, 64x16 half-block rows plus status line, nothing
  of the shell's old text left; speeds and quirks exactly per GOAL (br8kout 7,
  danm8ku 1000, others 15, `--speed N` override; Octo-default quirks off;
  timers at 60 Hz); every failure path one line plus exit 1, never a panic; no
  regressions anywhere. (check: `./verify.sh && ./check.sh`)

- [ ] [ux] Final user test: a person who has never seen this repo follows the
  README from a clean state — installs from the GitHub Release binary or with
  `cargo install --path chip8-cli` — runs `chip8-cli`, plays br8kout and
  danm8ku, navigates with Esc, quits, and judges the first-run experience end
  to end, reporting verdict and findings in `UX3.md`.
  (check: `test -s UX3.md && grep -q 'verdict: PASS' UX3.md`)

When the last item's check passes, the GOAL.md goal is met: Br8kout and Danm8ku
play in the terminal at the right speed, the test ROMs show their documented
pass screens, headless runs prove every outcome, the terminal is always left
clean, and CI plus the release workflow ship the binary.
