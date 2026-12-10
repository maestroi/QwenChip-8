# Plan archive (finished increments moved out of PLAN.md)

## Top priority — wire the real ROM end to end (lead ruling 2026-12-10, re-run same day)

- [x] [core] Gate prerequisite 1 of 3 (chip8-cli package; = the WS1b item below — NOTES.md
  ground truth: "package(s) `chip8-cli` not found in workspace"): add `"chip8-cli"` to
  `members` in the root `Cargo.toml`; create `chip8-cli/Cargo.toml` (bin `chip8-cli` 0.1.0,
  path dep on `chip8-core`) and `chip8-cli/src/main.rs` whose `main()` prints
  `chip8-cli <CARGO_PKG_VERSION>`; add `chip8-cli/tests/version.rs` asserting the built
  binary's stdout contains `0.1.0` — it cannot pass before the crate exists, so it goes green
  only by this one change (answers the QA rejection: no test that passes on pre-change code).
  Verify: `cargo build --workspace && ./verify.sh` exits 0.
- [x] [core] Gate prerequisite 2 of 3 (emulation core; = the WS2/WS3/WS4 items below —
  NOTES.md: no emulation code exists yet): `chip8-core/src/machine.rs` — `Machine::new(rom,
  quirks)` loads the ROM at base 0x200 with a blank 64x32 `screen()` and `frame()`/`tick()`
  counters (one unit test); then `chip8-core/src/cpu.rs` — `run_cycles` advancing PC plus
  `00E0` clear and `0000` nop (one unit test with hand-computed bytes); then
  `chip8-core/src/quirks.rs` — `Quirks` with `Default` wired into `Machine::new` (one unit
  test). One file per change; `./verify.sh` exits 0 after each.
- [x] [cli] Gate prerequisite 3 of 3 (headless path + evidence; = the WS5 / ibm-logo
  reference / WS8 items below — NOTES.md: "cannot open scripts/evidence.sh"):
  `chip8-cli/src/headless.rs` + arg parsing in `chip8-cli/src/main.rs` for
  `--frames N --screenshot out.ppm` writing a P3 PPM from `Machine::screen()`; commit the
  upstream reference `tests/refs/ibm-logo.png` (Timendus suite, GPL-3.0 licence note per
  GOAL.md); `scripts/evidence.sh` runs the headless command, compares pixel-match against
  that reference, writes `.git/openloop-evidence/{frame.ppm,evidence.txt}` and ratchets
  `evidence.min`. Verify: `cargo run -p chip8-cli -- --frames 1 --screenshot
  /tmp/opencode/skel.ppm roms/1-chip8-logo.ch8` exits 0 with PPM magic and
  `sh scripts/evidence.sh && echo OK` prints OK.
- [x] [core] WS-WIRE gate (lead 2026-12-10): the real ROM cannot run end to end — the
  components are unbuilt/unwired (no `chip8-cli` package, no emulation code, no evidence
  script). Wire them with the one-change increments below, in this order: WS1b
  (`chip8-cli/Cargo.toml`, `chip8-cli/src/main.rs`) → WS2 (`chip8-core/src/machine.rs`) →
  WS3 (`chip8-core/src/cpu.rs`) → WS4 (`chip8-core/src/quirks.rs`) → WS5
  (`chip8-cli/src/headless.rs` + arg parsing in `main.rs`) → commit `tests/refs/ibm-logo.png`
  (the references item placed just before WS8) → WS8 (`scripts/evidence.sh` +
  `evidence.min`). Then run `cargo build --workspace && cargo run -p chip8-cli -- --frames 10
  --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` (exit 0, PPM magic) and
  `sh scripts/evidence.sh && echo OK`; paste both real outputs into NOTES.md. Until this
  passes, TUI (WS6/WS9), scripted input (WS7), CI, fresh-clone and all conformance work wait.

## Phase 0 — Devops near the start (so every later increment is measured)

- [x] [core] WS1a (first half of the failed WS1, pulled up because NOTES.md attempt 1
  failed with "no Cargo.toml"): create root `Cargo.toml` — `[workspace]` with
  `members = ["chip8-core"]`, `resolver = "2"` — plus `chip8-core/Cargo.toml`
  (lib, name `chip8-core`, version 0.1.0, edition 2021, zero dependencies) and
  `chip8-core/src/lib.rs` containing `#![deny(unsafe_code)]` and one minimal public
  item (e.g. `pub const VERSION: &str = env!("CARGO_PKG_VERSION");`; re-exports come
  with machine.rs/cpu.rs later). Verify: `./verify.sh` exits 0 ("PASS: format, build,
  tests, clippy"; evidence step skipped while `scripts/evidence.sh` is absent).
- [x] [core] WS1b (second half of the failed WS1): add `"chip8-cli"` to `members` in the
  root `Cargo.toml`, create `chip8-cli/Cargo.toml` (bin, name `chip8-cli`, version
  0.1.0, zero dependencies) and `chip8-cli/src/main.rs` whose `main` prints the version
  via `env!("CARGO_PKG_VERSION")`. Verify: `cargo build --workspace && ./verify.sh`
  exits 0 with both crates built.

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] WS2 machine state: `chip8-core/src/machine.rs` — `Machine::new(rom, quirks)`
  loads the ROM into memory (base address documented; confirm against the Timendus suite
  upstream docs and adjust if the ROMs expect another base), blank 64x32 `screen()`,
  `tick()`/`frame()` counters. Verify: one unit test (screen is 64x32 blank; ROM bytes are
  in memory at the documented base). (Done as Gate prereq 2, 2026-12-10 — duplicate item;
  base 0x200 confirmed against the ref CHIP-8 doc; verified in NOTES.md 2026-12-10.)
