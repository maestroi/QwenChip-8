#!/bin/sh
# check.sh — the acceptance harness (PLAN.md [checks]): one fail-closed
# target per ACCEPTANCE.md milestone. Every target runs the real binary and
# inspects real output; nothing is trusted from claims. Targets:
#   m1 verify.sh green | m2 ROM list TUI | m3 br8kout plays | m4 danm8ku plays
#   m5 test-ROM screens vs fetched references | m6 headless contract
#   m7 navigation | m8 CI/release/README done.
# Usage: ./check.sh --list | ./check.sh <target>
set -u

cd "$(dirname "$0")" || exit 2
BIN=./target/debug/chip8-cli
SCRATCH=/tmp/opencode/check
mkdir -p "$SCRATCH"

usage() {
    echo "usage: ./check.sh <target>  (targets: m1 m2 m3 m4 m5 m6 m7 m8)" >&2
    echo "       ./check.sh --list    print the eight milestone targets" >&2
}

if [ "${1-}" = "--list" ]; then
    printf 'm1\nm2\nm3\nm4\nm5\nm6\nm7\nm8\n'
    exit 0
fi
[ $# -eq 1 ] || { usage; exit 2; }

fail() {
    echo "FAIL: $1" >&2
    exit 1
}

ensure_bin() {
    [ -x "$BIN" ] || cargo build -q || return 1
    return 0
}

# One-line-error contract for a failing run: exit 1, at most one output line,
# prefixed "chip8-cli:", never a panic. $1 = description, $2.. = command.
one_line_error() {
    desc=$1
    shift
    out=$("$@" 2>&1)
    rc=$?
    [ "$rc" -eq 1 ] || fail "$desc: expected exit 1, got $rc"
    lines=$(printf '%s\n' "$out" | grep -c . || true)
    [ "$lines" -le 1 ] || fail "$desc: expected a one-line error, got $lines lines: $out"
    case "$out" in
        chip8-cli:*) ;;
        *) fail "$desc: error not prefixed 'chip8-cli:': $out" ;;
    esac
    case "$out" in
        *panicked*) fail "$desc: output contains 'panicked': $out" ;;
    esac
}

case "$1" in

m1) # ./verify.sh exits 0 and prints PASS: fmt, build, tests, clippy
    out=$(./verify.sh 2>&1) || fail "verify.sh exited nonzero"
    case "$out" in
        *"PASS: fmt, build, tests, clippy"*)
            echo "m1 ok: verify.sh printed the PASS line" ;;
        *) fail "verify.sh output lacks 'PASS: fmt, build, tests, clippy'" ;;
    esac
    ;;

m2) # python3-pty: list shows every rom with title+howto, arrows move, Enter
    # plays, Esc/q quits with cursor visible, echo on, prompt on a clean line
    ensure_bin || fail "cannot build the binary"
    python3 checks/tui_pty.py m2 || fail "m2 (pty ROM-list checks)"
    ;;

m3) # headless br8kout: paddle slides with A/D, ball bounces, bricks clear
    ensure_bin || fail "cannot build the binary"
    python3 checks/pixels.py m3 || fail "m3 (br8kout pixel checks)"
    ;;

m4) # headless danm8ku: title pixels, a key starts, WASD moves, bullets appear
    ensure_bin || fail "cannot build the binary"
    python3 checks/pixels.py m4 || fail "m4 (danm8ku pixel checks)"
    ;;

m5) # test ROMs vs pictures fetched from REFERENCES.md (not vendored):
    # ibm-logo, corax+, flags pass screens; 6-keypad grid, each key lights
    ensure_bin || fail "cannot build the binary"
    python3 checks/pixels.py m5 || fail "m5 (reference-screen checks)"
    ;;

