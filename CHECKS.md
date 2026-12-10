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

- **cls-frame**: `printf '\000\340' > /tmp/opencode/cls.ch8 && target/debug/chip8-cli --frames 60
  --screenshot /tmp/opencode/cls.ppm /tmp/opencode/cls.ch8 && { printf 'P6\n64 32\n255\n'; head -c
  6144 /dev/zero; } > /tmp/opencode/cls.expected && cmp /tmp/opencode/cls.ppm
  /tmp/opencode/cls.expected` — exit 0 = pass. First end-to-end ground truth: a CLS ROM run
  headless must produce the exact documented all-black 64x32 P6 stream (Netpbm header + 6144 zero
  bytes), compared byte-for-byte, not "exit 0". Report: `.git/openloop-evidence/cls-frame.txt`,
  frame: `cls-frame.ppm`. Seen red on purpose: corrupting one pixel byte and swapping the header to
  P5 both fail `cmp` (exit 1).

- **evidence-ratchet**: `sh scripts/evidence.sh` — exit 0 = pass. Runs `chip8-cli` headless on a
  2-byte CLS ROM (`00 E0`), byte-compares the saved 64x32 P6 against the documented all-black
  reference (Netpbm header + 6144 zero bytes — constructed, not our output), and ratchets
  `evidence.min` in `.git/openloop-evidence/` (raise, never lower; a regression exits 1). Saves
  `cls-frame.ppm`/`cls-frame.ref.ppm`/`cls-frame.txt` + aggregate `frame.ppm`/`evidence.txt`.
  TDD test: `scripts/test_evidence.sh` (exact values: evidence.min == 6157, byte-identical
  frame). Seen red on purpose: mutating `headless.rs` blank-pixel 0→1 → "matched 13 bytes,
  evidence.min=6157" → exit 1, ratchet unchanged; restored → exit 0.

- **checks-runner**: `sh scripts/test_run_checks.sh` — exit 0 = pass. TDD test for
  `scripts/checks/run.sh` with exact values: sandbox fake checks give "M1: PASS"/"M2: FAIL",
  exit 1 while M2 is unlisted, exit 0 once `M2` is in known-open.txt (still printed FAIL),
  known-open.txt auto-created when absent, empty checks dir → exit 0 with "no m*.sh checks".
  Seen red on purpose: before run.sh existed → "FAIL: scripts/checks/run.sh does not exist",
  exit 1; the sandbox case proves the runner exits 1 on a failing unlisted check.

- **checks-m1**: `sh scripts/checks/m1.sh` — exit 0 = pass. ACCEPTANCE M1: `cargo build
  --workspace` must succeed and `target/debug/chip8-cli` must exist; prints a PASS line naming
  the binary and its byte size (4748456 bytes at 2026-12-10). TDD test:
  `scripts/test_m1.sh` — asserts exit 0 + PASS in the real repo and exit 1 + FAIL in a sandbox
  with no Cargo.toml (where cargo build really fails). Seen red on purpose: before m1.sh existed
  → "test_m1.sh: FAIL: scripts/checks/m1.sh does not exist", exit 1.

- **checks-m2**: `sh scripts/test_m2.sh` — exit 0 = pass. TDD test for
  `scripts/checks/m2.sh` (ACCEPTANCE M2: IBM-logo frame 64x32, non-blank, byte-matches the
  recorded reference `.git/openloop-evidence/m2-frame.ref.ppm`). Exact values: real repo →
  exit 1 + FAIL naming "blank" (honest baseline — no sprite opcodes yet, no reference);
  sandbox fake CLI with a non-blank 64x32 P6 matching its reference → exit 0 + PASS;
  blank frame → exit 1 "blank"; mismatching reference → exit 1. Seen red on purpose: before
  m2.sh existed → "FAIL: scripts/checks/m2.sh does not exist", exit 1. m2.sh itself reports
  FAIL today (M2 in known-open.txt, does not block run.sh).

No ROM/render check passes yet: M1 (build + binary) is met, but no ROM has been run against a
recorded reference. The remaining `scripts/checks/m*.sh` per-milestone checks are later Phase 0
increments; each must report FAIL until its milestone is met. Golden/reference frames do not exist
yet — per LESSONS.md, record a reference only against something outside our own output (Timendus
documented pass screens, REFERENCES.md), and use a ratchet (mismatch may not grow) while a screen
is known-wrong.