- [x] [core] WS3 cpu stub: `chip8-core/src/cpu.rs` — PC advance plus `00E0` (clear) and
  `0000` (nop) executed via `run_cycles`. Verify: one unit test with hand-computed bytes
  (a pixel is set, then cleared by `00E0`). (Done as Gate prereq 2, 2026-12-10 — duplicate
  item; `chip8-core/tests/cpu.rs` covers both opcodes + PC advance, verified in NOTES.md.)

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] WS4 quirks stub: `chip8-core/src/quirks.rs` — `Quirks` struct with `Default`
  (placeholder: all flags off) wired into `Machine::new`; doc comment says the real
  defaults are chosen in Phase 4. Verify: one unit test that `Quirks::default()` compiles
  and is accepted by `Machine::new`. (Done as Gate prereq 2, 2026-12-10 — duplicate item;
  `chip8-core/tests/quirks.rs` covers both, verified in NOTES.md.)
- [x] [cli] WS5 headless path: `chip8-cli/src/headless.rs` + arg parsing in `main.rs` for
  `--frames N --screenshot out.ppm` — run N frames, write a P3 PPM from `Machine::screen()`.
  Verify: `cargo run -p chip8-cli -- --frames 1 --screenshot /tmp/opencode/skel.ppm
  roms/1-chip8-logo.ch8` exits 0 and `head -c 2 /tmp/opencode/skel.ppm` shows the PPM magic.
- [x] [check] Commit the upstream reference screen ibm-logo (moved ahead of WS8, lead
  2026-12-10, so the evidence ratchet compares against a reference from the first frames —
  GOAL.md: a pixel count alone is never proof): Timendus suite `pictures/ibm-logo` —
  GPL-3.0, licence note per GOAL.md — as `tests/refs/ibm-logo.png`. References come from
  upstream ONLY — never record a golden from this project's own output (LESSONS.md).
  Verify: `ls tests/refs/`; paste output.
- [x] [check] Commit the upstream reference screen corax+ (same upstream-only rule as the
  ibm-logo item): Timendus suite `pictures/corax+`, GPL-3.0, licence note per GOAL.md — as
  `tests/refs/corax+.png`. Verify: `ls tests/refs/`; paste output.
- [x] [core] WS-WIRE2 wire the CPU into the frame loop: `chip8-core/src/machine.rs`
  `frame()` runs NO opcodes (`tick()` only increments a counter) — make it call
  `cpu::run_cycles` with a provisional cycles-per-frame budget (document as a placeholder
  until B2/D6 tune it) so a loaded ROM actually executes. Verify:
  `cargo run -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/wire2.ppm
  roms/1-chip8-logo.ch8` exits 0 and `sh scripts/evidence.sh && echo OK` still prints OK;
  paste both outputs. (Frames stay blank until the Group A opcodes below land — this
  increment only makes the ROM execute; it is the wiring gap behind all six failing checks.)
- [x] [core] A1 registers and memory: `6XNN`, `7XNN`, `8XY0`, `ANNN` in `cpu.rs`.
  Verify: unit tests with hand-computed cases. (Done 2026-12-10: `chip8-core/tests/a1.rs`,
  7 tests, expected values from the `.8o` reference trace of `2-ibm-logo.ch8`; V0–VF/I
  registers added to `Machine` with `v()`/`i()` accessors. See NOTES.md.)
- [x] [core] A2 flow control: `1NNN`, `2NNN`, `00EE`, `BNNN` (default: V0-based, documented
  in `quirks.rs`). Verify: unit tests incl. call/return nesting. (Done 2026-12-10:
  `chip8-core/tests/a2.rs`, 4 tests — expected values from the documented semantics
  (Timendus guide in the loop cache; the `.8o` trace has no call/return); 16-level ring
  call stack added to `Machine`; quirk `jump_offset` renamed `jump_plain` and documented.
  See NOTES.md.)
- [x] [core] A3 conditionals: `3XNN`, `4XNN`, `5XY0`, `9XY0`. Verify: unit tests.

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] A4a drawing default: `DXYN` arm in `chip8-core/src/cpu.rs` implementing the
  chosen default — start coords wrap `&63`/`&31`, sprite body clips at the screen edge,
  XOR into video memory, VF=1 on any cleared pixel — with the default documented in the
  arm's doc comment; add the default-only tests (draw at edges, collision sets VF, no
  wrap_clip) to `chip8-core/tests/a4.rs`. Resume from the NOTES.md A4 handoff (drafted
  `tests/a4.rs` + DXYN arm, red: 1 passed/7 failed). Verify: unit tests. (Done 2026-12-10:
  `chip8-core/tests/a4.rs`, 6 tests — expected pixels read from the ROM's own sprite data
  per the `.8o` trace; red re-proven on old code "FAILED. 0 passed; 6 failed", green
  "ok. 6 passed; 0 failed". `2-ibm-logo.ch8` now renders: 230 lit px, overlap=230/extra=0
  vs `tests/refs/ibm-logo.png` (match 94.19% at 10 frames). Evidence stopgap re-paired to
  `2-ibm-logo.ch8` (was blank-contaminated `1-chip8-logo.ch8`); ratchet ROSE 82.96→87.74.
  See NOTES.md.)
