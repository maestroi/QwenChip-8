**Focus:** B1 TUI key mapping (`chip8-cli/src/tui.rs` stdin → `set_key`, Br8kout paddle = A/D) is the one remaining wire between "ROMs render" and "a human can play"; then B2/B3 + `tests/keys/br8kout.txt` + `scripts/checks/m5.sh`. Proof: a pty run of `--tui roms/br8kout.ch8` with a key press mid-run shows frames DIFFERING after the press (WS9 measured keys inert), plus m2/m3/m4/m7/evidence.sh staying rc 0.
**Parked:** flags-ref commit, D1/D3–D6, Group A UX items, CI/fresh-clone, pixel-exact game references, 5-quirks — all behind the MVP path.
**Watch:** m5/m6 loop failures are purely mechanical (no scripts/keys) and recur every run — do not read them as emulator faults; CPU work is done and must not reopen.
**Rulings:**
- MVP before exact conformance and polish: the product must play both games in the TUI first (plan header; unchanged).
- References are upstream-only, never a golden captured from our own output; reduce committed references with `-filter point` (A10a; run 1 lesson).
- GOAL.md's evidence naming (`frame.ppm`/`evidence.txt` in `.git/openloop-evidence/`) outranks LESSONS.md's `<check>.ppm/<check>.txt` naming (2026-12-10).
- CI workflow and fresh-clone script wait until Phase 5 — behind the MVP path (2026-12-10 ruling).
- Quirks defaults: standard, all off, until evidence says a game needs otherwise (D1; GOAL constraint).
- NEW (fifth pass): Group A is COMPLETE — ibm-logo and corax+ match upstream references exactly; no further CPU opcode work unless a game frame fails on a diagnosed opcode (C1 pattern).
- NEW: danm8ku renders 152 lit px (the "0 px / fully blank" note is stale) — C1 re-diagnoses from the rendered frame, not a blank-frame assumption.
- NEW (sixth pass): m2/m3/m4/m7 check scripts are wired and passing (measured once 2026-12-10: exact 520/520, 230/230, 563/563, ratchet 93.55 holds; `./verify.sh` PASS) — do not re-wire or re-strengthen them; the remaining m5/m6 loop failures are covered by existing B3/C1/C2 items, so no new increments were added. The fifth-pass ruling that m2's criterion must never be a bare count is satisfied (m2.sh asserts an exact upstream match) and is dropped.
- NEW (sixth pass): the flags-ref commit and the two Group A UX verification items moved below the MVP path — MVP-first applies to verification/conformance tasks, not just features.
- DROPPED: the earlier ruling "loop m2–m7 failures are mechanical, wiring the scripts is the top increment" — wiring is done; superseded by the sixth-pass ruling.
- NEW (seventh pass): re-measured all checks once — evidence 93.55 holds, m1/m2/m3/m4/m7 all rc 0; PLAN.md needed NO edits (B1 is already the first unchecked item; m5/m6 covered by B3/C2). Next increment is B1; do not re-plan the MVP path.
