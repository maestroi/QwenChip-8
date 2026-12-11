#!/usr/bin/env python3
"""Ground-truth check: a single key tap must nudge, then stop.

PLAN.md fix item ("TUI holds keys forever"): terminals send no key-release,
so a frontend that sets keys down on press holds them forever — one 'd' tap
in br8kout slides the paddle continuously for 8+ s (QA saw 30+ s) with zero
further input, and the 6-keypad ROM's idle blink freezes on the first tap.
The frontend must synthesise a release so a tap nudges and a hold slides.

This check runs the real binary on a pty (checks/tui_pty.py's Pty, 24x80)
and reconstructs the drawn frames from the absolute-positioned half-block
rows in the output stream:

A. br8kout (launched directly): a single 'd' byte (press, no release — the
   terminal's real behaviour) moves the 6px paddle run off its start
   position, and the paddle then holds still — it must not keep sliding.
B. 6-keypad (through the list menu): a single '1' tap leaves the view
   animating (six samples over 1.2 s show more than one distinct frame) —
   a frozen screen means the held key swallowed the tap.

Detection is a stability filter, not a single sample: when the ball
momentarily sits beside the paddle the bottom row holds a 7-block run and a
one-frame read misreports the paddle (observed on the fixed binary: a clean
tap scored as "(34, 39) -> (33, 38) kept sliding"). StableRun therefore
returns a paddle position only after k consecutive identical reads; a paddle
that keeps sliding never stabilises, so the held-key failure still fails.

Usage: tui_tap.py            run the pty check against the real binary
       tui_tap.py --self-test  run the detection logic on synthetic frames

Exit 0 = the behaviour holds (or, in --self-test, all detection cases pass).
Ground: the paddle's 6px run width measured from the real ROM's frames, the
animation the ROM itself produces, and the observed ball-adjacent misread.
"""
import re
import sys
import time

import tui_pty
from tui_pty import BIN, GAME_STATUS, LIST_HINT, Pty, norm_title

FRAME_RE = re.compile(rb"\x1b\[(\d+);(\d+)H([^\x1b]*)")


def fail(msg):
    print(f"FAIL: {msg}", file=sys.stderr)
    sys.exit(1)


def last_frame(buf, start=0):
    """Reconstruct the newest drawn frame: {row_number: row_text}."""
    rows = {}
    for m in FRAME_RE.finditer(bytes(buf)[start:]):
        rows[int(m.group(1))] = m.group(3)
    return rows


def status_row(rows):
    for r, text in rows.items():
        if b"pause" in text:
            return r
    return None


def paddle_run(rows, status):
    """The br8kout paddle: the 6-column run on the bottom game row.

    Returns (min_col, max_col), or None when no clean 6px run exists (the
    ball temporarily merged with the paddle, or the paddle is mid-slide at
    the wrap edge)."""
    text = rows.get(status - 1, b"")
    if not text:
        return None
    s = tui_pty.ANSI_RE.sub(b"", text).decode("utf-8", "replace")
    best = None
    start = None
    for i, ch in enumerate(s + " "):
        if ch != " ":
            if start is None:
                start = i
            if i - start + 1 == 6:
                best = (start, i)
        else:
            start = None
    return best


class StableRun:
    """Returns a value only after `k` consecutive identical feeds.

    Transient misreads (the ball-adjacent 7-block frame) reset the streak;
    a value that keeps changing (the paddle sliding under a held key) never
    reaches the streak, so it is never reported."""

    def __init__(self, k=5):
        self.k = k
        self.run = None
        self.count = 0

    def feed(self, value):
        if value is None:
            self.run, self.count = None, 0
            return None
        if value == self.run:
            self.count += 1
        else:
            self.run, self.count = value, 1
        return self.run if self.count >= self.k else None


def stable_paddle(p, delay=0.0, k=5, interval=0.1, timeout=6.0):
    """Sample the drawn frames until the paddle has held the same 6px run
    for k consecutive reads; returns (min_col, max_col)."""
    if delay:
        time.sleep(delay)
    tracker = StableRun(k)
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        rows = last_frame(p.buf)
        st = status_row(rows)
        pad = paddle_run(rows, st) if st else None
        got = tracker.feed(pad)
        if got:
            return got
        time.sleep(interval)
    raise AssertionError(
        "no stable 6px paddle frame: the paddle is still sliding (a held "
        "key?), the ball is merged with it, or the game view never drew")


def frame_signature(buf, start=0):
    rows = last_frame(buf, start)
    st = status_row(rows)
    if not st:
        return None
    return b"|".join(rows.get(r, b"") for r in range(st - 16, st))


