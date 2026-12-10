# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

- **verify-gate** (M1): `sh verify.sh` — exit 0. Now a real gate (2026-12-10 scaffold): builds the
  workspace, runs `cargo test --workspace` (incl. the scaffold test below), `cargo fmt --check` and
  `cargo clippy -D warnings`. It fails if any crate stops building or testing clean.
- **scaffold-cli-usage**: `cargo test -p chip8-cli --test scaffold` — exit 0 = pass. Runs the
  built `chip8-cli` with no ROM and requires exit != 0 plus a `usage:` line on stderr (exact
  values, not "exit 0"). Seen red on a silent `fn main() {}` placeholder before the fix.

No ROM/reference check passes yet: no emulator binary exists, so `chip8-cli --frames N
--screenshot` cannot run any ROM in `roms/` (checked 2026-12-10, bootstrap state). The
`scripts/checks/m*.sh` runner and per-milestone checks are Phase 0 increments; each must report
FAIL until its milestone is met. Golden/reference frames do not exist yet — per LESSONS.md, record
a reference only against something outside our own output (Timendus documented pass screens,
REFERENCES.md), and use a ratchet (mismatch may not grow) while a screen is known-wrong.