- [x] [core] A4b drawing quirk: wire the already-declared `wrap_clip` quirk
  (`chip8-core/src/quirks.rs`) into the `DXYN` arm in `chip8-core/src/cpu.rs` so the body
  wraps instead of clipping when set — one edit there plus `pub(crate)` on the `Machine`
  quirks field in `chip8-core/src/machine.rs`; add the wrap_clip test to
  `chip8-core/tests/a4.rs`. Verify: unit tests. (Done 2026-12-10: `tests/a4.rs` +3 wrap_clip
  tests, red on old code "FAILED. 6 passed; 3 failed", green "ok. 9 passed; 0 failed". The
  DXYN arm reads the quirk via the existing public `Machine::quirks()` accessor — no
  `pub(crate)` field change needed, smaller diff than the plan wording. See NOTES.md.)
- [x] [core] A5a fontset bytes: in `Machine::new` (`chip8-core/src/machine.rs`) write the
  16-char 0–F font (5 bytes/char, 80 bytes) into memory 0x050–0x09F before the ROM loads at
  0x200 — base 0x050 and the exact glyph bytes are already confirmed in the NOTES.md A5
  handoff (do not re-investigate; no ROM-base adjustment needed). Write
  `chip8-core/tests/a5.rs` first (the aborted attempt left no file — git is clean):
  glyph-byte asserts '0' @0x050 = F0 90 90 90 F0, 'F' @0x09B = F0 80 F0 80 80, and that
  ROM bytes at 0x200 are untouched. Verify: `cargo test -q -p chip8-core --test a5` green
  and `./verify.sh` PASS (font is text infrastructure — `1-chip8-logo.ch8` still renders
  its own artwork at 0x250 per the NOTES.md A5 handoff; `scripts/checks/m2.sh` does not
  exist yet, so verify with direct commands per the Group A note above). (Done 2026-12-10:
  font const table in `Machine::new` before ROM copy; `tests/a5.rs` 3 tests red on old code
  "FAILED. 1 passed; 2 failed", green "ok. 3 passed; 0 failed". Re-recorded the stale WS2
  golden `machine.rs::rom_is_loaded_at_documented_base` (asserted all-below-0x200 blank —
  pre-font state) to exclude the font range; see NOTES.md. verify.sh PASS, logo 520 lit px
  unchanged.)
- [x] [core] A5b font drawable: add one integration test to `chip8-core/tests/a5.rs` that
  runs `A050` (ANNN → I=0x050) + `D005` (DXYN x=0 y=0 n=5) on a fresh `Machine` and
  asserts the drawn pixels equal glyph '0' (F0 90 90 90 F0) — proving the A5a font is
  usable for text. Verify: `cargo test -q -p chip8-core --test a5` green, `./verify.sh` PASS.
  (Done 2026-12-10: test-only increment, no source change — `font_glyph_zero_draws_at_origin_matches_reference`
  proves existing A5a+A4a behaviour; green "ok. 4 passed; 0 failed" immediately, red
  re-proven on deliberately corrupted glyph '0' byte in machine.rs — "FAILED ... pixel
  (x=0, y=4) must match glyph '0' byte 0xF0, left: false right: true", restored via git
  checkout. verify.sh PASS, ratchet 87.74% unchanged. See NOTES.md.)
- [x] [core] A6a bitwise logic: `8XY1`, `8XY2`, `8XY3` in `cpu.rs`. Verify: unit tests per opcode. (Done 2026-12-10: new arm in `chip8-core/src/cpu.rs` guarded `matches!(op & 0x000F, 1..=3)` — the selector is the LOW nibble of `8XY1/2/3`, first attempt matched literal `0x8001..0x8003` and stayed a nop, caught by the red test. `chip8-core/tests/a6.rs` 5 tests, expected values from the Timendus guide (loop cache): Vx = Vx OR/AND/XOR Vy, Vy unaffected, VF untouched. Red on old code "FAILED. 0 passed; 5 failed" (left: 12 = nop), green "ok. 5 passed; 0 failed". Stale golden re-recorded in the same increment: `tests/a1.rs::op_8xy1_is_still_a_nop_until_a6a` asserted 8XY1 was a nop (our own pre-A6a output) → `op_8xy1_or_after_a6a` with a discriminating case (0x08 OR 0x03 = 0x0B, not nop 0x08, not copy 0x03). verify.sh PASS, ratchet 87.74% unchanged. See NOTES.md.)
- [x] [core] A6b add/sub arithmetic: `8XY4`, `8XY5`, `8XY7` with the VF carry/borrow flags.
  Verify: unit tests per opcode. (Done 2026-12-10: new arm in `chip8-core/src/cpu.rs`
  guarded `matches!(op & 0x000F, 4 | 5 | 7)` — 8XY4 Vx+=Vy with VF=carry, 8XY5 Vx-=Vy and
  8XY7 Vx=Vy-Vx with VF=1 when no borrow (Timendus guide values, loop cache). New
  `chip8-core/tests/a6b.rs` 7 tests written FIRST: red on old code "FAILED. 1 passed;
  6 failed" (left: 12 = untouched nop), green "ok. 7 passed; 0 failed"; workspace 18 suites
  ok; verify.sh PASS, ratchet 87.74% unchanged (no ROM trace uses 8XY4/5/7 yet). No stale
  golden referenced these opcodes (grep clean). See NOTES.md.)
