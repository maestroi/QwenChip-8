#!/bin/sh
# T1 re-verify (urgent user bug, TICKETS T1): the TUI must take over the whole
# screen over SSH. tmux harness per the ticket: start a 100x40 pane full of
# shell text, run `chip8-cli --tui roms/br8kout.ch8`, capture the REAL screen
# (tmux capture-pane, never the TUI's raw bytes) and compare it row by row with
# a headless `--frames N --screenshot` reference of the same frame (the
# headless renderer is proven pixel-exact against the upstream refs in m2/m3 —
# a known-good reference, never the TUI's own bytes), then send Esc and require
# a clean, working shell prompt.
#
# RED-FIRST (PLAN "Urgent — T1" item 1): on the pre-fix tree this MUST exit 1 —
# the screen is never cleared (shell text remains around the game) and raw-mode
# '\n' never returns the cursor to column 0, so rows land wrapped/offset.
# It flips to pass when the T1 screen-takeover fix lands (item 2).
# T1_REF_PPM overrides the reference PPM (negative-control hook, like m7's
# M7_KEYS_FILE).
set -eu
cd "$(dirname "$0")/../.."
BIN="$PWD/target/debug/chip8-cli"
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
command -v tmux >/dev/null 2>&1 || { echo "t1-screen: tmux not installed" >&2; exit 1; }
[ -f roms/br8kout.ch8 ] || { echo "t1-screen: roms/br8kout.ch8 missing" >&2; exit 1; }
cargo build -p chip8-cli 2>/dev/null || { echo "t1-screen: cargo build failed" >&2; exit 1; }
[ -x "$BIN" ] || { echo "t1-screen: $BIN missing after build" >&2; exit 1; }

# Known-good reference: headless frame 60 of the same ROM (cell-level rendering
# of br8kout is stable across frames 60..240 — measured — so the capture-time
# jitter of the TUI cannot exceed the 16-cell mismatch tolerance below).
"$BIN" --frames 60 --screenshot "$EV/t1-ref.ppm" roms/br8kout.ch8 >/dev/null
REF="${T1_REF_PPM:-$EV/t1-ref.ppm}"
[ -f "$REF" ] || { echo "t1-screen: reference PPM $REF missing" >&2; exit 1; }

tmux kill-session -t t1ui 2>/dev/null || true
trap 'tmux kill-session -t t1ui 2>/dev/null || true' EXIT INT TERM
tmux new-session -d -s t1ui -x 100 -y 40 'ls -la /; seq 30; exec bash'
sleep 1
tmux send-keys -t t1ui "$BIN --tui roms/br8kout.ch8" Enter
sleep 3
tmux capture-pane -p -t t1ui > "$EV/t1-pane.txt"

python3 - "$REF" "$EV/t1-pane.txt" <<'EOF'
import sys

def load(p):
    d = open(p, "rb").read()
    head, wh, maxv, pix = d.split(b"\n", 3)
    assert head == b"P6", head
    assert maxv == b"255", maxv
    w, h = (int(t) for t in wh.split())
    assert (w, h) == (64, 32), (w, h)
    return w, pix

w, pix = load(sys.argv[1])
pane = open(sys.argv[2], encoding="utf-8").read().split("\n")
GLYPH = {(0, 0): " ", (1, 0): "\u2580", (0, 1): "\u2584", (1, 1): "\u2588"}

def fb(x, y):
    return 1 if pix[(y * w + x) * 3] else 0

def cell(x, r):
    return GLYPH[(fb(x, 2 * r), fb(x, 2 * r + 1))]

def row(r):
    return pane[r] if r < len(pane) else ""

# 1. Game region: pane rows 0-15, cols 0-63 must match the reference cells.
mism = []
lit = 0
for r in range(16):
    line = row(r)
    for x in range(64):
        exp = cell(x, r)
        got = line[x] if x < len(line) else " "
        if exp != " ":
            lit += 1
        if got != exp:
            mism.append((r, x, exp, got))
# 2. No shell leftovers anywhere outside the game region: rows 0-15 cols
#    64-99 and rows 16-39 (all cols) must be blank.
leftover = []
for r in range(16):
    tail = row(r)[64:].rstrip()
    if tail:
        leftover.append((r, "cols64-99", tail[:60]))
for r in range(16, 40):
    t = row(r).rstrip()
    if t:
        leftover.append((r, "rows16-39", t[:60]))

if lit < 100:
    print(f"t1-screen: reference frame is near-blank ({lit} lit cells) — not a usable game reference", file=sys.stderr)
    sys.exit(1)
# Tolerance 16 (documented above and in the FAIL message): the TUI captures at
# wall-clock time (~f180 at the 3s mark), the ball moves between reference f60
# and capture (measured up to 13 cells across f60..240); row wrap/offset — the
# actual T1 defect — produces hundreds of differing cells, far above tolerance.
TOL = 16
if len(mism) > TOL or leftover:
    print(f"t1-screen: FAIL — screen not taken over (T1):", file=sys.stderr)
    print(f"  game region: {len(mism)} of 1024 cells differ from the headless reference"
          f" (tolerance {TOL}; rows wrap/offset in raw mode)", file=sys.stderr)
    for r, x, e, g in mism[:5]:
        print(f"    row {r} col {x}: expected {e!r} got {g!r}", file=sys.stderr)
    print(f"  shell leftovers outside the game region: {len(leftover)} rows", file=sys.stderr)
    for r, where, t in leftover[:5]:
        print(f"    row {r} ({where}): {t!r}", file=sys.stderr)
    sys.exit(1)
print(f"t1-screen: game region matches the headless reference ({len(mism)} cell diffs within the"
      f" {TOL}-cell capture-jitter tolerance, {lit} lit cells) and no shell text remains outside it")
EOF

# Esc leg: the terminal must come back with a clean, working prompt and no
# leftover game glyphs.
tmux send-keys -t t1ui Escape
sleep 1
tmux send-keys -t t1ui 'echo T1-PROMPT-OK' Enter
sleep 1
tmux capture-pane -p -t t1ui > "$EV/t1-after.txt"
python3 - "$EV/t1-after.txt" <<'EOF'
import sys
pane = open(sys.argv[1], encoding="utf-8").read()
lines = [l.rstrip() for l in pane.split("\n")]
if "T1-PROMPT-OK" not in pane:
    print("t1-screen: FAIL — shell not working after Esc (no T1-PROMPT-OK echoed)", file=sys.stderr)
    sys.exit(1)
glyphs = [c for c in pane if c in "\u2580\u2584\u2588"]
if glyphs:
    print(f"t1-screen: FAIL — {len(glyphs)} leftover game glyphs in the pane after exit", file=sys.stderr)
    sys.exit(1)
if not any(l.endswith("$") for l in lines if l):
    print("t1-screen: FAIL — no shell prompt visible after Esc", file=sys.stderr)
    sys.exit(1)
print("t1-screen: Esc restored a clean, working shell prompt (echo OK, no glyph leftovers)")
EOF
echo "t1-screen: PASS"