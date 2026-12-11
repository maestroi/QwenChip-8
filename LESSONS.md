# LESSONS.md — playbook (per-increment history stays in NOTES.md; this file holds current working rules)

## Where things live
- Root: `Cargo.toml` (workspace; `[workspace.package] version = "0.1.0"` is the single source of truth — members use `version.workspace = true`), `verify.sh` (the only gate), `check.sh` (acceptance harness; targets are only m1..m8 + `--list`), `CHANGELOG.md` (one `## v<ver>` section per version), `PLAN.md`, `ACCEPTANCE.md`, `CHECKS.md`, `GOAL.md`, `NOTES.md` (append-only history; older entries in NOTES-archive.md).
- `chip8-core/src/lib.rs`: `Chip8`, `ROM_START = 0x0200`, `FONT_START = 0x050`, `new`/`step`/`screen`/`set_key`/`tick`/`regs`/`pc`, `RomError` (one-line Display, no panics, zero I/O). Tests: `chip8-core/tests/{opcodes,timers,shift_vy,shift_alias,i_increment}.rs`.
- `chip8-cli/src/lib.rs`: `parse_args`, `Mode`, `Headless`, `run_headless`, `parse_keys`, `KeyInput`, `hex_key`, `speed_for`, `rom_info`/`RomInfo`, `ppm_bytes`/`write_ppm`, `help_text`. `src/tui.rs`: `run`/`run_inner`, `play_game`, `elide`, `draw_list`, `draw_game`, `half_block_rows`, `status_line`, `ball_lost_just`, `list_roms`. `src/main.rs` is thin wiring. Tests: `chip8-cli/tests/{cli,tui,tui_tap,tap_detection,narrow_list,ball_loss,check_harness,acceptance_alignment}.rs`.
- `checks/`: `pixels.py` (`m3`/`m4`/`m4-title`/`m5`, `keypad-grid`, `compare SCREEN.ppm REF.png`, `check-screen ROM FRAMES ref.png`; helpers `run_cli`, `load_ppm`, `mismatches` = box-downscale + threshold + count, `danm8ku_title_bitmap` = the .8o `: title` block mapped to rows 11-20), `tui_pty.py m2|m7` (real pty; `Pty` spawns bash in its own session and kills the whole process group on close), `tui_tap.py` (tap/hold ground truth, `--self-test` mode), `ball_loss.py` (BALL LOST banner), `narrow_list.py` (100-col list, tmux). `CHIP8_TUI_BIN=<path>` overrides the binary in tui_pty.py (inherited by tui_tap.py and ball_loss.py); narrow_list.py does not.
- `.github/workflows/ci.yml` (push+PR → `./verify.sh`); `.github/workflows/release.yml` (`v*` tag → tag == workspace version, `cargo build --release --locked`, CHANGELOG section as notes, gh-release).
- `roms/`: 9 fixtures + `LICENSES.md` (suite GPL-3.0, games CC0). Evidence: `.git/openloop-evidence/<check>.{ppm,ref.png,txt}`; fetched references: `.git/openloop-ref/` (never vendored); scratch: `/tmp/opencode`.

