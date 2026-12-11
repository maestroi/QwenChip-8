# PLAN.md — qwenchip-8 (CHIP-8 emulator, Rust: chip8-core lib + chip8-cli bin)

Ordered increments toward GOAL.md. Each `- [ ]` item is one milestone a user can see or run,
in ACCEPTANCE.md milestone order. A session works on one item until its `(check: ...)` passes —
it may take several sessions; never slice a milestone into internal steps.

Ground rules:
- Evidence rule (GOAL.md, binding): nothing counts as working until a command's real output is
  pasted into NOTES.md. A blank frame, a colour count, or a passing note is never proof.
- Golden data lives under `$(git rev-parse --git-dir)/openloop-evidence/`; the ratchet number in
  `evidence.min` may only rise. ROMs stay in `roms/` per `roms/LICENSES.md`; never commit new
  binaries. No `unsafe`, no external emulation crates, std-only, offline builds.
- `- [ ] fix: ...` items are added ad hoc only when a check belonging to an already-closed
  milestone fails or is weak, and only for that one failing/weak check. They are never
  pre-planned internal steps.

## 1. Walking skeleton — the thinnest path through every module, end to end

Thinnest path: ROM bytes → chip8-core (`quirks.rs` defaults, `mmu.rs` memory/fontset/stack/
keypad/timers, `cpu.rs` fetch-decode-execute, `lib.rs` Machine glue) → chip8-cli (`main.rs`
arg parse → `headless.rs` PPM; `script.rs` and `tui.rs` exist and are wired) → the user sees a
64x32 PPM image, and `--tui` draws the framebuffer and quits on Esc. Every module in
ARCHITECTURE.md exists, compiles, and sits on one runnable path from input to what the user
sees, with the thinnest possible emulation behind it.

- [ ] [checks] Measurement harness for every ACCEPTANCE.md milestone: `scripts/check.sh` with subcommands `skeleton`, `m1`…`m6`, and `all`; each runs its milestone's real check and fails closed until the milestone passes, so progress is measured, not claimed; creates the golden-store dir `$(git rev-parse --git-dir)/openloop-evidence/` and names its evidence files `<check>.png` / `<check>.ref.png` / `<check>.txt` (LESSONS.md); the suite's reference pictures from REFERENCES.md are downloaded there as the `<check>.ref.png` references (check: `sh scripts/check.sh all` exits non-zero and lists all seven checks as pending/failing)
- [ ] Skeleton: the product runs end to end — `Machine::new/set_quirks/key/tick/beep/framebuffer` over quirks.rs/mmu.rs/cpu.rs/lib.rs, and main.rs/headless.rs/script.rs/tui.rs in chip8-cli; `roms/1-chip8-logo.ch8` loads, executes, and `--frames N --screenshot out.ppm` writes a viewable 64x32 PPM; `--tui` draws it and exits on Esc; `--input keys.txt` parses frame-numbered key events (check: `sh scripts/check.sh skeleton`)

## 2. MVP — real programs run and the user sees real output

