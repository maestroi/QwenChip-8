#!/bin/sh
# ci.sh — CI entry point: prove a FRESH clone of this repo builds, tests and
# carries the manifest version. ROMs (roms/*.ch8) are git-ignored (GOAL rule),
# so a fresh clone has none: CI builds and unit-tests only; ROM checks run locally.
# Usage: bash scripts/ci.sh   (called by .github/workflows/ci.yml)
set -e
cd "$(dirname "$0")/.."

want_version=0.1.0
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "== fresh clone (committed state; roms/ git-ignored -> build/test only) =="
git clone --quiet . "$tmp/clone"
cd "$tmp/clone"
echo "clone of $(git rev-parse --short HEAD)"

echo "== build =="
cargo build --workspace

echo "== test =="
cargo test --workspace

echo "== version (want $want_version) =="
meta=$(cargo metadata --format-version 1 --no-deps)
echo "$meta" | grep -o '"version":"[^"]*"' | sort | uniq -c
if echo "$meta" | grep -o '"version":"[^"]*"' | grep -Fqv "\"version\":\"$want_version\""; then
  echo "ci: FAIL - a package version is not $want_version" >&2
  exit 1
fi
echo "ci: OK - fresh clone builds, tests pass, all packages at $want_version"