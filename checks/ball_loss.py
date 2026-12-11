#!/usr/bin/env python3
"""Ground-truth check: losing the ball shows feedback, then the game restarts.

PLAN.md fix item ("Losing the ball gives no feedback — the screen clears and
bricks silently redraw"): br8kout drops the ball, clears the screen to 0 lit
pixels and redraws the bricks with no indication. Measured on the real ROM
headless (no keys, 7 inst/frame + 60 Hz tick): the screen clears at frames
340, 864, 1386, ... — deterministic, ~5.7 s of play at the 60 fps draw rate.
The frontend must show a visible "BALL LOST" indication when the screen
clears, and the game must restart (bricks redraw) afterwards.

Runs the real binary on a pty (checks/tui_pty.py's Pty, 24x80): launches
br8kout, waits for the banner in the output stream (deadline 30 s), then
waits for the game rows to regain brick pixels (the redraw). Exit 0 = both
happened, banner first. CHIP8_TUI_BIN points the check at another build —
the pre-fix binary must fail it (no banner ever appears).

Usage: ball_loss.py
"""
import os
import sys
import time

import tui_pty
from tui_pty import BIN, GAME_STATUS, ROOT, Pty
from tui_tap import last_frame, status_row

BANNER = b"BALL LOST"
BANNER_TIMEOUT = 30.0  # loss at ROM frame 340 ~ 5.7 s; half speed would be 11.4 s
RESTART_TIMEOUT = 10.0
BRICK_PIXELS_MIN = 150  # full brick field is ~288 px; intro passes 253 by f52


def fail(msg):
    print(f"FAIL: {msg}", file=sys.stderr)
    sys.exit(1)


def game_pixels(buf, start=0):
    """Lit pixels in the newest drawn frame's 16 game rows (0 = no frame)."""
    rows = last_frame(buf, start)
    st = status_row(rows)
    if not st:
        return 0
    total = 0
    for r in range(st - 16, st):
        text = tui_pty.ANSI_RE.sub(b"", rows.get(r, b"")).decode("utf-8", "replace")
        total += sum(1 for ch in text if ch != " ")
    return total


def main():
    p = Pty()
    try:
        p.wait("PROMPT> ")
        p.send(f"{BIN} {ROOT}/roms/br8kout.ch8\r")
        p.wait(GAME_STATUS)
        mark = len(p.buf)
        # 1. The banner: the frontend must show it when the ball drops.
        deadline = time.monotonic() + BANNER_TIMEOUT
        banner_at = None
        while time.monotonic() < deadline:
            with p.lock:
                i = bytes(p.buf).find(BANNER, mark)
            if i >= 0:
                banner_at = i
                break
            time.sleep(0.05)
        if banner_at is None:
            fail(
                f"no {BANNER.decode()!r} banner within {BANNER_TIMEOUT:.0f} s of "
                "play — the ball drop clears the screen with no feedback "
                "(the ROM restarts silently)"
            )
        # 2. The restart: after the banner, the game rows regain brick pixels.
        deadline = time.monotonic() + RESTART_TIMEOUT
        while time.monotonic() < deadline:
            if game_pixels(p.buf, banner_at) >= BRICK_PIXELS_MIN:
                break
            time.sleep(0.1)
        else:
            fail("after the banner the bricks never redrew — the game did not restart")
        # 3. The game is still live: the view keeps drawing frames.
        n0 = len(p.buf)
        time.sleep(0.5)
        if len(p.buf) <= n0:
            fail("the view stopped drawing after the restart")
    finally:
        p.close()
    print(
        "ball-loss ok: BALL LOST shown at the ball drop (screen clear), "
        "bricks redraw — game restarts, view keeps drawing"
    )


if __name__ == "__main__":
    if os.environ.get("CHIP8_TUI_BIN"):
        print(f"(using CHIP8_TUI_BIN={BIN})", file=sys.stderr)
    main()