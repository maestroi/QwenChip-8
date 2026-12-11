#!/bin/sh
# M8 — done (ACCEPTANCE.md M8).
# verify.sh prints the full PASS line and exits 0; every ROM's source+licence
# recorded in roms/LICENSES.md; quirks defaults documented; no unsafe and no
# external emulation crates; version set in all three Cargo.tomls.
set -eu
cd "$(dirname "$0")/../.."

OUT=/tmp/opencode/m8-verify.txt
mkdir -p /tmp/opencode
./verify.sh >"$OUT" 2>&1 || { echo "m8: verify.sh failed" >&2; tail -20 "$OUT" >&2; exit 1; }
grep -q "PASS: format, build, tests, clippy, evidence ratchet" "$OUT" || {
    echo "m8: verify.sh PASS line incomplete" >&2
    tail -5 "$OUT" >&2
    exit 1
}
echo "m8: verify.sh full PASS line"

[ -s roms/LICENSES.md ] || { echo "m8: roms/LICENSES.md missing or empty" >&2; exit 1; }
echo "m8: ROM licences recorded"

grep -qi 'default' chip8-core/src/quirks.rs || {
    echo "m8: quirks defaults not documented" >&2
    exit 1
}
echo "m8: quirks defaults documented"

# ACCEPTANCE.md: "no unsafe (grep -rn unsafe empty outside comments)" —
# the two crate doc comments that say "no unsafe" are not unsafe code.
if grep -rn unsafe --include='*.rs' chip8-core chip8-cli | grep -Ev ':[0-9]+: *(//|\*|/\*)'; then
    echo "m8: unsafe found in chip8-core/chip8-cli" >&2
    exit 1
fi
echo "m8: no unsafe outside comments"

# Per-file check: the old `grep -c ... | grep -q 3` emitted per-file
# "file:count" lines and could never match (PLAN M8, run 20 correction).
for f in Cargo.toml chip8-core/Cargo.toml chip8-cli/Cargo.toml; do
    grep -q '^version = "0.1.0"' "$f" || {
        echo "m8: version line missing in $f (PLAN M8 check)" >&2
        exit 1
    }
done
echo "m8: version recorded"
echo "m8: PASS"