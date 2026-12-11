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
   position, and the paddle then holds still (two samples 1 s apart are
   identical) — it must not keep sliding.
B. 6-keypad (through the list menu): a single '1' tap leaves the view
   animating (six samples over 1.2 s show more than one distinct frame) —
   a frozen screen means the held key swallowed the tap.

Exit 0 = both behaviours hold. Ground: the paddle's 6px run width measured
from the real ROM's frames, and the animation the ROM itself produces.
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


def wait_paddle(p, timeout=5.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        rows = last_frame(p.buf)
        st = status_row(rows)
        if st:
            pad = paddle_run(rows, st)
            if pad:
                return pad
        time.sleep(0.05)
    raise AssertionError("no clean 6px paddle frame seen (paddle sliding "
                         "with no input, or ball merged with it)")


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
        p0 = wait_paddle(p)
        # A single tap: one press, no release (the terminal's real behaviour).
        p.send(b"d")
        time.sleep(0.5)
        p1 = wait_paddle(p, timeout=3.0)
        time.sleep(0.7)
        p2 = wait_paddle(p, timeout=3.0)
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
        h1 = wait_paddle(p, timeout=3.0)
        time.sleep(1.0)
        h2 = wait_paddle(p, timeout=3.0)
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


def main():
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