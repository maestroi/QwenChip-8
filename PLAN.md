# PLAN.md — CHIP-8 emulator (see GOAL.md, ACCEPTANCE.md)

How every increment works:
- One `- [ ]` = one focused change a small model can finish and verify in ~10 minutes (one file, or one failing test made to pass). Never a whole subsystem.
- Before ticking a box, run the stated verify command and paste its real output into NOTES.md (GOAL.md evidence rule — a note or a passing claim is not proof).
- Checks exist before feature work: `scripts/evidence.sh` reports per-milestone status and flips SKIP/FAIL → PASS as reality changes. Progress is measured, not claimed.
- ROMs live in `roms/` and are committed on purpose (HINTS.md §1 human ruling: do NOT gitignore `roms/` — the checks and the CI fresh-clone build rely on the tracked ROMs, and an ignored tracked file gets untracked at the next loop start); each ROM's source + licence is in `roms/LICENSES.md`. No `unsafe`, no external emulation crates; std-only for terminal/image code.
- A blank frame or colour count alone proves nothing: every frame check compares against a reference and ratchets the match percentage in `evidence.min` (raise it, never lower it). Liveness = frame-after-scripted-input ≠ frame-before.

Milestones (ACCEPTANCE.md): M1 builds · M2 test ROMs pass · M3 game runs · M4 terminal play · M5 headless screenshot.

## Phase 0 — Measure first: checks and harness (before any feature work)

- [x] 1. Add `target/` to `.gitignore` — that one line only; HINTS.md §1 (human ruling) forbids ignoring `roms/`, so the old verify's `roms/x.ch8` check is dropped. Verify: `git check-ignore -q target && echo ok`.
- [x] 2. Create `NOTES.md`: template listing M1–M5 with empty evidence sections (real output gets pasted per increment below).
- [x] 3. Scaffold the cargo workspace: root `Cargo.toml` (workspace, version `0.1.0`), `chip8-core/src/lib.rs` (`Chip8::new()`: 4096-byte memory, PC starts at 0x200) + one unit test. Verify: `./verify.sh` exits 0.
End-to-end wiring order (no real ROM can run until this chain lands; do these before any Phase 1 opcode work): 3a (`chip8-cli/src/main.rs`) → 5 (`tests/fixtures/draw.ch8`) → 6 + 6a (PPM read/write + `--compare` in `chip8-core`) → 7 (`chip8-cli --frames 60 --screenshot out.ppm tests/fixtures/draw.ch8` integration test) → 8 + 8a (`scripts/evidence.sh` + ratchet, wired into `verify.sh`). Proof of the whole chain: `./verify.sh` exits 0 and `bash scripts/evidence.sh` exits 0 printing SKIP lines for M2–M4.

- [ ] 3a. Add `chip8-cli` to the workspace: `chip8-cli/src/main.rs` stub + one arg-parse unit test. Verify: `./verify.sh` exits 0. → **M1 check turns green.**
- [ ] 4. `[devops]` CI: `.github/workflows/ci.yml` clones the repo fresh and runs `./verify.sh` on push/PR. Verify: workflow file committed.
- [ ] 4a. `chip8-cli --version` prints `0.1.0`. Verify: `cargo run --bin chip8-cli -- --version` prints `0.1.0`.
- [ ] 5. `[check]` Commit a hand-written fixture ROM `tests/fixtures/draw.ch8` (self-authored, ~30 bytes: CLS, draw one sprite, loop) so headless checks are testable from a fresh clone with no downloaded ROMs. Verify: `xxd -l 16 tests/fixtures/draw.ch8` shows instruction bytes only; file is tracked.
- [ ] 6. PPM read/write in `chip8-core` (std-only). Verify: unit test round-tripping a tiny PPM.
- [ ] 6a. Frame compare: `chip8-cli --compare a.ppm b.ppm` printing pixel-match percentage. Verify: unit test on two tiny PPMs (identical → 100%, one pixel off → <100%).
- [ ] 7. `[check]` M5 headless: `chip8-cli --frames 60 --screenshot out.ppm tests/fixtures/draw.ch8` exits 0 and writes a 64x32 P6 PPM (blank frame acceptable at this stage — M5 is about the flag, not emulation). Verify: integration test runs the binary, checks exit code + PPM header.
- [ ] 8. `[check]` `scripts/evidence.sh` status: prints one status line per milestone (M1 runs `./verify.sh`; M5 runs the headless screenshot; M2/M3/M4 print SKIP while their ROMs/artifacts are absent). Wire it into `verify.sh`. Verify: paste `bash scripts/evidence.sh` output (SKIP lines now, exit 0).
- [ ] 8a. `[check]` `evidence.min` ratchet: `evidence.sh` saves `frame.ppm` + `evidence.txt` into `$(git rev-parse --git-dir)/openloop-evidence/`, compares frames via `--compare`, exits non-zero only when a result is worse than `evidence.min`. Verify: both files exist in the evidence dir; `bash scripts/evidence.sh` exits 0.
- [ ] 9. `[check]` M2 test-ROM check in `evidence.sh`: for each test ROM present in `roms/`, run it headless for a fixed frame count and compare the final frame to `roms/ref/<name>.ppm`, ratcheting the match; SKIP loudly when the ROM or reference is missing. Verify: paste output showing SKIP for all six ROMs.
- [ ] 10. `[check]` M3 game check in `evidence.sh`: run the game with and without `--input keys.txt`, assert frame-after ≠ frame-before and non-blank, compare to golden, ratchet. SKIP until the game ROM exists. Verify: paste output showing SKIP.
- [ ] 11. `[check]` M4 check in `evidence.sh`: keymap unit test exists and passes (1234/QWER/ASDF/ZXCV → keys 0–F) and `--tui` appears in `--help`. It is RED now; increment 44 turns it green. Full playability is judged by the `[ux]` increments, never by this check alone.

