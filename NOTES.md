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