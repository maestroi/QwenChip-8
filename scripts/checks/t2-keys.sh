#!/bin/sh
# T2 check (urgent user bug, TICKETS T2): the TUI must use the exact COSMAC
# VIP key map (ASDF -> 7/8/9/E), so the Br8kout paddle answers 'a' = LEFT
# (hex 7) and 'd' = RIGHT (hex 9) in the real TUI over SSH.
#
# tmux harness (the t1-screen.sh pattern): 100x40 pane seeded with shell
# text, `chip8-cli --tui roms/br8kout.ch8`. The paddle row (framebuffer
# y30 = pane row 15) is compared against a KNOWN-GOOD headless reference:
# `--input` scripts holding hex 7 (= LEFT) and hex 9 (= RIGHT), the
# direction proven by m5/m6/t1 on the headless hex path — never the TUI's
# own bytes.
#
# REWORKED 2026-12-11 (fix increment, PLAN "Urgent — T2" item 2): the old
# design captured ONE pane after each 20-tap burst and demanded a cyclic
# shift in [40,63]. Measured after the fix: a 20-tap burst drives the
# paddle ~28-64 px cyclically (one run landed at exactly 64 px = a full
# wrap, back to the baseline span — indistinguishable from "did not
# move"; another landed 28 px right, below the old window). A single
# post-burst capture cannot grade that. The tmux leg now SAMPLES the
# paddle row every 0.15 s during and after each burst and accepts the
# first sample whose longest-run span (>= 4 cells — paddle-sized, never
# the 1 px ball) moved 4..31 px CYCLICALLY in the reference direction:
# 4 px clears ball noise, 31 px is under half the row so the direction is
# unambiguous (a swapped burst reads as 64-x >= 33 and is rejected).
#
# Negative-control hooks (t1-screen.sh T1_REF_PPM pattern): T2_BEFORE,
# T2_AFTER_A, T2_AFTER_D override the three spans (all three must be set;
# the tmux leg is then skipped). Simulated fixed state for the new window:
# 'a' LEFT 20 px ((30,35) -> (10,15)), 'd' RIGHT 20 px ((10,15) ->
# (30,35)) -> exit 0; a direction-swapped or inert state -> exit 1.
set -eu
SELF=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
# Text report: run the whole check with output captured to t2-keys.txt
# (overwrite, never numbered copies), then print it. The env guard makes the
# re-exec run exactly once; the exit code survives (no pipe status loss).
if [ "${T2_INTEE:-}" != "1" ]; then
    export T2_INTEE=1
    # Guard the re-exec: under `set -e` a failing inner script would abort
    # the wrapper BEFORE the report is printed (QA 2026-12-11: the RED path
    # printed nothing to stdout); capture the exit code and always cat.
    rc=0
    sh "$SELF" > "$EV/t2-keys.txt" 2>&1 || rc=$?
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

# --- Part 2+3: the real TUI under tmux (or the SIM override panes) ---------
# One python driver for both modes: in SIM mode the three spans come from
# T2_BEFORE/T2_AFTER_A/T2_AFTER_D pane files; otherwise a live tmux session
# is driven with 'a'/'d' bursts and the paddle row is sampled every 0.15 s.
SIM=0
[ -n "${T2_BEFORE:-}" ] && [ -n "${T2_AFTER_A:-}" ] && [ -n "${T2_AFTER_D:-}" ] && SIM=1
rc=0
python3 - "$EV" "$BIN" "$SIM" "${T2_BEFORE:-}" "${T2_AFTER_A:-}" "${T2_AFTER_D:-}" <<'EOF' || rc=$?
import atexit
import shutil
import subprocess
import sys
import threading
import time

EV, BIN, SIM, f_before, f_after_a, f_after_d = sys.argv[1:7]
LO, HI = 4, 31  # paddle-sized move, under half the row: direction unambiguous


def pane_span(path):
    """Longest contiguous run of lit cells in pane row 15 (framebuffer y30),
    paddle-sized only (>= 4 cells; the ball is 1 px). None if blank/small."""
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
    return (r[0], r[-1]) if len(r) >= 4 else None


def cyc(a, b):
    """Cyclic pixel shift a->b on the 64px row (the paddle WRAPS)."""
    return (b[0] - a[0]) % 64


