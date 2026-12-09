# CHECKS.md — ground-truth checks (run these to find regressions)

Checks that pass right now (exit 0):

- **verify.sh (M1 build/test/lint/fmt)**: `./verify.sh` — exits 0, but in the current bootstrap state (no Cargo.toml) it proves only that the repo has no workspace yet and cargo is present; it is NOT a real build check until increment 3 lands, after which the same command must run cargo build/test/clippy/fmt for real.
- **target build dir ignored**: `git check-ignore -q target && echo ok` — exit 0 once the `target` line is in .gitignore (increment 1). Dir-only `target/` would NOT satisfy this on a fresh clone (no `target/` dir exists yet), so the pattern is `target` (no trailing slash); it still ignores `target/debug/...`.

Checks that cannot run yet (do not count as passing):

- `scripts/evidence.sh` — file does not exist until PLAN increment 8; no evidence ratchet yet.
- ROM/reference frame compares (M2 test ROMs, M3 game) — no `roms/` and no `roms/ref/` yet (increments 5, 31, 32); nothing to compare.
