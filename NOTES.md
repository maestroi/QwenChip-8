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
