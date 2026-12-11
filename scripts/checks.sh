#!/bin/sh
# checks.sh — milestone check harness (PLAN.md Phase 0.5).
#
# One script per ACCEPTANCE.md milestone under scripts/checks/: each runs that
# milestone's check command and exits non-zero while the milestone is not met.
# Milestone sessions run the matching script to measure their own progress.
#
# Usage:
#   sh scripts/checks.sh --list   list the M1-M8 milestone checks
#   sh scripts/checks.sh m<N>     run scripts/checks/m<N>.sh (M1-M8)
#
# Exit codes: 0 = requested action succeeded; non-zero otherwise.
set -eu
cd "$(dirname "$0")/.."

usage() {
    cat <<'EOF'
usage: sh scripts/checks.sh --list | m<N>
  --list   list the M1-M8 milestone checks
  m<N>     run scripts/checks/m<N>.sh (N = 1..8)
EOF
}

case "${1:-}" in
    --list)
        printf 'M1 workspace builds and the CLI exists (./verify.sh && chip8-cli --help)\n'
        printf 'M2 logo test ROMs render (pixel compare vs suite reference pictures)\n'
        printf 'M3 opcode tests pass (corax+/flags/keypad/beep)\n'
        printf 'M4 evidence gate exists and ratchets (evidence.sh + verify.sh, raise-only)\n'
        printf 'M5 Br8kout headless proof (scripted paddle input moves the paddle)\n'
        printf 'M6 Br8kout alive headless (successive frames differ over time)\n'
        printf 'M7 Danm8ku headless proof (title + key press starts play)\n'
        printf 'M8 done (verify.sh PASS, LICENSES, quirks documented, no unsafe)\n'
        ;;
    m[1-8])
        script="scripts/checks/$1.sh"
        if [ ! -f "$script" ]; then
            echo "checks.sh: missing $script" >&2
            exit 1
        fi
        exec sh "$script"
        ;;
    "")
        usage >&2
        exit 2
        ;;
    *)
        echo "checks.sh: unknown action: $1" >&2
        usage >&2
        exit 2
        ;;
esac