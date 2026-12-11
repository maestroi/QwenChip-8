# REFERENCES.md — primary docs, test data and known-good traces for CHIP-8

Downloaded by the loop; used as the outside-the-code references for the evidence ratchet
and test-ROM comparisons. All URLs verified reachable 2026-12-11 except where noted.

- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/README.md` — the test suite's own README: what each of the 7 ROMs tests, expected pass/fail screens, cycle counts (e.g. 39 cycles for the logo splash), quirks definitions. The binding description of "all pass" for M4.
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/chip-8-logo.png` — known-good reference image of the 1-chip8-logo splash screen; the reference for the M2/M4 ratchet.
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/ibm-logo.png` — reference image of the 2-ibm-logo expected screen.
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/flags.png` — reference image of the 4-flags "all pass" screen (checkmarks per opcode).
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/master/pictures/quirks.png` — reference image of the 5-quirks active-quirks screen; the quirks test decides the defaults GOAL.md requires.
- `https://raw.githubusercontent.com/JohnEarnest/chip8Archive/master/Readme.md` — the archive README (note capital R): CC0 licensing statement and metadata schema; provenance for br8kout.ch8 / danm8ku.ch8 per roms/LICENSES.md.
- `https://raw.githubusercontent.com/JohnEarnest/chip8Archive/master/programs.json` — per-program metadata registry incl. each game's Octo quirks flags and platform — known-good configuration data for running the games.
- `http://devernay.free.fr/hacks/chip8/C8TECH10.HTM` — Cowgod's Chip-8 Technical Reference: the canonical opcode/instruction table, memory map, fontset bytes. NOTE: http only — https transport fails on this host (verified); kept because it is the single most useful spec file.
- `https://tobiasvl.github.io/blog/write-a-chip-8-emulator/` — Tobias Langhoff's guide: full instruction semantics, the ambiguous-instruction/quirks discussion, the standard fontset and 1234/QWER/ASDF/ZXCV keymap.
- `https://chip8.gulrak.net` — Gulrak's table of opcodes and quirks across CHIP-8/SUPER-CHIP/XO-CHIP (linked from the test-suite README as the quirks overview).