def check_br8kout_tap():
    p = Pty()
    try:
        p.wait("PROMPT> ")
        p.send(f"{BIN} {tui_pty.ROOT}/roms/br8kout.ch8\r")
        p.wait(GAME_STATUS)
        time.sleep(2.0)  # brick intro (~60 frames) done; ball in play
        p0 = stable_paddle(p)
        # A single tap: one press, no release (the terminal's real behaviour).
        p.send(b"d")
        p1 = stable_paddle(p, delay=0.5)
        time.sleep(0.7)
        p2 = stable_paddle(p)
        if p1 == p0:
            raise AssertionError("the 'd' tap never moved the paddle")
        if p1 != p2:
            raise AssertionError(
                f"the paddle kept sliding with no further input: "
                f"{p0} -> {p1} -> {p2} (keys held forever)")
        # A hold (terminal auto-repeat) must still slide: refresh the press
        # every 50 ms for 0.6 s, then let go.
        for _ in range(12):
            p.send(b"d")
            time.sleep(0.05)
        time.sleep(0.3)  # release synthesised 150 ms after the last press
        h1 = stable_paddle(p)
        time.sleep(1.0)
        h2 = stable_paddle(p)
        if h1 == p2:
            raise AssertionError("a held key did not slide the paddle")
        if h1 != h2:
            raise AssertionError(
                f"the paddle kept sliding after the hold ended: {h1} -> {h2}")
    finally:
        p.close()


def check_keypad_tap():
    p = Pty()
    try:
        p.wait("PROMPT> ")
        p.send(f"{BIN}\r")
        p.wait(LIST_HINT)
        deadline = time.monotonic() + 10.0
        screen = None
        while time.monotonic() < deadline:
            screen = tui_pty.list_screen(p.buf)
            if screen:
                break
            time.sleep(0.05)
        if not screen:
            raise AssertionError("the ROM list never rendered")
        idx = next(i for i, (_s, t, _h) in enumerate(screen)
                   if norm_title(t) == "keypad")
        p.send(b"\x1b[B" * idx)  # Down to Keypad
        time.sleep(0.3)
        p.send(b"\r")  # Enter -> the 6-keypad menu
        time.sleep(0.8)
        mark = len(p.buf)
        p.send(b"1")  # one tap: press only, no release
        frames = set()
        for _ in range(6):
            time.sleep(0.2)
            sig = frame_signature(p.buf, mark)
            if sig:
                frames.add(sig)
        if len(frames) < 2:
            raise AssertionError(
                "the 6-keypad view froze after a tap — the held key "
                "swallowed it (no release synthesised)")
    finally:
        p.close()


def _row(*runs):
    """A 64-column game row: each run is (start_col, width) of lit blocks."""
    cells = [" "] * 64
    for start, width in runs:
        for c in range(start, start + width):
            cells[c] = "\u2580"
    return "".join(cells).encode("utf-8")


def self_test():
    """The detection logic on synthetic frames — no binary, no pty.

    Expected values are the observed real ones: the paddle is a 6px run
    (cols 30-35 before a 'd' tap), and the ball-adjacent frame is the
    7-block run (cols 33-39) seen on the fixed binary when a clean tap was
    misreported as "kept sliding: (34, 39) -> (33, 38)"."""
    ok = True

    def check(name, got, want):
        nonlocal ok
        if got != want:
            ok = False
            print(f"FAIL: {name}: got {got!r}, want {want!r}", file=sys.stderr)

    rows = {1: _row((30, 6))}
    check("clean 6px run is the paddle", paddle_run(rows, 2), (30, 35))
    check("row without a 6px run has no paddle",
          paddle_run({1: _row((30, 1))}, 2), None)
    # The ball-adjacent misread, documented: a 7-block run reports its first
    # 6 columns — wrong on its own, which is why detection is a filter.
    check("ball-adjacent 7-block run misreads as its first 6 columns",
          paddle_run({1: _row((33, 7))}, 2), (33, 38))

    # The stability filter drops the transient misread and reports the true
    # run once five consecutive reads agree.
    tracker = StableRun(5)
    seen = [tracker.feed(pad) for pad in
          [(30, 35), (30, 35), (33, 38), (30, 35), (30, 35), (30, 35),
           (30, 35), (30, 35)]]
    check("transient ball-adjacent misread is filtered out",
          seen[-1], (30, 35))
    check("the misread frame alone never stabilises",
          StableRun(5).feed((33, 38)), None)

    # A paddle sliding under a held key never stabilises — the held-key
    # failure must still be caught by this check.
    sliding = StableRun(5)
    got = [sliding.feed(pad) for pad in
           [(30, 35), (34, 39), (38, 43), (42, 47), (46, 51), (50, 55)]]
    check("a sliding paddle never reports a stable run",
          any(g is not None for g in got), False)

    # A ball-merged frame (no clean run) resets the streak.
    merged = StableRun(5)
    merged.feed((30, 35))
    merged.feed(None)
    merged.feed((30, 35))
    check("a None read resets the streak",
          merged.feed((30, 35)), None)

    if not ok:
        sys.exit(1)
    print("tap self-test ok: 6px paddle run detected, ball-adjacent "
          "misread filtered, sliding paddle never stabilises")


def main():
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        self_test()
        return
    if len(sys.argv) != 1:
        raise SystemExit("usage: tui_tap.py [--self-test]")
    try:
        check_br8kout_tap()
    except AssertionError as e:
        fail(f"br8kout tap: {e}")
    try:
        check_keypad_tap()
    except AssertionError as e:
        fail(f"6-keypad tap: {e}")
    print("tap ok: br8kout 'd' tap nudges then stops within ~0.5 s; "
          "6-keypad keeps animating after a tap")


if __name__ == "__main__":
    main()