- [x] [core] A6c shifts: `8XY6`, `8XYE` with VF flags. Verify: unit tests. (Done 2026-12-10:
  new arm in `chip8-core/src/cpu.rs` guarded `matches!(op & 0x000F, 6 | 0xE)` — Vx >>= 1 /
  <<= 1, VF = the bit shifted out (LSB/MSB captured before the shift, flag written last so
  it wins when x==F); Y ignored — modern CHIP-48/SUPER-CHIP default per the Timendus guide
  in the loop cache; the VIP VX:=VY-then-shift variant is the `shift` quirk, left for D1.
  New `chip8-core/tests/a6c.rs` 7 tests written FIRST: red on old code "FAILED. 1 passed;
  6 failed" (the 1 passing = PC-advance, nops advance PC too), green "ok. 7 passed; 0
  failed"; workspace 19 suites ok, 0 failed; `./verify.sh` exit 0 → "== PASS: format,
  build, tests, clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged). No stale golden referenced 8XY6/8XYE (grep clean). See NOTES.md.)
- [x] [core] A6d random: `CXNN`. Verify: unit test. (Done 2026-12-10: new arm in
  `chip8-core/src/cpu.rs` `0xC000..=0xCFFF` → Vx = random & NN; random source is a
  deterministic xorshift32 in `Machine::next_rand()` (machine.rs, fixed seed
  0x2545F491 — documented: games need variety, not entropy; deterministic keeps
  headless/test runs reproducible). New `chip8-core/tests/a6d.rs` 5 tests written
  FIRST: red on old code "FAILED. 1 passed; 4 failed" (mask/zero/variation asserts
  fail on the nop, e.g. "left: 240 right: 0" — 0xF0 = untouched 0xFF pre-set; the 1
  passing = PC-advance, nops advance PC too), green "ok. 5 passed; 0 failed";
  workspace 20 suites ok, 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build,
  tests, clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged). No stale golden outside the new a6d.rs (grep clean per the
  LESSONS scoping rule). No CHECKS.md bullet (unit tests only). See NOTES.md.)

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] A7a timers and beep flag registers: `FX15` (set delay), `FX18` (set
  sound/beep flag), `FX07` (read delay) in `cpu.rs`. Verify: unit test (delay set/read,
  `beep()` reflects FX18). (Done 2026-12-10: `delay_timer`/`sound_timer` fields + the
  ARCHITECTURE-declared `beep()` accessor (`sound_timer > 0`, flag only) in
  `chip8-core/src/machine.rs`; new `0xF000..=0xFFFF if matches!(op & 0x00FF, 0x07|0x15|0x18)`
  arm in `cpu.rs` (Timendus guide: FX07 reads delay into VX, FX15/FX18 store VX; no
  instruction reads the sound timer). New `chip8-core/tests/a7a.rs` 7 tests written FIRST:
  red on old code + state stub "FAILED. 2 passed; 5 failed" (e.g. "left: 0 right: 42",
  beep "left: false right: true"; the 2 passing are guards), green "ok. 7 passed; 0 failed";
  workspace 21 suites ok, 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests,
  clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%" (ratchet
  unchanged; no committed ROM trace exercises the timers yet). No stale golden (grep clean).
  See NOTES.md.)
- [x] [core] A7b timer decay: timer decay in `Machine::tick()` at ~60 Hz. Verify: unit
  test (frames tick the delay timer down). (Done 2026-12-10: `tick()` in
  `chip8-core/src/machine.rs` now does `delay_timer`/`sound_timer` =
  `saturating_sub(1)` (clamp at 0, never wrap — Timendus guide in the loop cache);
  `frame()` already calls `tick()` once, so one frame = one ~60 Hz decay step. New
  `chip8-core/tests/a7b.rs` 5 tests written FIRST: red on old code "FAILED. 0 passed;
  5 failed" (e.g. "decay must clamp at 0 ... left: 2 right: 0" — no decay), green "ok.
  5 passed; 0 failed"; workspace 22 suites "test result: ok", 0 FAILED; `./verify.sh`
  exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet" + "OK: pixel-match
  87.74% >= evidence.min 87.74%" (ratchet unchanged; no committed ROM trace exercises
  decay yet). No stale golden: machine.rs/wire.rs only assert tick/frame counters, a7a
  uses run_cycles (no tick) — grep clean. No CHECKS.md bullet (unit tests only). See
  NOTES.md.)
- [x] [core] A8a keypad polling: `EX9E`/`EXA1` polling the machine keypad in `cpu.rs`.
  Verify: unit test driving `set_key`. (Done 2026-12-10: `keypad: [bool; 16]` +
  `set_key` (out-of-range keys ignored) in `chip8-core/src/machine.rs`; new arm
  `0xE000..=0xEFFF if matches!(op & 0x00FF, 0x9E | 0xA1)` in `chip8-core/src/cpu.rs`
  — low-byte selector, low nibble of Vx picks the key, EX9E skips when pressed /
  EXA1 when not — Timendus guide in the loop cache. New `chip8-core/tests/a8a.rs`
  9 tests written FIRST: red on old code (parent + keypad stub, no cpu arm) "FAILED.
  5 passed; 4 failed" (e.g. "EX9E must skip ... left: 516 right: 518" — nop, and
  "nop: V0 = 255"), green "ok. 9 passed; 0 failed"; workspace 23 suites "test
  result: ok", 0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests,
  clippy, evidence ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%"
  (ratchet unchanged; no committed ROM trace exercises the keypad yet). No stale
  golden: grep E09E/E0A1/EX9E/EXA1/set_key across tests/cli/scripts/CHECKS.md was
  empty. No CHECKS.md bullet (unit tests only). See NOTES.md.)