## Phase 1 — Core emulation (`chip8-core`; each item: write the failing unit test first, then make it pass)

- [ ] 12. ROM loading: `Chip8::load(bytes)` copies the program into memory, PC = 0x200. Verify: unit test.
- [ ] 13. Fontset: load the standard 5x4 font at 0x050. Verify: unit test asserting font bytes at known addresses.
- [ ] 14. Fetch/decode skeleton + `00E0` CLS. Verify: unit test (screen cleared).
- [ ] 14a. `00EE` RET + call stack. Verify: unit test.
- [ ] 15. Jumps/calls: `1nnn`, `2nnn`, `Bnnn` (jump-with-offset quirk flag wired later). Verify: unit tests.
- [ ] 16. Compares: `3xNN`, `4xNN`, `5xy0`, `9xy0` (skip if/does not equal). Verify: unit tests.
- [ ] 17. Registers: `6xNN`, `7xNN` (no carry), `8xy0` (set). Verify: unit tests.
- [ ] 18. Logic: `8xy1`/`8xy2`/`8xy3` (OR/AND/XOR). Verify: unit tests.
- [ ] 18a. Arithmetic: `8xy4` (add, carry in vF), `8xy5` (subtract, borrow in vF). Verify: unit tests.
- [ ] 18b. Shift: `8xy6`/`8xy7`/`8xyE` with the shift quirk flag (default per Timendus suite). Verify: unit tests covering both quirk settings.
- [ ] 19. Index: `Annn` (set I), `Fx29` (font sprite pointer). Verify: unit tests.
- [ ] 20. Random: `CxNN` with a seedable RNG so it is testable. Verify: unit test.
- [ ] 21. Draw: `Dxyn` sprite XOR with collision flag in vF, wrap/clip quirk flag. Verify: unit test rendering a known sprite into the framebuffer.
- [ ] 22. Keys: `Ex9E`/`ExA1` skip-if-key-down. Verify: unit tests.
- [ ] 22a. `Fx0A` wait-for-key (blocks on key state + timer). Verify: unit test.
- [ ] 23. Timers: `Fx07` delay read, `Fx15` delay write, `Fx18` beep flag (tracked, no sound — non-goal). Verify: unit tests.
- [ ] 23a. 60 Hz tick decrementing delay + beep timers. Verify: unit test.
- [ ] 24. `Fx1E` (I += VX), `Fx33` BCD split into hundreds/dec/units. Verify: unit tests.
- [ ] 25. `Fx55`/`Fx65` load/store V0..VX with the increment quirk flag (both settings tested). Verify: unit tests.
- [ ] 26. Quirks struct: five configurable flags (shift, load/store increment, jump-with-offset, vF reset, wrap/clip), defaults = Timendus test-suite values. Verify: per-quirk unit test flipping behaviour.
- [ ] 27. Run loop: `step()` + `run_frames(n)` with timer ticks; integration test: the fixture ROM produces a non-blank frame after N frames (M5 screenshot now shows real pixels). Verify: `cargo test` + `./verify.sh`.

## Phase 2 — CLI: scripted input

