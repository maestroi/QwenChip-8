# REFERENCES.md — primary documentation and known-good references

All URLs below were verified reachable 2026-12-11 (except the four `pictures/`
PNGs, which are linked from the verified suite README). These are the external
references for the ratchet comparisons in M2/M3 — never record a golden from
our own output while the screen is still wrong.

- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/README.md` — the test suite's own README: per-test expectations, cycle counts (39 for the logo, 20 for IBM), and exact per-opcode pass criteria for every ROM in `roms/` (M2/M3 authority)
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/chip-8-logo.png` — known-good reference image for `roms/1-chip8-logo.ch8` (M2 ratchet target)
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/ibm-logo.png` — known-good reference image for `roms/2-ibm-logo.ch8` (M2 ratchet target)
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/corax+.png` — known-good reference image for `roms/3-corax+.ch8` (M3 ratchet target)
- `https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/flags.png` — known-good reference image for `roms/4-flags.ch8` (M3 ratchet target)
- `https://raw.githubusercontent.com/JohnEarnest/chip8Archive/master/Readme.md` — chip8Archive README: source of `br8kout.ch8` / `danm8ku.ch8`, CC0 licensing basis (M5–M7)
- `https://chip8.gulrak.net` — Gulrak's CHIP-8 variant opcode/quirk table: authoritative for choosing the quirks defaults GOAL.md requires (M3)
- `https://tobiasvl.github.io/blog/write-a-chip-8-emulator/` — complete emulator guide: exact semantics of every opcode (flag rules, 8XY5/7 borrow, DXYN clip-not-wrap, font bytes at 0x50–0x9F) (implementation reference)