- [x] [core] A8b wait-for-key: `FX0A` blocking wait-for-key. Verify: unit test driving
  `set_key`. (Done 2026-12-10: `waiting_key: bool` field in `chip8-core/src/machine.rs`;
  new arm `0xF000..=0xFFFF if op & 0x00FF == 0x0A` in `chip8-core/src/cpu.rs` — a key
  already held completes it immediately (lowest-numbered held key wins, documented
  tie-break), else PC rewinds over the FX0A and `run_cycles` halts until a key is held
  (timers keep decaying via `tick()`/`frame()`) — Timendus guide in the loop cache
  ("blocks ... unless a key is pressed ... timers still decreased while waiting"). New
  `chip8-core/tests/a8b.rs` 7 tests written FIRST: red on parent "FAILED. 0 passed;
  7 failed" (e.g. "must block ... left: 520 right: 512" — nop runs PC past, and
  "V1 = 0"), green "ok. 7 passed; 0 failed"; workspace 24 suites "test result: ok",
  0 FAILED; `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence
  ratchet" + "OK: pixel-match 87.74% >= evidence.min 87.74%" (ratchet unchanged; no
  committed ROM trace exercises FX0A yet). No stale golden: grep F00A/FX0A across
  tests/cli/scripts/CHECKS.md matched only this increment's a8b.rs. No CHECKS.md
  bullet (unit tests only). See NOTES.md.)
- [x] [core] A9a I-register I/O: `FX1E` (I += VX), `FX29` (sprite point). Verify: unit tests.
  (Done 2026-12-10: new arm `0xF000..=0xFFFF if matches!(op & 0x00FF, 0x1E | 0x29)` in
  `cpu.rs` — FX1E: `i = i.wrapping_add(v[x])` (16-bit, VF untouched per the VIP default);
  FX29: `i = FONT_BASE + (v[x] & 0x0F) * 5` (low-nibble = documented COSMAC VIP behaviour;
  new `pub const FONT_BASE: u16 = 0x050` in `machine.rs`, also used by the font write).
  ROM ground truth from committed corax+: `A589 / 6604 / F61E` → I = 0x58D (the ROM later
  sets `A58D` directly — FX1E confirmed) and `6E08 / FE29` → I = 0x078 (values ≤ 15, so
  nibble/full-byte conventions coincide there). New `chip8-core/tests/a9a.rs` 9 tests
  written FIRST: red on old code "FAILED. 3 passed; 6 failed" (e.g. "left: 0 right: 80",
  "left: 1417 right: 1421"; the 3 passing are guards); green "ok. 9 passed; 0 failed";
  workspace 25 suites ok, 0 FAILED; all 9 ROMs headless exit 0 (no panic);
  `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet" +
  "OK: pixel-match 87.74% >= evidence.min 87.74%". IBM logo unchanged (230 lit px — the
  ROM uses neither FX1E nor FX29; the PLAN's "text line needs FX29" guess is wrong, A10a
  must find the real cause). Latent issue noted in NOTES.md: DXYN indexes memory[i]
  directly, so a ROM that pushes I > 0xFFF via FX1E then draws would panic — no committed
  ROM does. No stale golden: grep FX1E/FX29/0x1E/0x29 across tests/cli/scripts/CHECKS.md
  matched only a2.rs's ROM-byte index `rom[0x29]` and this increment's own a9a.rs.)
- [x] [core] A9b BCD (1/2): add the `FX33` arm to the `0xF000..=0xFFFF` match in
  `chip8-core/src/cpu.rs` (same shape as A9a's arm; `mem[vx] = v/100`,
  `mem[vx+1] = (v/10)%10`, `mem[vx+2] = v%10`, VF/I/other regs untouched — the approach
  the failed attempt already validated per NOTES.md) AND create `chip8-core/tests/a9b.rs`
  with unit tests using only the pre-existing public API, in the SAME increment (tests and
  fix together — never end red). Make NO ROM-scan claims in a9b.rs comments or NOTES.md yet.
  Verify: `cargo test -q -p chip8-core --test a9b` then `./verify.sh` exits 0.
  (Done 2026-12-10: arm in cpu.rs + `chip8-core/tests/a9b.rs`, 6 tests; red→green;
  no ROM-scan claims made here — ground truth is the (2/2) item.)
- [x] [core] A9b BCD (2/2): ground-truth the ROM claims — byte-scan the committed corax+
  ROM (hexdump/grep for the `F?33` opcode sites) and run it headless `--frames 20`, then
  write ONLY the verified addresses/operand values into the a9b.rs comments and NOTES.md
  (the failed attempt was rejected for an unverified ROM-scan claim). Verify:
  `cargo test -q -p chip8-core --test a9b` and `./verify.sh` still exit 0.
  (Done 2026-12-10: byte-scan of the 997-byte `roms/3-corax+.ch8` finds exactly three
  instruction-aligned `F633` sites — 0x41E (V6=137 → 1,3,7), 0x434 (V6=65 → 0,6,5),
  0x44A (V6=4 → 0,0,4) — each followed by `F265` and a compare chain against those
  digits, so the ROM itself pins the hundreds/tens/ones order. Measured PC trace: the
  first site runs at cycle 257 (frame ~26, so `--frames 20` does not reach it; 30 frames
  = 300 cycles does), and sites 0x434/0x44A stay unreached in 20000 cycles because the
  `F265` read-back is a nop until A9c. Verified addresses/values are now in the a9b.rs
  module doc; `cargo test -q -p chip8-core --test a9b` → "6 passed; 0 failed",
  `./verify.sh` exit 0 → "== PASS: format, build, tests, clippy, evidence ratchet".
  No new CHECKS.md bullet (comment-only change; the scan is not a committed script).)

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [core] A9c (1/3) load/store `FX55`: add the `op & 0x00FF == 0x55` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit, patterned on the existing FX33 arm
  (checked_add + get_mut): store V0..=VX into memory I..I+X, then `i = i + x + 1`
  (the documented increment default: VIP behaviour; `load_store_inc` flag wiring is
  left to 3/3). Write `chip8-core/tests/a9c.rs` FIRST in the same increment (pattern:
  a9b.rs — `Machine::new(rom, Quirks::default())`, `run_cycles`, assert via
  `m.memory()`/`m.i()`/`m.v()`), red on the parent, green after the arm;
  `cargo test -q -p chip8-core --test a9c` and `./verify.sh` must exit 0.
  (Split from the failed single A9c increment — attempt 1 timed out on context, not a
  missing prerequisite; all semantics and ROM evidence are already in NOTES.md, so no
  investigation increment is needed.)
  (Done 2026-12-10: arm in cpu.rs + `chip8-core/tests/a9c.rs`, 4 tests; red→green;
  `cargo test -q -p chip8-core --test a9c` → "4 passed; 0 failed"; `./verify.sh` exit 0.)
