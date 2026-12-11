#!/bin/sh
# T2 reproduce (urgent user bug, TICKETS T2): in the TUI over SSH the Br8kout
# paddle does not move with A or D — the TUI must use the exact COSMAC VIP map
# (ASDF -> 7/8/9/E), so 'a' = LEFT (hex 7) and 'd' = RIGHT (hex 9).
#
# tmux harness (the t1-screen.sh pattern): 100x40 pane seeded with shell text,
# `chip8-cli --tui roms/br8kout.ch8`, capture-pane BEFORE and AFTER `tmux
# send-keys` 'a' in a burst (20 taps over ~1s — the tests/test_tui_paddle_keys.py
# pattern), and compare the paddle row (framebuffer y30 = pane row 15) span
# against a KNOWN-GOOD headless reference: `--input` scripts holding hex 7
# (= LEFT) and hex 9 (= RIGHT), the direction proven by m5/m6/t1 on the
# headless hex path — never the TUI's own bytes. Then the same for 'd'.
#
# The reference proves the direction (held hex 7 -> paddle span strictly left
# of baseline, held hex 9 -> strictly right); the TUI burst must move the
# paddle row CYCLICALLY in that direction (the paddle wraps the screen edge,
# measured headless, so a long burst can wrap — a plain min-column compare
# would call a wrapped LEFT move "right").
#
# RED-FIRST (PLAN "Urgent — T2" item 1): on the pre-fix tree this MUST exit 1
# — key_from_byte maps b'a' => 0xA and b'd' => 0xD, both inert for br8kout
# (measured: frames under held hex A and hex D are byte-identical to no-input),
# so the paddle span is unchanged after each burst. It flips to pass when the
# T2 key-map fix lands (item 2).
#
# Negative-control hooks (t1-screen.sh T1_REF_PPM pattern): T2_BEFORE,
# T2_AFTER_A, T2_AFTER_D override the three pane captures (all three must be
# set to use them; the tmux leg is then skipped) — used to prove the compare
# discriminates in both directions without waiting on tmux timing.
set -eu
SELF=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
# Text report: run the whole check with output captured to t2-keys.txt
# (overwrite, never numbered copies), then print it. The env guard makes the
# re-exec run exactly once; the exit code survives (no pipe status loss).
if [ "${T2_INTEE:-}" != "1" ]; then
    export T2_INTEE=1
    sh "$SELF" > "$EV/t2-keys.txt" 2>&1
    rc=$?
    cat "$EV/t2-keys.txt"
    exit $rc
fi
cd "$(dirname "$0")/../.."
BIN="$PWD/target/debug/chip8-cli"
command -v tmux >/dev/null 2>&1 || { echo "t2-keys: tmux not installed" >&2; exit 1; }
[ -f roms/br8kout.ch8 ] || { echo "t2-keys: roms/br8kout.ch8 missing" >&2; exit 1; }
cargo build -p chip8-cli 2>/dev/null || { echo "t2-keys: cargo build failed" >&2; exit 1; }
[ -x "$BIN" ] || { echo "t2-keys: $BIN missing after build" >&2; exit 1; }

# --- Part 1: KNOWN-GOOD headless reference (hex input path, proven by m5/m6) ---
# Short holds keep the paddle unambiguous (no edge wrap): press hex 7 at f40,
# release f60, sample f75; same for hex 9; baseline is the no-input f75 frame.
printf '40 7 press\n60 7 release\n' > "$EV/t2-ref7.txt"
printf '40 9 press\n60 9 release\n' > "$EV/t2-ref9.txt"
"$BIN" --frames 75 --screenshot "$EV/t2-ref-base.ppm" roms/br8kout.ch8 >/dev/null
"$BIN" --frames 75 --input "$EV/t2-ref7.txt" --screenshot "$EV/t2-ref7.ppm" roms/br8kout.ch8 >/dev/null
"$BIN" --frames 75 --input "$EV/t2-ref9.txt" --screenshot "$EV/t2-ref9.ppm" roms/br8kout.ch8 >/dev/null
python3 - "$EV/t2-ref-base.ppm" "$EV/t2-ref7.ppm" "$EV/t2-ref9.ppm" <<'EOF'
import sys

def span(path):
    d = open(path, "rb").read()
    head, wh, maxv, pix = d.split(b"\n", 3)
    assert head == b"P6" and maxv == b"255", head
    w, h = (int(t) for t in wh.split())
    assert (w, h) == (64, 32), (w, h)
    xs = [x for x in range(w) if pix[(30 * w + x) * 3]]
    return (min(xs), max(xs)) if xs else None

base, s7, s9 = (span(p) for p in sys.argv[1:4])
if not (base and s7 and s9):
    print(f"t2-keys: headless reference unusable — paddle row blank (base={base} 7={s7} 9={s9})",
          file=sys.stderr)
    sys.exit(1)
if not s7[1] < base[0] or not s9[0] > base[1]:
    print(f"t2-keys: headless reference does not prove direction: base={base} hex7={s7} hex9={s9}",
          file=sys.stderr)
    sys.exit(1)
print(f"t2-keys: headless reference — held hex 7 drives the paddle LEFT {base} -> {s7}, "
      f"hex 9 RIGHT {base} -> {s9} (paddle row y30, f75)")
EOF

