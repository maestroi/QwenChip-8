# Interventions

Everything done to this project from outside the loop (by a human or by Claude Code). Project code is written only by the model; this file lists the rest so the result can be judged honestly. One line per change: date, who, what, why.

| Date | Who | What | Why |
|---|---|---|---|
| 2026-12-09 | human | Created the project in the web wizard (Qwen4 ladder, local only). | Test of the generic loop on a small emulator. |
| 2026-12-09 | Claude | Wrote the goal text (GOAL brief) at the human's request. | Goal had to be checkable headlessly and over SSH. |
| 2026-12-09 | Claude | Added `roms/` (Timendus test suite 1-7, GPL-3.0; Br8kout and Danm8ku, CC0) and `roms/LICENSES.md`. | The loop has no web access; ROMs are data, not code. |
| 2026-12-09 | Claude | Queued a steer hint on plan item 1: do not add `roms/` to `.gitignore`. | The committed ROMs would be untracked by the gitignore step. |
| 2026-12-09 | Claude | Edited `DIRECTION.md` by hand: `.gitignore` takes `target/` only, skip the ROM-download item. | The lead's note predated the ROMs; the lead overwrites it on its next run. |
| 2026-12-09 | Claude | Added this file. | Provenance. |
| 2026-12-09 | human/Claude | Allowed `webfetch` and `websearch` in the VM opencode config (applies to every project); added a prompt rule: look up docs and specs, never copy another project's source. | The model needs to fetch exact details (opcode tables, test ROM docs). From here on this run had web access. |
