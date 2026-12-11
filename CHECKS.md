# CHECKS.md — ground-truth checks and their current status

One bullet per ground-truth check that passes right now, tagged with the
milestone it proves, so regressions can be found automatically. Exit 0 = pass.

- **skeleton**: `cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test "$(stat -c %s /tmp/opencode/skeleton.ppm)" -eq 6157 && sh scripts/evidence.sh` (Phase 0; 2026-12-11; exact P6 size 6157 = 13-byte header + 64*32*3; evidence.sh also rejects a solid-blank frame; seen to fail on a missing ROM: exit 1)

**No other check passed on the bootstrap branch** (2026-12-11). Real runs, once
each:

- `./verify.sh` → FAIL "no Cargo.toml — the chip8-core + chip8-cli workspace is
  not bootstrapped yet" (fails closed, as designed; M1 not started)
- `sh scripts/evidence.sh` → "No such file or directory" (script not created
  yet; M4/skeleton not started)
- No ROM / reference compare can run: no emulator binary exists (no Cargo.toml,
  no source). All ROM checks in ACCEPTANCE.md (M2, M3, M5, M7) are blocked on
  the Phase 0 skeleton.

Weak-check note: none of the milestone checks exist yet; when `scripts/checks/`
lands, "non-blank / exit 0 / file exists" style assertions must be replaced by
pixel-match ratchets against the upstream references named in REFERENCES.md.