m6) # headless contract: valid run exits 0 writing a P6 64 32 PPM; a bogus
    # path gives a one-line error, exit 1, no "panicked"
    ensure_bin || fail "cannot build the binary"
    "$BIN" --headless --frames 5 --screenshot "$SCRATCH/m6.ppm" \
        roms/2-ibm-logo.ch8 >/dev/null 2>&1 || fail "valid headless run exited nonzero"
    [ -f "$SCRATCH/m6.ppm" ] || fail "no screenshot written"
    printf 'P6\n64 32\n255\n' >"$SCRATCH/m6.hdr"
    head -c 13 "$SCRATCH/m6.ppm" >"$SCRATCH/m6.head"
    cmp -s "$SCRATCH/m6.hdr" "$SCRATCH/m6.head" || fail "screenshot header is not P6 64 32 255"
    # T2: real-reader contract — ImageMagick must open it as a 64x32 PPM
    # (the old 2061-byte pin was a golden of our own invalid 1-byte/px output).
    identify "$SCRATCH/m6.ppm" >/dev/null 2>&1 || fail "identify cannot open the screenshot (invalid P6)"
    info=$(identify "$SCRATCH/m6.ppm" 2>/dev/null)
    case "$info" in
        *PPM*64x32*) ;;
        *) fail "identify reports '$info', expected a 64x32 PPM" ;;
    esac
    one_line_error "bogus ROM path" "$BIN" --headless --frames 5 \
        --screenshot "$SCRATCH/m6b.ppm" "$SCRATCH/definitely-missing.ch8"
    : >"$SCRATCH/empty.ch8"
    one_line_error "empty ROM" "$BIN" --headless --frames 5 \
        --screenshot "$SCRATCH/m6c.ppm" "$SCRATCH/empty.ch8"
    echo "m6 ok: headless contract holds (valid run, bogus path, empty ROM)"
    ;;

m7) # pty navigation: Esc in a game returns to the list, Esc in the list
    # quits; terminal clean after both
    ensure_bin || fail "cannot build the binary"
    python3 checks/tui_pty.py m7 || fail "m7 (pty navigation checks)"
    ;;

m8) # CI runs fmt/build/tests/clippy on push+PR; release on v* tags builds the
    # linux x86_64 binary and publishes a GitHub Release with the CHANGELOG
    # section; tag matches the Cargo.toml version; README documents install,
    # how-to-play and the key map; a fresh clone builds. Fails closed until
    # the [devops] milestone really lands.
    [ -f .github/workflows/ci.yml ] || fail "no .github/workflows/ci.yml"
    grep -q 'push' .github/workflows/ci.yml || fail "ci.yml does not trigger on push"
    grep -q 'pull_request' .github/workflows/ci.yml || fail "ci.yml does not trigger on pull_request"
    grep -Eq 'verify\.sh|clippy' .github/workflows/ci.yml || fail "ci.yml does not run verify/clippy"
    [ -f .github/workflows/release.yml ] || fail "no .github/workflows/release.yml"
    grep -q 'refs/tags/v\*' .github/workflows/release.yml || fail "release.yml does not trigger on v* tags"
    grep -q -- '--release' .github/workflows/release.yml || fail "release.yml does not build --release"
    ver=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
    [ -n "$ver" ] || fail "no version in the root Cargo.toml"
    grep -q "## v\?$ver" CHANGELOG.md 2>/dev/null || fail "CHANGELOG.md has no section for v$ver"
    git tag --list "v$ver" | grep -qx "v$ver" || fail "no git tag v$ver matching the Cargo.toml version"
    [ -f README.md ] || fail "no README.md"
    grep -Eiq 'install' README.md || fail "README.md lacks install instructions"
    grep -Eiq 'how to play|playing|play' README.md || fail "README.md lacks how-to-play"
    grep -Eiq 'key ?map|keypad|keys' README.md || fail "README.md lacks the key map"
    rm -rf "$SCRATCH/clone"
    git clone -q . "$SCRATCH/clone" || fail "fresh clone failed"
    (cd "$SCRATCH/clone" && cargo build -q) || fail "fresh clone does not build"
    echo "m8 ok: CI, release, versioning, README and fresh-clone build all verified"
    ;;

*)
    echo "unknown target: $1" >&2
    usage
    exit 2
    ;;
esac