#!/bin/sh
# test_m2.sh — TDD test for scripts/checks/m2.sh (PLAN.md Phase 0, ACCEPTANCE M2).
# Asserts exact behaviour, not "exit 0":
#   - m2.sh exists
#   - in the real repo: M2 is NOT met yet (emulator cannot draw sprites; frame blank)
#     -> exit 1, FAIL naming "blank" (honest baseline, can-fail proof on real content)
#   - in a sandbox where a fake CLI produces a non-blank 64x32 P6 byte-matching the
#     recorded reference -> exit 0, PASS (the check can pass when M2 is met)
#   - sandbox with a blank frame + matching reference -> exit 1, FAIL "blank"
#   - sandbox with a non-blank frame but a different reference -> exit 1, FAIL "match"
# POSIX sh (dash). Exit 0 = all assertions hold.
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo" || exit 1

tmp=$(mktemp -d /tmp/opencode/m2test.XXXXXX) || exit 1
fail() { echo "test_m2.sh: FAIL: $1"; rm -rf "$tmp"; exit 1; }

# 1. The check exists in the repo.
[ -f scripts/checks/m2.sh ] || fail "scripts/checks/m2.sh does not exist"

# 2. Real repo: M2 is not met — the frame is blank (no sprite opcodes yet).
sh scripts/checks/m2.sh > "$tmp/out.txt" 2>&1
rc=$?
[ "$rc" -eq 1 ] || fail "m2.sh exited $rc in the real repo; expected 1 (M2 not met)"
grep -q 'FAIL' "$tmp/out.txt" || fail "m2.sh did not print FAIL in the real repo"
grep -q 'blank' "$tmp/out.txt" || fail "m2.sh failure does not name the blank frame"

# Sandbox builder: fake git repo + fake chip8-cli + ROM + payload + reference.
# $1 = payload: "nonblank" (6144 x bytes) or "blank" (6144 zero bytes);
# $2 = ref: "same" (reference = that payload) or "diff" (a P5 1x1 instead).
make_sandbox() {
    sb="$tmp/sb-$1-$2"
    mkdir -p "$sb/scripts/checks" "$sb/target/debug" "$sb/roms" "$sb/.git/openloop-evidence"
    cp scripts/checks/m2.sh "$sb/scripts/checks/m2.sh"
    git init -q "$sb" || fail "git init failed in sandbox"
    printf '\xe0\x00' > "$sb/roms/2-ibm-logo.ch8"
    if [ "$1" = blank ]; then
        head -c 6144 /dev/zero > "$sb/payload.bin"
    else
        i=0
        while [ "$i" -lt 2048 ]; do printf 'xyz'; i=$((i + 1)); done > "$sb/payload.bin"
    fi
    cat > "$sb/target/debug/chip8-cli" <<'EOF'
#!/bin/sh
out=""
while [ $# -gt 0 ]; do
    case "$1" in
        --screenshot) out="$2"; shift 2 ;;
        *) shift ;;
    esac
done
[ -n "$out" ] || exit 2
printf 'P6\n64 32\n255\n' > "$out"
cat "$(dirname "$0")/../../payload.bin" >> "$out"
EOF
    chmod +x "$sb/target/debug/chip8-cli"
    sh "$sb/target/debug/chip8-cli" --frames 60 --screenshot \
        "$sb/.git/openloop-evidence/m2-frame.ref.ppm" "$sb/roms/2-ibm-logo.ch8" || fail "fake CLI failed"
    if [ "$2" = diff ]; then
        printf 'P5\n1 1\n255\n\001' > "$sb/.git/openloop-evidence/m2-frame.ref.ppm"
    fi
}

# 3. Sandbox with a non-blank frame matching the reference: exit 0, PASS.
make_sandbox nonblank same
( cd "$tmp/sb-nonblank-same" && MODE=nonblank sh scripts/checks/m2.sh ) > "$tmp/out3.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || fail "m2.sh exited $rc on a matching non-blank frame; expected 0"
grep -q 'PASS' "$tmp/out3.txt" || fail "m2.sh did not print PASS on a matching non-blank frame"

# 4. Sandbox with a blank frame (matching reference): exit 1, FAIL "blank".
make_sandbox blank same
( cd "$tmp/sb-blank-same" && MODE=blank sh scripts/checks/m2.sh ) > "$tmp/out4.txt" 2>&1
rc=$?
[ "$rc" -eq 1 ] || fail "m2.sh exited $rc on a blank frame; expected 1"
grep -q 'blank' "$tmp/out4.txt" || fail "m2.sh blank-frame failure does not say blank"

# 5. Sandbox with a non-blank frame but a different reference: exit 1, FAIL.
make_sandbox nonblank diff
( cd "$tmp/sb-nonblank-diff" && MODE=nonblank sh scripts/checks/m2.sh ) > "$tmp/out5.txt" 2>&1
rc=$?
[ "$rc" -eq 1 ] || fail "m2.sh exited $rc on a mismatching reference; expected 1"
grep -q 'match' "$tmp/out5.txt" || fail "m2.sh mismatch failure does not mention the reference"

rm -rf "$tmp"
echo "test_m2.sh: PASS — m2.sh fails on the real (blank) repo frame and passes only on a non-blank frame matching its reference"
exit 0
