# Changelog

All notable changes to this project are documented here. One section per
workspace version — the version in the root `Cargo.toml`
(`[workspace.package] version`) is the single source of truth; a release
workflow publishes the matching `## v<version>` section as GitHub Release
notes when a `v<version>` tag is pushed.

## v0.1.0

First release: a CHIP-8 emulator you play in your terminal, over SSH.

### Added

- `chip8-core`: a CHIP-8 CPU with the full opcode set (Octo-default quirks
  off; original 8XY6/8XYE semantics — the shift reads VY into VX), 64x32
  display, delay and sound timers at 60 Hz. Zero I/O, zero dependencies,
  no `unsafe`.
- `chip8-cli`: a full-screen terminal ROM list (every ROM in `roms/` with a
  title and a one-line how-to; arrows move, Enter plays), a game view drawing
  the 64x32 screen as 64 columns x 16 half-block rows, centred, with a status
  line showing the game's keys plus `P pause  Esc back/quit` and a beep marker
  while the sound timer is on, and the one COSMAC VIP keypad map everywhere
  (`1 2 3 4 / Q W E R / A S D F / Z X C V` = `1 2 3 C / 4 5 6 D / 7 8 9 E /
  A 0 B F`, lower and upper case). Esc returns to the list; Esc in the list
  or `q` quits, leaving the terminal exactly as it was.
- Headless proof without a terminal: `chip8-cli --headless --frames N
  --screenshot out.ppm [--keys keys.txt] ROM` writes a Netpbm P6 64x32 PPM;
  a missing or invalid ROM gives a one-line error and exit 1, never a panic.
- Per-ROM speed: br8kout 7, danm8ku 1000, others 15 instructions per frame,
  `--speed N` overrides; timers tick at 60 Hz.
- Nine freely licensed ROMs in `roms/`: the Timendus chip8 test suite
  (GPL-3.0) plus br8kout and danm8ku (CC0) — provenance in `roms/LICENSES.md`.
- CI on push and pull request running `./verify.sh` (fmt check, build, tests,
  clippy `-D warnings`), and a release workflow: a pushed `v*` tag must match
  the workspace version, then builds the linux x86_64 binary and publishes a
  GitHub Release with this section as notes.
