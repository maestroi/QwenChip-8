# CHECKS.md — ground-truth checks and their current status

One bullet per ground-truth check that passes right now, tagged with the
milestone it proves, so regressions can be found automatically. Exit 0 = pass.

**No check passes on the bootstrap branch yet** (2026-12-11). Real runs, once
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
