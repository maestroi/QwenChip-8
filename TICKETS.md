# Tickets

User reports from the web UI. The lead files each open `- [ ]` ticket into PLAN.md, marks it `- [~]` with the increment ids, and `- [x]` once they are done and its check passes (or `- [x] wontfix: why`).

- [x] T1 · bug · urgent · 2026-12-11 15:35 -> fix: Danm8ku title never shows the DANM8KU logo (T1) (PLAN.md, top of unchecked items; check `./check.sh m4` title vs danm8ku.8o bitmap mismatches=0) — closed 2026-12-11: check re-run once, `m4 ok: title vs danm8ku.8o bitmap mismatches=0` rc=0
  Danm8ku title screen shows only the animated border; the DANM8KU logo in the middle never appears (played in the TUI over ssh). Cause found: FX55/FX65 leave I unchanged, but plain CHIP-8 and Octo defaults advance I by x+1; danm8ku.8o steps through its title bitmap with `load v0  # i += 1`, so it draws the first byte (0x00) ten times. Fix the core, and make the M4 check compare the title rows against the bitmap in danm8ku.8o, not count pixels (the border alone gives 345 px).

- [x] T2 · bug · urgent · 2026-12-11 15:35 -> fix: `--screenshot` writes an invalid PPM (T2, urgent) (PLAN.md; check `identify` opens the PPM + `./check.sh m6` green on the real-reader contract) — closed 2026-12-11: check re-run once, `identify` -> `PPM 64x32 ... 6157B` rc=0 and `m6 ok` rc=0
  --screenshot writes an invalid PPM: the header says P6 64 32 but the body is 1 byte per pixel (2061 bytes; P6 needs 3 bytes per pixel = 6157 bytes). Image viewers reject or garble it. The checks read the same wrong layout, so they pass; make a check open the file with a real reader (e.g. python3 reading P6 as RGB triplets, or `file`/ImageMagick if present).