- [ ] 28. `--input keys.txt` parser: parse lines of "frame number + key press/release" into events. Verify: unit test on the parser.
- [ ] 28a. Apply parsed input events at the right frame while running. Verify: unit test that an event applies at its scripted frame.
- [ ] 29. CLI wiring: ROM path argument, clean error + non-zero exit when missing. Verify: run the binary with a missing ROM path → error message + non-zero exit.
- [ ] 29a. Integration test: run the binary with `--input` on the fixture ROM and assert the frame changed. Verify: `./verify.sh`.

- [ ] 30. `[ux]` Tester: fresh clone → `./verify.sh` green, headless screenshot of the fixture ROM (non-blank), `bash scripts/evidence.sh` runs; paste outputs and report anything that does not behave like a real product.

## Phase 3 — Test ROMs (M2)

- [x] 31. (Landed by the committed repo — HINTS.md §1: ROMs are committed on purpose, do not re-download or gitignore.) The six Timendus chip8-test-suite ROMs are in `roms/` (1-chip8-logo … 7-beep), GPL-3.0, sources + licences recorded in `roms/LICENSES.md`. Verify passed: `ls roms/` lists them; LICENSES.md entries complete.
- [ ] 32. Record reference frames: run each test ROM headless, visually confirm its documented "all pass" screen (ACCEPTANCE.md descriptions), save `roms/ref/<name>.ppm` once; ratchet starts here. Verify: six reference files exist; `evidence.sh` M2 no longer SKIPs.
- [ ] 33. IBM logo ROM passes: run `evidence.sh` for it; fix any failing opcode with its own unit test; ratchet to 100% match. Verify: paste real evidence output into NOTES.md.
- [ ] 34. corax+ opcodes ROM passes (same loop: run → fix failing opcode with a test → ratchet).
- [ ] 35. flags ROM passes (same loop).
- [ ] 36. quirks ROM passes — confirms the default quirk settings from increment 26.
- [ ] 37. keypad ROM passes (drives the `Ex9E`/`ExA1`/`Fx0A` paths with scripted input).
- [ ] 38. beep ROM passes (asserts the beep flag is set — no sound output).
- [ ] 39. `[ux]` Tester: run all six test ROMs headless, eyeball each pass screen against the ROM's documented result, run `bash scripts/evidence.sh`, paste outputs and report discrepancies.

## Phase 4 — Game (M3)

- [x] 40. (Landed by the committed repo — HINTS.md §1.) Games already in `roms/`: `br8kout.ch8`, `danm8ku.ch8` (CC0, from the CHIP-8 Archive via JohnEarnest/chip8Archive; sources in `roms/LICENSES.md`). Lead ruling: `danm8ku` (bullet-hell shooter) is the M3 game — the closest freely licensed shooter already committed; `br8kout` is the fallback if its scripted play misbehaves. GOAL's "Space Invaders-style or Snake" is satisfied by the committed shooter per HINTS precedence; no download needed.
- [ ] 41. Title screen: run headless, assert non-blank and matching the expected description (title text, invader rows mid-screen / ship near bottom, or snake + score); record golden frame, raise ratchet. Verify: paste evidence output.
- [ ] 42. Scripted play: write `keys.txt` (moves + a shot), run with `--input`; gameplay frame ≠ title frame, non-blank, matches golden. Verify: `evidence.sh` M3 green; paste output.
- [ ] 43. `[ux]` Tester: run the game headless with scripted input, confirm the frame visibly changed and looks like the game, report.

## Phase 5 — Terminal play (M4)

- [ ] 44. Keymap module: 1234/QWER/ASDF/ZXCV → CHIP-8 keys 0–F. Verify: unit test (turns the M4 check in increment 11 green).
- [ ] 45. TUI renderer: frame → unicode half-block string (▀▄█ + spaces, 64x32 screen). Verify: unit test mapping a known frame to expected rows.
- [ ] 46. TUI loop: raw terminal via `stty` spawned with `std::process::Command` (std-only, no `unsafe`, no crates); run at ~60 Hz with timer ticks, render frames, restore the terminal on exit. Verify: manual smoke run — screen renders, terminal restored.
- [ ] 46a. TUI input: read stdin keys, exit cleanly on Esc. Verify: `cargo test` + manual smoke run — keys respond, Esc exits.
- [ ] 47. `[ux]` Tester: `chip8-cli --tui roms/<game>.ch8` over SSH — screen renders with half-blocks, keys respond, speed feels right (~60 Hz, not sped up/slowed), Esc exits cleanly; paste what was observed and report.

## Phase 6 — Done, measured

- [ ] 48. Raise `evidence.min` to final values; `bash scripts/evidence.sh` shows M1–M5 all PASS on real ROMs with real frame comparison; paste the full output into NOTES.md; final `./verify.sh` exits 0.
