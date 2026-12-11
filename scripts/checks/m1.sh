#!/bin/sh
# M1 — workspace builds and the CLI exists (ACCEPTANCE.md M1).
# Check command per PLAN.md: ./verify.sh && ./target/debug/chip8-cli --help
set -eu
cd "$(dirname "$0")/../.."

./verify.sh
./target/debug/chip8-cli --help
echo "m1: PASS"