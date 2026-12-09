# NOTES.md — evidence log (paste real command output per increment; a note is not proof)

## M1 — builds (`cargo build --workspace` green)
Evidence: _(paste real output here)_

## M2 — test ROMs pass (six Timendus ROMs vs reference frames)
Evidence: _(paste real output here)_

## M3 — game runs (golden frame + scripted input changes the frame)
Evidence: _(paste real output here)_

## M4 — terminal play (`--tui` renders, keys respond, Esc exits)
Evidence: _(paste real output here)_

## M5 — headless screenshot (`--frames N --screenshot out.ppm` writes a 64x32 P6 PPM)
Evidence: _(paste real output here)_

## Increment log

- [increment 2] NOTES.md already existed (loop log lines), so prepended the M1–M5 evidence template above an "Increment log" heading instead of overwriting. `./verify.sh` -> exit 0 ("bootstrap state"); no source code changed, so no TDD test and no CHECKS.md bullet. Committed as 9f46278.

- [openloop] attempt 1 on "1. Add `target/` and `roms/` to `.gitignore`. Verify: `git check-ignore -q target && git check-ignore -q roms/x.ch8 && echo ok`." failed: 8` exits 1 (no ok) — roms/ never added; `./verify.sh` exits 0 (bootstrap, no Cargo.toml). | Goal NOT met: PLAN item 1's verify command fails. Author skipped roms/ per HINTS.md §1 (ROMs already tracked in git), but PLAN.md header/ACCEPTANCE.md still say ROMs are "git-ignored" — repo contradicts itself; needs human ruling. No ACCEPTANCE.md milestone substantively met (scripts/evidence.sh absent).
- [increment 1] Added one line `target` to `.gitignore` (cargo build output); `roms/` NOT ignored per HINTS §1. Real output: `git check-ignore -q target && echo ok` -> `ok`; `git check-ignore -q target/debug/chip8` -> ignored; `git check-ignore -q roms/1-chip8-logo.ch8` -> exit 1 (not ignored); `./verify.sh` -> exit 0 ("no Cargo.toml yet - bootstrap state"). Dead-end/learning: the dir-only pattern `target/` does NOT match the bare path `target` under `git check-ignore` when no `target/` dir exists (fresh clone), so the PLAN verify fails with `target/`; used `target` (no trailing slash), which ignores the same build output and passes the verify (and also satisfies `git check-ignore -q target/`).
- [qa] git check-ignore -q target && echo ok -> ok (and target/ slash form also passes) | git check-ignore -q target/debug/chip8 -> ignored; git check-ignore -q roms/x.ch8 -> exit 1 (roms NOT ignored, tracked in git) | ./verify.sh -> exit 0, "no Cargo.toml yet - bootstrap state, nothing to build or test" (ACCEPTANCE M1 formally met only; M2-M5 unmet, not claimed) | dead-end claim re-checked in /tmp: pattern `target/` fails check-ignore on bare `target` (exit 1), bare `target` passes — deviation from literal `target/` is real and documented; goal verify command passes
- [qa] git log e9f0019..HEAD -> 2 commits: 9f46278 "NOTES.md template", cb321d9 "mark done in PLAN.md" | ./verify.sh -> exit 0, "no Cargo.toml yet - bootstrap state, nothing to build or test" (as claimed) | git show --stat 9f46278 cb321d9 -> only NOTES.md (+19) and PLAN.md changed; no source code (as claimed) | grep NOTES PLAN.md -> line 15: "- [x] 2. Create `NOTES.md`..."; NOTES.md has M1–M5 sections, evidence empty | ls scripts/evidence.sh -> absent; M2–M5 evidence not claimed and correctly not met yet

- [increment 3] Scaffolded cargo workspace: root virtual `Cargo.toml` (resolver 2, `[workspace.package] version = "0.1.0"`), `chip8-core` with `Chip8::new()` (4096-byte memory, PC 0x200) + `tests/chip8_new.rs`. TDD: test written first against a pc=0 stub -> FAILED (`left: 0, right: 512`); after setting pc 0x200 -> `cargo test --workspace` -> `test result: ok. 1 passed`; `./verify.sh` -> exit 0, ends "verify: OK" (build+test+clippy+fmt all run for real now). Added `impl Default` to keep clippy's new_without_default at -D warnings. `cargo test -p chip8-core --test chip8_new` -> exit 0 (CHECKS.md bullet). Dead end: first verify run piped through `tail` masked the real exit code — fmt trailing-newline failure was invisible until the diff printed; re-ran with explicit `echo $?`.