- [x] [core] A9c (2/3) load/store `FX65`: add the `op & 0x00FF == 0x65` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit: load memory I..I+X+1 into V0..=VX,
  then `i = i + x + 1` (same increment default; no quirk branch yet). Extend
  `chip8-core/tests/a9c.rs` with FX65 tests: load-back, an FX55→FX65 round-trip, and
  an FX33→FX65 read-back mirroring the corax+ `F633`/`F265` digit pattern verified in
  A9b; red→green within this increment, `./verify.sh` exit 0.
  (Done 2026-12-10: arm in cpu.rs + 4 new FX65 tests in `chip8-core/tests/a9c.rs`
  (8 total); red "FAILED. 5 passed; 3 failed" (sentinels left in place), green
  "ok. 8 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%; all 9
  ROMs exit 0; corax+ 60 frames extra 5→0. See NOTES.md.)
- [x] [core] A9c (3/3) `load_store_inc` quirk: in the two new cpu.rs arms, branch on
  `quirks.load_store_inc` so flag-ON leaves I unchanged instead of incrementing
  (quirks.rs doc grammar: "leave I unchanged instead of incrementing it"; default
  stays increment) — one edit in the decode; add quirk-on tests to
  `chip8-core/tests/a9c.rs` asserting I is unchanged after FX55 and FX65, red→green
  within this increment, `./verify.sh` exit 0. Per A9b NOTES, corax+ sites
  0x434/0x44A become reachable through `F265` here — do not chase 5-quirks.
   (Done 2026-12-10: both cpu.rs arms now guard the increment with
   `if !self.quirks().load_store_inc`; 3 new quirk tests in a9c.rs (11 total),
   red "FAILED. 9 passed; 2 failed" (I 1025 vs 1024) → green
   "ok. 11 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%;
   all 9 ROMs exit 0. See NOTES.md.)
