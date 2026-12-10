# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

- **verify-gate** (M1): `sh verify.sh` — exit 0. Now a real gate (2026-12-10 scaffold): builds the
  workspace, runs `cargo test --workspace` (incl. the scaffold test below), `cargo fmt --check` and
  `cargo clippy -D warnings`. It fails if any crate stops building or testing clean.
- **scaffold-cli-usage**: `cargo test -p chip8-cli --test scaffold` — exit 0 = pass. Runs the
  built `chip8-cli` with no ROM and requires exit != 0 plus a `usage:` line on stderr (exact
  values, not "exit 0"). Seen red on a silent `fn main() {}` placeholder before the fix.

- **core-state**: `cargo test -p chip8-core --test state` — exit 0 = pass. Exact documented values,
  not "exit 0": the 80-byte standard fontset at 0x050 (Cowgod reference glyphs), ROM loaded at
  0x200 with 0x1FF/0x205 untouched, oversize ROM rejected with RAM untouched, 64x32 framebuffer
  set/clear, Quirks fields default-off. Output: `.git/openloop-evidence/state.txt` (9 passed).
  Seen red on purpose: FONTSET_ADDRESS 0x050→0x060 and ROM_ADDRESS 0x200→0x100 fail 3 tests with
  assertion diffs (left: 96 ...), restored to green.

- **core-emulator**: `cargo test -p chip8-core --test emulator` — exit 0 = pass. Documented
  opcode semantics (00E0 = CLS clears set pixels; 0000 = nop leaves the screen and lets a
  following 00E0 clear it; oversize ROM rejected), exact pixel assertions, not "exit 0".
  Output: `.git/openloop-evidence/emulator.txt` (4 passed). Seen red on purpose: mutating
  `00E0 => self.screen.clear()` to a no-op fails 2 tests with assertion panics; restored green.

No ROM/reference check passes yet: no emulator binary exists, so `chip8-cli --frames N
--screenshot` cannot run any ROM in `roms/` (checked 2026-12-10, bootstrap state). The
`scripts/checks/m*.sh` runner and per-milestone checks are Phase 0 increments; each must report
FAIL until its milestone is met. Golden/reference frames do not exist yet — per LESSONS.md, record
a reference only against something outside our own output (Timendus documented pass screens,
REFERENCES.md), and use a ratchet (mismatch may not grow) while a screen is known-wrong.
