# NOTES.md

## 2026-12-11 skeleton session

- **ROM load address is 0x200, not 0x0000 as PLAN.md claims.** Evidence (disassembly
  of the fixtures themselves): `br8kout.ch8` (199 bytes) begins `12 9F` = `JP 0x29F`;
  with the file at 0x0000 that address is empty memory, but at 0x200 offset 0x9f
  decodes as a real main loop:
  `029f: 6d1e LD V13,1e / 02a1: 6c1e LD V12,1e / ... / 02b7: e0a1 SKNP V0 / 02b9: 223b CALL 23b`
  (key hex 7 → `ADD V13,fc` = paddle left; 02bb: key hex 9 → `ADD V13,04` = paddle
  right — matches GOAL's "keys 7 and 9 slide the paddle" = A/D). Likewise
  `1-chip8-logo.ch8` does `A250` (LD I,0x250) onto sprite data at file offset 0x50,
  and `2-ibm-logo.ch8` does `A22A` onto data at offset 0x2A — both only resolve at
  0x200. ARCHITECTURE.md updated with the layout (fontset 0x050, ROM 0x200);
  PLAN.md left for the loop to correct.
- Bootstrap committed: workspace + stub `chip8-core`/`chip8-cli` (step is a no-op);
  `./verify.sh` green. Dead-code allow on the Chip8 struct is temporary scaffolding
  for the stub and goes away when `step` lands.
### Same session, continued (core + CLI + TUI)

- Core implemented (full opcode set, quirks off): 14 opcode tests + 1 timer test,
  each red against the stub first (wrong values, e.g. `left: 0 right: 518`).
  `tick()` added to the interface (ARCHITECTURE.md updated) because the frontend
  must drive the 60 Hz timers and core owns the timer state.
- Skeleton check (PLAN.md, run for real):
  `./target/debug/chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8`
  → exit 0; header bytes `P6\n64 32\n255`; 288 lit pixels render as rows of bricks,
  a ball and a paddle (frame saved as `.git/openloop-evidence/skeleton.ppm`).
- Ground truth found today (beyond the weak skeleton check): 2-ibm-logo headless
  vs the loop-fetched reference `.git/openloop-ref/ibm-logo.png` — box-downscale
  the 12x reference to 64x32, threshold, count mismatches: **0 of 2048**, exit 0.
  Deliberately wrong input (1-chip8-logo screen) → `mismatches: 546`, exit 1.
  Bullet added to CHECKS.md (`ibm-reference`). Evidence: `.git/openloop-evidence/
  ibm-reference.ppm` + `ibm-reference.ref.png`.
- Dead end: the first comparison used nearest-neighbour resize and reported 3
  mismatched pixels — resampling artefact of the scaled reference, not an
  emulation error; box filtering gives the exact match. Judge scale images by
  box-downscaling, never nearest-neighbour.
- TUI (crossterm): pty smoke tests — list shows all 9 ROMs, `q` exits 0 with
  cursor shown and screen cleared; game view draws half-blocks + status line
  `A D   P pause  Esc back/quit`, Esc returns to the list. Real pty output:
  `exit status: 0 / cursor shown on exit: True / screen cleared on exit: True`.
- Gotcha: `pkill -f chip8-cli` matched an unrelated process's command line and
  killed it — kill stray processes by explicit PID only.

## 2026-12-11 [checks] session

- **8XY6/8XYE must shift VY into VX (original CHIP-8 semantics).** danm8ku.8o
  compiles `v3 >>= v1` to a single `8316` and needs v3 = v1 >> 1; with the
  classic VX-only reading the ship draws at stale-register garbage and the game
  is unplayable (no ship, no WASD motion — observed). flags/corax+ cannot
  distinguish the readings (every shift there has X == Y), so their reference
  screens still match. tests/shift_vy.rs seen red first (v3=3, expected 7);
  VF written after the shift (aliasing, tests/shift_alias.rs). Commits
  1106140 + 912fc11. GOAL.md's "(shift ... off)" parenthetical contradicts the
  ROM itself; programs.json's danm8ku options are stale for this game.
- **The harness caught a real TUI bug**: run_inner's Up/Down arms fell through
  to play_game — arrow keys started the game instead of only moving the
  selection. The pty m2 check was red first on the old code; fixed with
  `continue` (commit 1434be3).
- **6-keypad menu mechanics** (source + disassembly): menu-choose does
  waitKeyRelease first, so a held selection key blocks the jump — the keys
  script must press AND release; version text draws at (50,27)/(58,27) (menu
  rows 27-30); the Ex9E test XOR-toggles a 7x6 cursor at the ROM's own
  keypad-coordinates table positions (read the table from the binary in the
  check); grid renders over ~60 frames and one key cycle is ~43 frames at
  15 inst/frame — screenshots too early catch mid-draw (first 16-key run at
  f75 showed partial cursors; f140 is stable, f140==f200).
- **br8kout has no score display**: the game's own breakout.gif (53 frames,
  chip8Archive src/br8kout/) shows only bricks/ball/paddle, and frame scans
  f10-f2000 find no digit-like pixels. ACCEPTANCE M3's "score changes" is
  unsourced; m3 verifies paddle A/D slide (x30-35 -> x18-23/x42-47 in 20
  frames), ball bounce (3 y-reversals, f80-f340) and brick clear (288->162 px
  in rows 0-15, f200->f900) instead. Bricks animate in row by row until ~f60 —
  use windows after that.
- Dead ends: eyeballed ASCII pixel dumps keep misreading rows — always compute
  pixel tuples programmatically. The (0,29) pixel in br8kout f5-f60 is a
  transient serve hint, gone by f100 — don't count it as paddle.
- [qa] ./verify.sh -> "PASS: fmt, build, tests, clippy", exit 0. ./check.sh --list -> m1..m8; targets m1-m7 all pass on real runs (m2/m7 pty TUI, m3 paddle 30->18/42 + 3 ball reversals + bricks 288->162, m4 title/key-start/WASD/bullets 4->44px, m5 ibm/corax/flags mismatches=0 vs fetched refs + keypad 672px, m6 headless contract incl. one-line error); m8 fails closed ("FAIL: no .github/workflows/ci.yml") by design until [devops]. | CHECKS.md commands re-run: ibm mismatches: 0 exit 0; flags-reference mismatches=0; corax-reference mismatches=0; wrong input (corax screen vs flags.png) -> mismatches=702 exit 1 as claimed; keypad-grid ok 672px none outside; shift_vy/shift_alias tests 5+2 pass (8XY6/8XYE VY-shift + VF-after-shift fix real). | TUI in tmux (100x40, from a text-full screen): list shows all 9 ROMs with title+how-to; Down moves the selection without starting a game (arrow-fix confirmed in a real terminal); Enter starts IBM Logo, screen centred with a constant 18-column offset and rows matching the headless render row-for-row, status line "1 2 3 4 Q W E R A S D F Z X C V   P pause  Esc back/quit"; a keypress toggles pixels; Esc returns to the list, Esc in the list quits to a clean prompt, `echo ok` shows ok. Evidence image (ibm-reference.ppm, rendered via PIL since the openloop png tool choked on its valid 2061-byte P6) shows the letters IBM in white on black, matching the fetched reference.