- [ ] M1 Workspace exists and builds: root Cargo.toml with members chip8-core + chip8-cli; the gate is green (check: `./verify.sh` prints cargo/rustc versions then "PASS: fmt, build, tests, clippy" and exits 0)
- [ ] M2 Headless screenshot mode: a real program runs with no terminal and no window and the user sees its screen as an image (check: `sh scripts/check.sh m2` — runs `target/debug/chip8-cli --frames 600 --screenshot out.ppm roms/1-chip8-logo.ch8`, exits 0, writes a 64x32 PPM; non-blank alone is NOT the criterion (GOAL: a blank frame or colour count is never proof) — the frame is pixel-compared against the suite's reference picture `pictures/chip-8-logo.png` (REFERENCES.md), stored as `<check>.ref.png`, and the match number ratchets upward; the logo must be visible, not merely "some pixels set")
- [ ] M3 Evidence ratchet in place: `scripts/evidence.sh` runs from `verify.sh`, saves `frame.ppm` + `evidence.txt`, and ratchets a match number that may only rise (check: `sh scripts/check.sh m3` — `sh scripts/evidence.sh` exits 0, writes `$(git rev-parse --git-dir)/openloop-evidence/frame.ppm` + `evidence.txt`, the `evidence.min` value and pasted output appear in NOTES.md)
- [ ] [devops] CI pipeline, fresh-clone build, versioning (moved below M1–M3: its check runs `./verify.sh`, which cannot pass before the workspace and gate exist): workspace version 0.1.0 in root Cargo.toml, `Cargo.lock` committed, `target/` added to `.gitignore` (TOOLS.md: stale artifacts from aborted runs sit in `target/` and are currently committable), `.github/workflows/ci.yml` running `./verify.sh` on push/PR, and an offline build proven from a fresh clone (check: `git clone -q . /tmp/opencode/fresh && sh -c "cd /tmp/opencode/fresh && ./verify.sh"` exits 0)
- [ ] [ux] Tester run #1 after the M1–M3 group: a tester clones the repo, builds, runs `./verify.sh`, produces and opens the headless screenshot PPM of a test ROM, and reports what the product does like a user (check: tester's real command output and observations pasted into NOTES.md)

## 3. Deepening — correctness and completeness, milestone by milestone

- [ ] M4 All 7 Timendus test ROMs render their documented "all pass" output (check: `sh scripts/check.sh m4` — per-ROM headless run compared to a golden frame hash recorded once per ROM; `6-keypad` driven by scripted input; `7-beep` verified via the beep flag; all seven match, output pasted in NOTES.md. Golden rule (LESSONS.md): a ROM's golden hash is recorded only after its screen was compared against the suite's documented reference picture (`pictures/*.png`, REFERENCES.md) and shows no failure mark (✗/cross/ERR); until a ROM's frame matches its reference the check is a ratchet — pixel-match against the reference may not grow — and a screen with failure marks never becomes a golden)
- [ ] M5 A real game runs with scripted input (check: `sh scripts/check.sh m5` — `chip8-cli --input keys.txt roms/br8kout.ch8`: the title frame and a later frame after paddle moves/shot DIFFER, are non-blank, and match recorded golden frames; danm8ku.ch8 likewise)
- [ ] [ux] Tester run #2 after the M4–M5 group: a tester runs the scripted game headlessly, opens the title frame and the later gameplay frame, compares them against the goldens, and reports whether gameplay visibly happened (paddle moves, bricks/bullets move) (check: tester's report and pasted frame-comparison output in NOTES.md)

## 4. Playable in the intended frontend

- [ ] M6 Terminal play — headless proxy check; the real proof is the `[ux]` run below, since only a person can confirm a game plays in a terminal (check: `sh scripts/check.sh m6` — 1234/QWER/ASDF/ZXCV keymap unit test; a timed headless danm8ku run whose frames differ over time at the ~60 Hz / ~500–700 instructions/s budget; the TUI run under a pty harness exits cleanly on Esc)
- [ ] [ux] Tester run #3 after M6: a tester plays over SSH — `chip8-cli --tui roms/danm8ku.ch8` and `roms/br8kout.ch8`: unicode half-block rendering, the real 12-key layout, ~60 Hz feel, clean Esc exit (check: tester's session notes and pasted commands in NOTES.md)

## 5. Polish and exact conformance (last)

- [ ] Polish: exact conformance — all 35 opcodes and all 6 quirks individually exercised, quirks defaults audited against `5-quirks`, evidence ratchet raised to its final value, README/usage docs, clippy `-D warnings` clean (check: `./verify.sh` exits 0 including the evidence ratchet, and the `evidence.min` number equals the recorded maximum)

Done = M1–M6 each pass with real command output pasted into NOTES.md (ACCEPTANCE.md verdict rule).
