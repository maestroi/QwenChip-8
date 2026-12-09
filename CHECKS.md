# CHECKS.md — ground-truth checks (run these to find regressions)

Checks that pass right now (exit 0):

- **verify.sh (M1 build/test/lint/fmt)**: `./verify.sh` — since increment 3 a Cargo.toml exists, so this runs cargo build/test/clippy/fmt for real; exits 0 ("verify: OK").
- **chip8 workspace scaffold**: `cargo test -p chip8-core --test chip8_new` — exit 0; asserts `Chip8::new()` per the documented CHIP-8 spec (4096-byte memory, PC starts at 0x200).
- **target build dir ignored**: `git check-ignore -q target && echo ok` — exit 0 once the `target` line is in .gitignore (increment 1). Dir-only `target/` would NOT satisfy this on a fresh clone (no `target/` dir exists yet), so the pattern is `target` (no trailing slash); it still ignores `target/debug/...`.

Checks that cannot run yet (do not count as passing):

- `scripts/evidence.sh` — file does not exist until PLAN increment 8; no evidence ratchet yet.
- ROM/reference frame compares (M2 test ROMs, M3 game) — `roms/` is committed but no `roms/ref/` yet (increments 31, 32); nothing to compare.