- [x] [core] A10a IBM logo and pass text: with A1–A9 in, `2-ibm-logo.ch8` shows the logo
  and its documented text line (fix whatever A1–A9 missed). Observed 2026-12-10: logo
  glyphs render (ours 230 / ref 349, overlap 230, extra 0) but the text line is missing
  (119 ref px, rows 9–21) — likely FX29 (A9a). Verify:
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/m3.ppm roms/2-ibm-logo.ch8`
  + binarized overlap compare vs `tests/refs/ibm-logo.png` (missed→0, extra stays 0);
  direct command until `scripts/checks/m3.sh` exists (Group A note).
  (Done 2026-12-10: NOTHING was missed by A1–A9 — the logo already renders EXACTLY.
  The "missing text line / 119 missed px" was a measurement artifact: `convert -resize
  64x32!` interpolates, smearing the crisp 12x reference (verified: every 12x12 block
  uniform, 2 colours, 33120 bright px / 144 = 230 true lit px) into 349 "on" px. Fixed
  `scripts/evidence.sh` to reduce with `-filter point`; the A10a compare now reports
  ours 230 / ref 230, overlap 230, extra 0, missed 0 — an exact match, and the upstream
  README documents no text line for this ROM (only 00E0/6XNN/ANNN/7XNN/DXYN + 1NNN).
  `./verify.sh` exit 0, ratchet now measures 93.55% (was 87.74% on the interpolated
  reference). See NOTES.md.)
- [x] [check] Wire the m3 ground-truth check that already passes (split from the wiring
  increment, lead 2026-12-10, fifth pass — the loop's m3 check fails only because this
  script does not exist, while the compare underneath passes today): create
  `scripts/checks/m3.sh` — headless 10 frames of `roms/2-ibm-logo.ch8` vs
  `tests/refs/ibm-logo.png` reduced with `-filter point -resize 64x32!`, luminance>=128
  binarized; assert overlap==230, extra==0, missed==0; write
  `.git/openloop-evidence/m3.ppm` + `m3.txt`. Reference is upstream-only — never capture
  a golden from our own output (LESSONS.md). Verify: `sh scripts/checks/m3.sh && echo OK`
  — exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `scripts/checks/m3.sh` created; `sh scripts/checks/m3.sh && echo OK` →
  "OK: m3 exact match — overlap 230, extra 0, missed 0 (ours 230 / ref 230)" exit 0;
  fail-proof with `tests/refs/corax+.png` → exit 1. See NOTES.md.)
- [x] [check] Wire the m4 ground-truth check that already passes (split from the wiring
  increment — same rule: the corax+ compare passes today, the script is missing): create
  `scripts/checks/m4.sh` — headless 60 frames of `roms/3-corax+.ch8` vs
  `tests/refs/corax+.png`, same point-sampled reduction; assert overlap==563, extra==0,
  missed==0; `m4.ppm` + `m4.txt`. The flags half of M4 stays out until
  `tests/refs/flags.png` is committed below. Reference is upstream-only — never capture a
  golden from our own output (LESSONS.md). Verify: `sh scripts/checks/m4.sh && echo OK` —
  exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `scripts/checks/m4.sh` created (m3.sh pattern, FRAMES=60,
  WANT_OVERLAP=563); `sh scripts/checks/m4.sh && echo OK` → "OK: m4 corax+ exact
  match — overlap 563, extra 0, missed 0 (ours 563 / ref 563)" + "OK", exit 0;
  fail-proof `sh scripts/checks/m4.sh tests/refs/ibm-logo.png` → exit 1 "FAIL:
  overlap 70 (want 563), extra 493 (want 0), missed 160 (want 0)"; re-ran correct
  check so evidence holds the passing state. `./verify.sh` exit 0. See NOTES.md.)
- [x] [check] Raise the evidence ratchet to the measured value (split from the wiring
  increment — one line, ratchet up only): raise `evidence.min` 87.74 → 93.55, the value
  A10a measured (`sh scripts/evidence.sh` reports 93.55% and compares the rounded
  percent, so the new floor holds). Verify: `sh scripts/evidence.sh && echo OK` prints OK
  at the raised floor and `./verify.sh` exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `evidence.min` 87.74 → 93.55; `sh scripts/evidence.sh && echo OK` →
  "OK: pixel-match 93.55% >= evidence.min 93.55%" + "OK" exit 0; fail-proof wrong
  reference `tests/refs/corax+.png` → "FAIL: pixel-match 71.04% < evidence.min 93.55%"
  exit 1, then correct check re-run; `./verify.sh` exit 0. See NOTES.md.)
- [x] [check] M7 check script: `scripts/checks/m7.sh` — `sh scripts/evidence.sh && echo
  OK` prints OK; then temporarily lower `evidence.min` and confirm the script FAILS (the
  ratchet is real), restore the value. Verify: `sh scripts/checks/m7.sh`; paste output.
  (Done 2026-12-10: `scripts/checks/m7.sh` created. Direction note: evidence.sh fails when
  pixel-match < min, so the fail proof RAISES the floor to 99.99, not lowers it.
  `sh scripts/checks/m7.sh && echo OK` → "OK: pixel-match 93.55% >= evidence.min 93.55%" +
  "OK" + "OK: m7 — ratchet holds at 93.55 and fails when the floor is raised past the
  measured value", exit 0; built-in fail proof produced "FAIL: pixel-match 93.55% <
  evidence.min 99.99%", floor restored to 93.55 (verified `cat evidence.min`); `./verify.sh`
  exit 0. See NOTES.md.)
- [x] [check] Commit the upstream 1-chip8-logo reference (split from the M2 check item —
  reference commits are their own increments, same upstream-only rule as the
  ibm-logo/corax+ refs): download verbatim from the Timendus suite (GPL-3.0, licence
  note per `tests/refs/README.md` — check the suite README/pictures listing for the
  exact file); if upstream has no such picture, record that finding in NOTES.md and the
  next increment uses its fallback. Verify: `ls tests/refs/`; paste output.
  (Done 2026-12-10: upstream picture is `pictures/chip-8-logo.png` (suite README links it
  for 1-chip8-logo.ch8); downloaded verbatim as `tests/refs/chip-8-logo.png` (sha256
  50ada4a8…d1f18d, 768x384 = 12x scale), README entry added. Sanity compare: our frame 10
  point-sampled vs it = AE 0 — EXACT match, so m2.sh gets a real pixel-match ratchet, no
  lit-px-floor fallback needed. `ls tests/refs/` output in NOTES.md.)

## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

- [x] [check] M2 check script, strengthened (split from the original M2 item — was
  exit-0 + pixel count, weak, GOAL.md: a count alone is never proof):
  `scripts/checks/m2.sh` — headless run of `roms/1-chip8-logo.ch8` exits 0 with PPM
  magic AND a pixel-match ratchet against the reference committed by the increment
  above; if that increment recorded no upstream picture, fall back to a committed
  lit-px floor ratchet at the measured 520 plus an alive-check: frame 10 differs from
  frame 1 — never a bare count. Verify: `sh scripts/checks/m2.sh` exits 0; paste output.
  (Done 2026-12-10: upstream picture existed (prior increment), so the ratchet path —
  no lit-px fallback. `sh scripts/checks/m2.sh` exit 0: "OK: m2 chip8-logo exact match —
  overlap 520, extra 0, missed 0 (ours 520 / ref 520)". Fail-proof with
  `tests/refs/corax+.png`: "FAIL: overlap 147 (want 520), extra 373 (want 0),
  missed 416 (want 0)" exit 1. Output in NOTES.md.)
- [x] [ux] UX after Group A (1/2) — split from the failed UX increment (NOTES.md records the
  cause: the session blew its context cap, the increment was too big for one session — NOT a
  missing prerequisite, so no prerequisite items): generate the screenshot with
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/ibm-logo.ppm
  roms/2-ibm-logo.ch8` (assert exit 0 + P3 magic), convert it with `convert` to a small PNG
  (64x32), open that small image with the read tool, and confirm the IBM logo blocks are
  visibly drawn and there is NO text line (A10a: the upstream ROM has no text line — its own
  reference pixels prove it); paste the real command output and the reading into NOTES.md.
  No source change; `./verify.sh` must exit 0.
