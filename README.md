# qwenchip-8 — CHIP-8 in your terminal

A CHIP-8 emulator in Rust (`chip8-core` + `chip8-cli`) that a person plays in
their terminal, over SSH: pick a game from a ROM list and play it with the
keyboard, or prove outcomes headlessly with screenshots.

## Install

### Option 1: download a release binary (linux x86_64)

Download the `chip8-cli` binary from the
[Releases page](https://github.com/maestroi/QwenChip-8/releases), then make it
executable and put it on your `PATH`:

```sh
chmod +x chip8-cli
mkdir -p ~/.local/bin
mv chip8-cli ~/.local/bin/
```

### Option 2: build from source

You need a stable Rust toolchain ([rustup](https://rustup.rs)). From a fresh
clone of this repository:

```sh
git clone git@github.com:maestroi/QwenChip-8.git
cd QwenChip-8
cargo build --release --locked
```

The binary is `target/release/chip8-cli`. To install it onto your `PATH`:

```sh
cargo install --path chip8-cli
```

The workspace has one dependency (crossterm, for terminal handling); the
emulation core has none, and `Cargo.lock` is committed so builds are
reproducible.

## Run

Run from the repository directory so the bundled ROMs in `roms/` are found:

```sh
chip8-cli                     # full-screen ROM list: arrows move, Enter plays
chip8-cli roms/br8kout.ch8    # start a game directly
```

The game fills the terminal: 64x32 pixels drawn as 64 columns x 16
half-block rows, centred, plus a status line with the game's keys and
`P pause  Esc back/quit`. Esc returns to the list; Esc in the list (or `q`)
quits and leaves the terminal exactly as it was — cursor visible, echo on,
prompt on a clean line. A missing or invalid ROM gives a one-line error and
exit code 1, never a panic.

### Headless runs (no terminal needed)

```sh
chip8-cli --headless --frames 300 --screenshot out.ppm roms/br8kout.ch8
chip8-cli --headless --frames 60 --screenshot out.ppm --keys keys.txt roms/br8kout.ch8
```

`keys.txt` lines are `<frame> <keyboard key> <press|release>`, e.g.
`10 a press`. The screenshot is a Netpbm P6 64x32 PPM of the screen.

## How to play

- **Br8kout** — slide the paddle with **A** and **D**, bounce the ball off the
  walls and the paddle, clear the bricks.
- **Danm8ku** — survive 8 waves of bullet patterns: press any key on the title
  and after a hit, move the ship with **W A S D**.
- **Test suite** — `roms/` also ships the Timendus chip8 test suite
  (`1-chip8-logo.ch8` … `7-beep.ch8`): run each to see its documented pass
  screen (provenance and licences in `roms/LICENSES.md`).

Speed is per ROM: br8kout 7, danm8ku 1000, others 15 instructions per frame;
`--speed N` overrides. Timers tick at 60 Hz. Sound is a beep marker in the
status line, not audio output.

## Key map

One keypad map everywhere — TUI, `--keys` files, `--help`, this README
(COSMAC VIP convention; lower and upper case both work):

| Keyboard  | CHIP-8 hex |
|-----------|------------|
| `1 2 3 4` | `1 2 3 C`  |
| `Q W E R` | `4 5 6 D`  |
| `A S D F` | `7 8 9 E`  |
| `Z X C V` | `A 0 B F`  |

## Development

- `./verify.sh` — the whole gate: fmt check, build, tests, clippy `-D warnings`.
- `./check.sh --list` — the acceptance-check targets (one per milestone).
- CI runs `./verify.sh` on every push and pull request (`.github/workflows/ci.yml`).
- Pushing a `v*` tag builds the linux x86_64 release and publishes a GitHub
  Release with the matching `CHANGELOG.md` section as notes
  (`.github/workflows/release.yml`); the tag must match the workspace version.
