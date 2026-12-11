# Plan archive (finished increments moved out of PLAN.md)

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