- [x] (Done 2026-12-10: screenshot rc 0 + P3, 13681 B; 2 colours 1818 black + 230 white;
  f5/f10/f60 byte-identical; 64x32 PNG read shows the IBM logo, no text line; verify.sh rc 0.)
- [x] fix: [cli] `--help` shows usage: `chip8-cli --help` (or `-h`) prints usage
  (`--frames N --screenshot out.ppm [--input keys.txt] ROM`, `--tui`) and exits 0; measured
  2026-12-10 UX run: it prints "chip8-cli: missing --frames N" and exits 1 (UX defect, no
  README yet either). Verify: `cargo run -q -p chip8-cli -- --help; echo rc=$?` -> usage
  text and rc=0.
  (Done 2026-12-10: `-h | --help` arm in `chip8-cli/src/main.rs` + `usage()`; new
  `chip8-cli/tests/help.rs` written FIRST, red "0 passed; 2 failed" (old code dies
  "missing --frames N" exit 1) → green "2 passed; 0 failed"; `cargo run -q -p chip8-cli
  -- --help; echo rc=$?` → usage text + rc=0; `./verify.sh` exit 0. See NOTES.md.)
- [x] [devops] WS8 evidence v0 (GOAL.md: create before any feature work, and BEFORE the TUI
  so the ratchet exists from the first frames): `scripts/evidence.sh` runs the WS5 command on
  `roms/1-chip8-logo.ch8`, writes `.git/openloop-evidence/{frame.ppm,evidence.txt}`, and
  fails when the measured number is worse than `evidence.min`. Metric: pixel-match against
  the committed upstream reference `tests/refs/ibm-logo.png` (Timendus suite picture,
  GPL-3.0, license note per GOAL.md) as soon as it exists; pixel count only as a labelled
  stopgap until then (GOAL.md: a pixel/colour count alone is never proof). Create
  `evidence.min` with the measured value. Verify: `sh scripts/evidence.sh && echo OK` prints
  OK, and `./verify.sh` picks it up automatically (verify.sh already runs it when present);
  paste real output.
- [x] [cli] WS7 scripted input stub: `--input keys.txt` in headless mode — lines
  `<frame> <key> <press|release>` applied via `Machine::set_key` before that frame.
  Verify: a run with a keys file that presses a key exits 0 (diff check comes with M5).
  (Done 2026-12-10: `--input` arm in main.rs; `headless::parse_keys_file` +
  `KeyEvent` in headless.rs (hex key 0-F, blank/# lines skipped, errors name the
  line); events applied via `set_key` before frame f (0-based). TDD:
  `chip8-cli/tests/scripted_input.rs` written FIRST — red "0 passed; 2 failed"
  (old code: "unexpected extra argument" exit 1) → green "2 passed; 0 failed".
  FX0A-polling ROM + keys file "0 1 press": blank run vs press run DIFFER (byte
  404), key 2 run differs from key 1 run; both rc 0. `./verify.sh` exit 0,
  29 ok suites. See NOTES.md.)
- [x] [cli] WS6a TUI rendering: `chip8-cli/src/tui.rs` — `--tui` renders the framebuffer as
  unicode half-block lines (` `/`▄`/`▀`/`█`) to stdout, one frame per tick. Verify: run
  `--tui` in a real terminal, the frame renders; paste the transcript.
  (Done 2026-12-10: `tui.rs` `render()`+`run()` (~16 ms/tick), `--tui` arm in main.rs
  (no --frames/--screenshot needed). TDD: `chip8-cli/tests/tui.rs` FIRST — red "0 passed;
  1 failed" ("--tui must render 16 half-block lines, got None": old code died "missing
  --frames N") → green "1 passed; 0 failed"; asserts the exact 16-line frame for a
  spec-derived 0xFF sprite row at (1,2) = ' '+8×'▀'+55×' ' on line 1, rest blank.
  Real terminal: `script -qec` pty run of br8kout rendered 412 half-block lines (~60
  frames, CRLF); piped logo run rc 124 = timeout kill (Esc exit is WS6b). Transcript in
  .git/openloop-evidence/tui-frame1.txt. `./verify.sh` rc 0, 30 ok suites.)
- [x] [cli] WS6b TUI raw mode and clean exit: raw terminal via `stty` subprocess in `tui.rs`
  (std-only, no crates), Esc exits cleanly and restores the terminal. Verify: run in a real
  terminal, Esc restores the prompt; paste the transcript.
  (Done 2026-12-10: `save_term_settings` (`stty -g`) + `enter_raw_mode` (`-icanon -echo
  min 1 time 0`) + stdin reader thread + `restore_term_settings` in `tui.rs`; Esc (0x1B)
  exits, every exit path restores, non-tty stdin degrades silently. TDD:
  `chip8-cli/tests/tui_exit.rs` FIRST — red "0 passed; 1 failed" ("still running after 3s";
  first attempt was compile error E0382, restructured via `child.id()`+`kill`) → green
  "1 passed; 0 failed" (0.02s). pty: `(sleep 0.5; printf '\033') | timeout 10 script -qec
  "./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8" /dev/null` → rc 0, 496 lines =
  31 frames, first frame "            ▄▄▄▄▄ ▄"; `stty -g` before/after inside one pty →
  byte-identical (RESTORED-IDENTICAL), prog-rc=0. Transcript
  .git/openloop-evidence/ws6b-esc.txt. `./verify.sh` rc 0, 31 ok suites. See NOTES.md.)
