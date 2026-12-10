# REFERENCES.md — primary documentation, test data and known-good traces (verified 2026-12-10)

- https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/README.md — the test-suite README: per-ROM expected output, opcode semantics and pass criteria; the single most useful file (fetched 2026-12-10).
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/ibm-logo.png — reference image of the expected IBM-logo screen (repo is GPL-3.0; add a licence note if committed as `tests/refs/`).
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/pictures/flags.png — reference image of the flags-test pass screen (same repo, GPL-3.0).
- https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/src/tests/2-ibm-logo.8o — the IBM-logo ROM's Octo-mnemonics source (compiles to the same bytes as the classic ROM).
- https://chip8.gulrak.net — Gulrak's CHIP-8 variant opcode/quirk table (linked from the test-suite README; check the "CHIP-8" column only).
- https://tobiasvl.github.io/blog/write-a-chip-8-emulator/ — "Write a CHIP-8 emulator" guide with instruction-level semantics (linked from the test-suite README).
- https://en.wikipedia.org/wiki/CHIP-8 — opcode table and VM description, with footnotes on original-vs-SCHIP semantics (fetched 2026-12-10; encyclopedia, fallback only).