def burst_sample(key, from_span, direction, seen):
    """Send 20 tmux taps (~1s — the tests/test_tui_paddle_keys.py pattern)
    in a background thread WHILE sampling the paddle row every 0.15s, so
    movement is caught while it is still small (the full 20-tap burst moves
    the paddle 28-64 px cyclically — measured — and at exactly 64 px it
    wraps back to the baseline span, indistinguishable from "no move").
    Returns the first span whose cyclic move from from_span is in [LO,HI]
    for `direction` ('left'/'right'), else None. Blank/blink frames and
    sub-LO noise (the 1 px ball) are skipped."""
    def run():
        for _ in range(20):
            subprocess.run(["tmux", "send-keys", "-t", "t2ui", key], check=True)
            time.sleep(0.05)

    t = threading.Thread(target=run)
    t.start()
    deadline = time.time() + 2.3  # burst ~1.3s + 1.0s tail
    result = None
    while time.time() < deadline:
        time.sleep(0.15)
        subprocess.run(["tmux", "capture-pane", "-p", "-t", "t2ui"],
                       stdout=open(f"{EV}/t2-sample.txt", "w"), check=True)
        s = pane_span(f"{EV}/t2-sample.txt")
        if s is None or s == from_span:
            continue
        seen.append(s)
        move = cyc(from_span, s)
        if direction == "left":
            move = (-move) % 64
        if LO <= move <= HI:
            result = s
            break
    t.join(timeout=2.0)
    return result


fails = []
if SIM == "1":
    base = pane_span(f_before)
    after_a = pane_span(f_after_a)
    after_d = pane_span(f_after_d)
    if not (base and after_a and after_d):
        print(f"t2-keys: harness error — blank/undersized paddle row "
              f"(before={base} after_a={after_a} after_d={after_d})", file=sys.stderr)
        sys.exit(1)
    left = (-cyc(base, after_a)) % 64
    right = cyc(after_a, after_d)
    if not LO <= left <= HI:
        fails.append(f"'a' did NOT move the paddle LEFT: {base} -> {after_a}, "
                     f"cyclic left shift {left} px, need {LO}..{HI}")
    if not LO <= right <= HI:
        fails.append(f"'d' did NOT move the paddle RIGHT: {after_a} -> {after_d}, "
                     f"cyclic right shift {right} px, need {LO}..{HI}")
    print(f"t2-keys: SIM mode — 'a' left {left} px ({base} -> {after_a}), "
          f"'d' right {right} px ({after_a} -> {after_d})")
else:
    subprocess.run(["tmux", "kill-session", "-t", "t2ui"],
                   capture_output=True)  # may not exist
    atexit.register(lambda: subprocess.run(
        ["tmux", "kill-session", "-t", "t2ui"], capture_output=True))
    subprocess.run(["tmux", "new-session", "-d", "-s", "t2ui", "-x", "100",
                    "-y", "40", "ls -la /; seq 30; exec bash"], check=True)
    time.sleep(1)
    subprocess.run(["tmux", "send-keys", "-t", "t2ui",
                    f"{BIN} --tui roms/br8kout.ch8"], check=True)
    subprocess.run(["tmux", "send-keys", "-t", "t2ui", "Enter"], check=True)
    time.sleep(3)

    # baseline: retry while the paddle row is blank (round transitions erase
    # it; the ROM XOR-erases the paddle on rare single frames too).
    base = None
    deadline = time.time() + 2.0
    while base is None and time.time() < deadline:
        subprocess.run(["tmux", "capture-pane", "-p", "-t", "t2ui"],
                       stdout=open(f"{EV}/t2-before.txt", "w"), check=True)
        base = pane_span(f"{EV}/t2-before.txt")
        if base is None:
            time.sleep(0.15)
    if base is None:
        print("t2-keys: harness error — paddle row blank in 2s of captures",
              file=sys.stderr)
        sys.exit(1)

    seen = []
    after_a = burst_sample("a", base, "left", seen)
    if after_a is None:
        fails.append(f"'a' burst produced no LEFT move of {LO}..{HI} px from "
                     f"{base} within 2.3s (observed spans: {seen[-4:]}) — "
                     f"the TUI paddle does not answer 'a'")
    else:
        left = (-cyc(base, after_a)) % 64
        shutil.copyfile(f"{EV}/t2-sample.txt", f"{EV}/t2-after-a.txt")

    seen = []
    if after_a is not None:
        after_d = burst_sample("d", after_a, "right", seen)
        if after_d is None:
            fails.append(f"'d' burst produced no RIGHT move of {LO}..{HI} px "
                         f"from {after_a} within 2.3s (observed spans: "
                         f"{seen[-4:]}) — the TUI paddle does not answer 'd'")
        else:
            right = cyc(after_a, after_d)
            shutil.copyfile(f"{EV}/t2-sample.txt", f"{EV}/t2-after-d.txt")
            print(f"t2-keys: 'a' moved the paddle LEFT {left} px "
                  f"({base} -> {after_a}) and 'd' RIGHT {right} px "
                  f"({after_a} -> {after_d}) — matches the headless "
                  f"hex-7/hex-9 reference directions")
    subprocess.run(["tmux", "send-keys", "-t", "t2ui", "Escape"], check=True)

if fails:
    print("t2-keys: FAIL (T2) —", file=sys.stderr)
    for f in fails:
        print(f"  {f}", file=sys.stderr)
    sys.exit(1)
EOF
if [ "$rc" -eq 0 ]; then
    echo "t2-keys: PASS"
fi
exit $rc