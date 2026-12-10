**Focus:** Wire the checks that already pass, then ship the MVP: create `scripts/checks/m3.sh` + `m4.sh` (ibm-logo and corax+ match the upstream references EXACTLY today — ours 230/230 and 563/563, extra 0, missed 0) and raise `evidence.min` 87.74→93.55; proof: `sh scripts/checks/m3.sh && sh scripts/checks/m4.sh && sh scripts/evidence.sh && echo OK`. Then the MVP path WS7→WS6a/WS6b→B1→B3: proof `cargo run -q -p chip8-cli -- --tui roms/br8kout.ch8` plays.
**Parked:** flags reference + D3, D4–D6 timing/beep/keypad, CI/fresh-clone, pixel-exact game references, 5-quirks — all behind the MVP; run 2 burned ~17h on M4 quirks, and corax+ now matches exactly, so no M4 re-chase.
**Watch:** Bookkeeping drift recurs (the PLAN header still claimed Group A nops after A10a landed; CHECKS "0 px danm8ku" was stale — it renders 152 px now). And the corax+ "partial match" was a measurement artifact (interpolating reduce), like the phantom "text line": measure the REFERENCE's own pixels before blaming the CPU.
**Rulings:**
- MVP before exact conformance and polish: the product must play both games in the TUI first (plan header; unchanged).
- References are upstream-only, never a golden captured from our own output; reduce committed references with `-filter point` (A10a; run 1 lesson).
- GOAL.md's evidence naming (`frame.ppm`/`evidence.txt` in `.git/openloop-evidence/`) outranks LESSONS.md's `<check>.ppm/<check>.txt` naming (2026-12-10).
- CI workflow and fresh-clone script wait until Phase 5 — behind the MVP path (2026-12-10 ruling).
- Quirks defaults: standard, all off, until evidence says a game needs otherwise (D1; GOAL constraint).
- NEW (fifth pass): Group A is COMPLETE — ibm-logo and corax+ match upstream references exactly; no further CPU opcode work unless a game frame fails on a diagnosed opcode (C1 pattern).
- NEW: the loop's m2–m7 check failures are mechanical (no `scripts/checks/*.sh`, no `tests/keys/`), not emulator faults — wiring the scripts is the top increment; m3/m4 encode compares that pass today.
- NEW: danm8ku renders 152 lit px (the "0 px / fully blank" note is stale) — C1 re-diagnoses from the rendered frame, not a blank-frame assumption.
- NEW: m2's criterion (exit 0 + P3 + pixel count) is weak — its strengthened form must assert a pixel-match ratchet against an upstream reference, or a committed lit-px floor + alive-check, never a bare count.