# --- Part 2: real TUI under tmux (skipped only for the full-override sim) ---
SIM=0
[ -n "${T2_BEFORE:-}" ] && [ -n "${T2_AFTER_A:-}" ] && [ -n "${T2_AFTER_D:-}" ] && SIM=1
if [ "$SIM" -eq 0 ]; then
    tmux kill-session -t t2ui 2>/dev/null || true
    trap 'tmux kill-session -t t2ui 2>/dev/null || true' EXIT INT TERM
    tmux new-session -d -s t2ui -x 100 -y 40 'ls -la /; seq 30; exec bash'
    sleep 1
    tmux send-keys -t t2ui "$BIN --tui roms/br8kout.ch8" Enter
    sleep 3

    # capture-pane, retried while the paddle row is blank: the ROM XOR-erases
    # the paddle on rare single frames (measured headless: f55 of a p7 run),
    # so a capture can land on a blink — retry, never grade a blink frame.
    capture() {
        i=0
        while [ "$i" -lt 5 ]; do
            tmux capture-pane -p -t t2ui > "$1"
            if python3 -c 'import sys; l=open(sys.argv[1],encoding="utf-8").read().split("\n")[15]; sys.exit(0 if l.strip() else 1)' "$1"; then
                return 0
            fi
            i=$((i + 1))
            sleep 0.15
        done
        echo "t2-keys: harness error — paddle row blank in 5 captures of $1" >&2
        exit 1
    }
    burst() { # $1 = key; ~20 taps over ~1s, the test_tui_paddle_keys.py pattern
        i=0
        while [ "$i" -lt 20 ]; do
            tmux send-keys -t t2ui "$1"
            sleep 0.05
            i=$((i + 1))
        done
    }

    capture "$EV/t2-before.txt"
    burst a
    sleep 0.5
    capture "$EV/t2-after-a.txt"
    burst d
    sleep 0.5
    capture "$EV/t2-after-d.txt"
    tmux send-keys -t t2ui Escape
    sleep 0.3
    BEFORE="$EV/t2-before.txt"
    AFTER_A="$EV/t2-after-a.txt"
    AFTER_D="$EV/t2-after-d.txt"
else
    BEFORE="$T2_BEFORE"
    AFTER_A="$T2_AFTER_A"
    AFTER_D="$T2_AFTER_D"
fi

# --- Part 3: compare the paddle-row spans against the reference direction ---
python3 - "$BEFORE" "$AFTER_A" "$AFTER_D" <<'EOF'
import sys

def span(path):
    """Paddle span of pane row 15 (framebuffer y30): the LONGEST contiguous
    run of lit cells — the paddle is 6 px wide; the ball adds at most 1 px
    adjacent, and a lone ball pixel never wins the longest-run pick."""
    pane = open(path, encoding="utf-8").read().split("\n")
    row = pane[15] if len(pane) > 15 else ""
    lit = [i for i, c in enumerate(row) if c.strip()]
    if not lit:
        return None
    runs, run = [], [lit[0]]
    for x in lit[1:]:
        if x == run[-1] + 1:
            run.append(x)
        else:
            runs.append(run)
            run = [x]
    runs.append(run)
    r = max(runs, key=len)
    return (r[0], r[-1])

# Direction windows: a 20-tap burst drives the paddle ~60 px (calibrated in a
# real tmux session with the '7' arm, which maps to 0x7 on the pre-fix tree:
# (30,35) -> (34,39), cyclic LEFT 60). The window [40,63] is what makes the
# check DIRECTION-Discriminative: a wrong-direction (swapped) burst moves
# RIGHT by the same ~60 px, which reads as cyclic LEFT 64-60 = 4 — outside the
# window — while a legitimate LEFT move lands inside it. An inert key gives 0.
LO, HI = 40, 63

base = span(sys.argv[1])
after_a = span(sys.argv[2])
after_d = span(sys.argv[3])
if not (base and after_a and after_d):
    print(f"t2-keys: harness error — blank paddle row (before={base} after_a={after_a} after_d={after_d})",
          file=sys.stderr)
    sys.exit(1)

fails = []
# 'a' must move the paddle LEFT (the headless hex-7 direction), cyclically.
left = (base[0] - after_a[0]) % 64
if after_a == base or not LO <= left <= HI:
    fails.append(
        f"'a' burst did NOT move the paddle LEFT: row y30 span unchanged/ambiguous "
        f"({base} -> {after_a}, cyclic left shift {left} px, need {LO}..{HI}) — b'a' maps "
        f"to 0xA, inert for br8kout (headless reference: hex 7 = LEFT)")
# 'd' must move it RIGHT (the headless hex-9 direction) from where 'a' left it.
right = (after_d[0] - after_a[0]) % 64
if after_d == after_a or not LO <= right <= HI:
    fails.append(
        f"'d' burst did NOT move the paddle RIGHT: row y30 span unchanged/ambiguous "
        f"({after_a} -> {after_d}, cyclic right shift {right} px, need {LO}..{HI}) — b'd' maps "
        f"to 0xD, inert for br8kout (headless reference: hex 9 = RIGHT)")

if fails:
    print("t2-keys: FAIL (T2) —", file=sys.stderr)
    for f in fails:
        print(f"  {f}", file=sys.stderr)
    sys.exit(1)
print(f"t2-keys: 'a' moved the paddle LEFT {left} px ({base} -> {after_a}) and 'd' RIGHT "
      f"{right} px ({after_a} -> {after_d}) — matches the headless hex-7/hex-9 reference directions")
EOF
echo "t2-keys: PASS"