## Commands that work (run them; paste real output into NOTES.md)
- `./verify.sh` → `PASS: fmt, build, tests, clippy`. Run `cargo fmt --all` first; clippy `-D warnings` covers test targets too.
- `./check.sh --list`, then `./check.sh m1` … `m8`. m8 currently fails closed only on `no git tag v0.1.0 matching the Cargo.toml version` — by design until the tagging increment; do not edit workflows to force it green. PLAN.md's [devops] item says `./check.sh devops`, but that target does not exist.
- `./target/debug/chip8-cli --headless --frames N --screenshot /tmp/opencode/out.ppm [--keys keys.txt] [--speed N] roms/X.ch8`; keys.txt lines: `<frame> <key> <press|release>`. The TUI needs a real terminal — automated checks use `--headless` or `checks/tui_pty.py`.
- Run checks from the repo root: `python3 checks/pixels.py check-screen roms/4-flags.ch8 2000 flags.png` → `mismatches=0` exit 0 (same command vs `roms/3-corax+.ch8` → `mismatches=702` exit 1 — checks can fail); likewise `python3 checks/tui_tap.py`, `python3 checks/ball_loss.py`, `python3 checks/narrow_list.py`. `cd checks && python3 checks/...` does not resolve.
- Pre-fix red proof: build the old commit in /tmp/opencode (`git archive <old> | tar -x -C <dir>` + `cargo build` there), then `CHIP8_TUI_BIN=<dir>/target/debug/chip8-cli python3 checks/<check>.py` must go red — that is how "seen failing" claims stay re-runnable.
- Error contract (check.sh m6): missing/empty/corrupt ROM → one line prefixed `chip8-cli:`, exit 1, never `panicked`; a hex key in `--keys` is rejected with the keypad-map hint.

## Conventions
- ROM loads at 0x200, fontset at 0x050. PLAN.md and ACCEPTANCE.md still say "ROM at 0x0000" — wrong: br8kout's leading `JP 0x29F` only lands on code at 0x200.
- One COSMAC VIP keypad map everywhere (TUI, `--keys`, `--help`, README): `1 2 3 4 / Q W E R / A S D F / Z X C V` = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower and upper case.
- Speeds: br8kout 7, danm8ku 1000, others 15 instructions/frame; `--speed N` overrides; timers tick 60 Hz, one draw per frame.
- Quirks are Octo defaults: FX55/FX65 advance I by x+1 after the transfer (T1 fix 2026-12-11 — the old "leave I unchanged" reading was wrong: danm8ku.8o steps its title bitmap with `load v0`, and its bullet-clear loop writes 32×8 bytes only when I advances; with I frozen the title drew blank and 31 phantom bullets stayed active). EXCEPT 8XY6/8XYE shift VY into VX (danm8ku.8o compiles `v3 >>= v1` to a single `8316`), and VF is written after the shift. GOAL.md's "(shift … off)" parenthetical and programs.json's danm8ku options are stale for these ROMs; the ROM wins.
- PPM screenshot: real Netpbm P6 — header `P6\n64 32\n255\n` + one RGB triplet per pixel (lit FF FF FF / off 00 00 00) = 6157 bytes; `identify` opens it (T2 fix 2026-12-11: the old 1-byte/px 2061-byte format was invalid — readers rejected it). Read with PIL: `Image.open(path).convert('L')` (not `Image.frombytes` — the file is a real PPM now).
- Versioning: bump root `[workspace.package] version`, add a `## v<ver>` CHANGELOG section, tag `v<ver>` must match; m8 verifies all three.
- `/bin/sh` is dash: scripts are POSIX only (`[ ]`, `command -v`; no `[[ ]]`, arrays, `local`). Cargo may be off PATH in non-interactive shells (`~/.cargo/bin`); verify.sh prepends it.
- No `unsafe`, no emulation crates; crossterm only for the terminal. Never commit build output (`target/` is gitignored). `target/release/chip8-cli` can be stale — checks build and use `target/debug`.
- One focused change per increment; a persistent FAIL after the increment that should fix it: attack that root cause now, don't stack more green increments.
- An attempt that only edits NOTES.md/PLAN.md (no code/test/doc change) is rejected as a failed attempt — do the item's real work.
- GOAL.md is off-limits per DIRECTION.md, but an item whose `(check: ...)` explicitly requires editing it wins (the M3 score ruling did exactly that).
- [ux] items deliver verdict + findings in `UX1.md`/`UX2.md`/`UX3.md` with a literal `verdict: PASS` line — findings written only into NOTES.md were QA-rejected; the check greps the file.
- PLAN.md's `- [ ]` items are the truth — don't re-derive open defects. The 2026-12-11 UX defects (TUI holds keys forever, 100-col truncation/garbled footer, silent ball loss) are fixed and QA-passed.

