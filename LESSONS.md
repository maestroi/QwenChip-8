# LESSONS.md — playbook for the small model (CHIP-8 emulator, Rust)

Per-increment history and pasted evidence live in NOTES.md; this file holds only durable rules.

## Where things live
- Repo root: `verify.sh` (build/test/clippy/fmt gate), `PLAN.md` (increment checklist — do the next `- [ ]`), `NOTES.md` (evidence log), `CHECKS.md` (ground-truth checks), `GOAL.md`/`ACCEPTANCE.md` (milestones), `HINTS.md` (human rulings), `TOOLS.md` (toolchain).
- Planned cargo workspace (NOT scaffolded yet): `chip8-core/` (library, `Chip8`) + `chip8-cli/` (binary).
- `roms/` — committed on purpose: Timendus tests `1-chip8-logo`…`7-beep` (GPL-3.0), `br8kout`, `danm8ku` (CC0); sources in `roms/LICENSES.md`.
- Milestones: M1 builds · M2 test ROMs pass · M3 game runs · M4 `--tui` play · M5 `--frames N --screenshot out.ppm`.

## Commands that work
- `./verify.sh` — exits 0 in bootstrap state (no Cargo.toml) with a note; that is NOT a passing build check (CHECKS.md).
- `git check-ignore -q target && echo ok` — prints `ok` (increment 1, done).
- Toolchain installed: rustc/cargo 1.100.1, clippy, rustfmt. Once the workspace exists: `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`.

## Conventions
- One `- [ ]` in PLAN.md = one increment. Before ticking a box: run its stated verify command and paste the REAL output into NOTES.md (append to the Increment log). A note or a passing claim is never proof.
- No `unsafe`, no external emulation crates; std-only terminal/image code. Tests are plain `#[test]`, no test-framework deps.
- Quirk defaults = Timendus test-suite values (shift, load/store increment, jump-with-offset, vF reset, wrap/clip).
- Ratchet: raise `evidence.min`, never lower. A blank frame or a colour count proves nothing; liveness = frame-after-scripted-input ≠ frame-before.
- Only freely licensed ROMs; record each source + licence in `roms/LICENSES.md`.

## Mistakes / dead ends to avoid
- Do NOT gitignore `roms/`: ROMs are tracked in git deliberately (HINTS.md §1 ruling); an ignored tracked file gets untracked at the next loop start. GOAL.md/TOOLS.md text saying "ROMs are git-ignored" is stale — the ruling wins.
- `.gitignore` pattern must be `target`, NOT `target/`: the dir-only pattern fails `git check-ignore -q target` on a fresh clone where no `target/` dir exists yet (NOTES increment 1, CHECKS.md).
- Do not claim M2–M5: only M1 is formally met. `scripts/evidence.sh` does not exist until PLAN increment 8; `roms/ref/` reference frames absent until 32. CHECKS.md's "no roms/ yet" is stale — the ROMs are committed; only `roms/ref/` is missing.
- When a PLAN verify command contradicts HINTS.md, follow HINTS.md and record the contradiction in NOTES.md for a human ruling (that is what happened in increment 2).