# REFERENCES.md — primary docs and known-good sources for this target

All URLs verified HTTP 200 on 2026-12-10 (the harness downloads only https; the old
http://devernay.free.fr link was skipped every session — the web.archive.org snapshot
below replaces it).

- https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/README.md `README.md` — the suite's own documentation: per-test opcode semantics tables, pass-screen descriptions, quirk definitions; the primary reference for every M4 check.
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/flags.png `flags.png` — the suite's documented 4-flags HAPPY/CARRY/OTHER pass screen; ground truth for re-verify 2.12a-1/2 (the stale-golden measurement).
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/quirks.png `quirks.png` — the suite's documented 5-quirks result screen; the reference the row-4 fix chain ratchets against (durable local copy: roms/ref/quirks-ref.png).
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/quirks-platform.png `quirks-platform.png` — the documented quirks platform-menu screen (pins the golden-quirks menu check).
- https://web.archive.org/web/20261120012149/http://devernay.free.fr/hacks/chip8/C8TECH10.HTM `C8TECH10.HTM` — Cowgod's CHIP-8 Technical Reference (archived snapshot): the opcode/instruction set and 4x5 font table chip8-core implements.
- https://chip8.gulrak.net — Gulrak's CHIP-8 opcode/quirks table (referenced by the suite README); cross-check of quirk dimensions.
- https://raw.githubusercontent.com/JohnEarnest/Octo/gh-pages/Readme.md `Readme.md` — Octo reference emulator documentation; quirk/timing comparison point.
- https://raw.githubusercontent.com/JohnEarnest/chip8Archive/master/Readme.md `Readme.md` — the CC0 CHIP-8 game archive readme; source of roms/br8kout.ch8 and roms/danm8ku.ch8 (M7).