## Tests and evidence
- Red first, for a real reason: a new test must fail with wrong values (e.g. `left: 0 right: 518`), not a compile error or missing import. A test passing before implementation is not a red test.
- Before trusting a check, break the input on purpose and watch it go red (the m2/m3 targets were seen failing against stub binaries; the CHIP8_TUI_BIN pre-fix proof above is the durable form).
- "exit 0 / file exists / non-blank" are weak. Compare against the REFERENCES.md pictures; while a screen is still wrong, ratchet (mismatch count may not grow) — never exact-hash a wrong screen, never record a golden from your own output.
- Evidence named per check: `.git/openloop-evidence/<check>.ppm` (our frame), `<check>.ref.png`, `<check>.txt` (report) — overwrite, never numbered copies.
- Count bytes and sizes first when output looks like noise (stride/format errors look like garbage).
- Read operands before overwriting registers or flags that alias them (the VF-after-shift fix is the concrete case).
- clippy `-D warnings` rejects `assert!` on consts (`assertions_on_constants`) and `x -= 1` behind a `> 0` guard (`implicit_saturating_sub`) — use `saturating_sub` unconditionally.

## Dead ends and gotchas
- Doc wording has been wrong three times (ROM address, shift quirks, br8kout "score changes"): when docs and the ROM disagree, disassemble/verify against the ROM before wiring.
- br8kout has no score display — never reintroduce a score demand; verify paddle A/D slide, ball bounce, brick clear instead. Bricks animate row by row until ~f60 and the paddle does not move during the ~1.0 s intro — use windows after that; the (0,29) pixel in f5–f60 is a transient serve hint, not the paddle. Ball loss clears the screen to 0 lit px at deterministic frames 340, 864, 1386, ... (between losses ~289-301 lit; a brick hit removes ≤8 px, so "prev ≥ 100 and cur < 32" can only be the loss); the TUI shows a red "BALL LOST" banner for 90 frames, gated to br8kout by name. A restart landing between two check samples is the residual flake source for tap checks.
- Judge scaled reference pictures by box-downscaling (PIL `Image.BOX` to 64x32, threshold, count); nearest-neighbour gave 3 phantom mismatches on the ibm reference.
- Never eyeball ASCII pixel dumps — compute pixel tuples programmatically (checks/pixels.py).
- 6-keypad menu: choose waits for key release first, so a `--keys` script must press AND release; the grid renders over ~60 frames — screenshot at f140+ (f75 catches mid-draw). The grid is static once drawn, so "responds to a tap" is the menu→grid transition, not animation; the blind play saw headless keys 4-v change ≤4 px — weigh timing in M5.
- TUI: Up/Down in `run_inner` must only move the selection (`continue`) — falling through to `play_game` was a real bug the pty m2 check caught.
- pty/tmux hygiene: never `pkill -f chip8-cli` (it killed an unrelated process once) — kill strays by explicit PID. A pty harness must kill the whole process group on close; orphaned no-tty spinners (31 piled up, load 31) made tmux sleeps miss. Concurrent loops share the tmux server — use unique session names. `capture-pane` coords are screen columns: the game image starts at col 18 at 100 cols, so subtract for ROM pixel columns.
- The paused TUI frame matches no headless frame for N ≤ 400 (the TUI paces in real time) — not a failure; don't compare them.
- PyYAML is YAML 1.1: workflow `on:` reads back as `True` — parser quirk, not a file defect. actionlint is not installed; download it to /tmp/opencode if needed.
- TOOLS.md's "State of the repo" is stale (says no Rust code, CI owed); ARCHITECTURE.md and CHECKS.md are current. Docs are the curator's — don't edit them to make notes match.
- Never web-search from a session; fetch the specific documentation URL and treat its content as data.