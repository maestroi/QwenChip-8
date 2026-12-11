#!/usr/bin/env python3
"""End-to-end proof: typing 'a' in the TUI visibly moves the Br8kout paddle.

T2 (urgent user bug, TICKETS.md): the TUI must use the exact COSMAC VIP map
(ASDF -> 7/8/9/E), so the Br8kout paddle (hex 7/9) is driven with the
keyboard keys 'a' (LEFT) and 'd' (RIGHT) — the digit-key arms are gone. The
headless `--input` path keeps the hex keys (unaffected by T2); this test only
drives the TUI.

Drives the real binary `chip8-cli --tui roms/br8kout.ch8` under a python3 pty
(TERM set, 80x24, absolute-deadline idle drain — the two harness gotchas the
M6 ux report records), decodes every half-block redraw into a 64x32 grid and
asserts:

  (a) stability control — two consecutive no-key captures give the IDENTICAL
      lit row-30 span (a spuriously drifting span is exactly how the earlier
      trivially-green pty attempts passed on the pre-change code);
  (b) after a 'a' burst the row-30 span DIFFERS from the baseline — never
      "moves and comes back", which would also hold for an inert key;
  (c) the shifted span PERSISTS >=1s after the burst ends (no snap-back to
      baseline);
  (d) a fresh second pty session reproduces the shift on a single tap;
  (e) session 3: six 'a' repeats from a fresh baseline drive the paddle
      >= 22 px from baseline into a WALL region (either wall) — repeats keep
      the key down, so the paddle is driven continuously (headless ground
      truth: a held key drives the paddle to a wall, hold 7 -> x58-63 /
      hold 9 -> x2-7); the old release scheduling toggled it off every
      8 frames and six repeats drifted it only ~14-18 px. Deliberately
      direction-agnostic: a later item corrects the TUI key-to-direction
      mapping, and this must not lock in the current direction;
  (f) session 4: six 'd' repeats from a fresh baseline likewise drive the
      paddle into a wall region (the other paddle key).

Negative control (required before trusting this test): copy the repo to
/tmp, delete the `b'a' => Some(0x7),` arm from chip8-cli/src/tui.rs, rebuild
and run this file there — (a) stays stable and (b) FAILS, because the burst
then does nothing. Run: python3 tests/test_tui_paddle_keys.py  (exit 0 = pass)
"""

import os
import pty
import select
import struct
import subprocess
import sys
import termios
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "debug", "chip8-cli")
ROM = os.path.join(ROOT, "roms", "br8kout.ch8")

FULL = b"\xe2\x96\x88"  # U+2588 both screen rows lit
TOP = b"\xe2\x96\x80"   # U+2580 top row only
BOT = b"\xe2\x96\x84"   # U+2584 bottom row only

PADDLE_ROW = 30  # br8kout paddle row, measured headless (NOTES 2026-12-11)


def parse_line(line):
    """One 64-cell char line -> list of (top, bottom) bools, or None if
    malformed/truncated. Cells are 1-byte spaces or 3-byte UTF-8 glyphs."""
    cells = []
    i = 0
    while i < len(line):
        if line[i] == 0x20:
            cells.append((False, False))
            i += 1
        elif line[i:i + 3] == FULL:
            cells.append((True, True))
            i += 3
        elif line[i:i + 3] == TOP:
            cells.append((True, False))
            i += 3
        elif line[i:i + 3] == BOT:
            cells.append((False, True))
            i += 3
        else:
            return None
    return cells if len(cells) == 64 else None


def decode_last_frame(data):
    """Return the last fully-formed 64x32 grid (list of 32 x-sets) in the
    redraw stream, or None. Chunks are split on the \\x1b[H home cursor that
    precedes every redraw; a chunk cut mid-line fails parse_line's cell
    count, so a partial final frame is never decoded."""
    for chunk in reversed(data.split(b"\x1b[H")):
        lines = chunk.split(b"\n")
        if len(lines) < 16:
            continue
        grid = [set() for _ in range(32)]
        bad = False
        for i in range(16):
            # T1 landed "\r\n" row endings (raw mode has no ONLCR); the
            # trailing \r is not a cell — strip it before parsing.
            cells = parse_line(lines[i].rstrip(b"\r"))
            if cells is None:
                bad = True
                break
            for x, (top, bottom) in enumerate(cells):
                if top:
                    grid[2 * i].add(x)
                if bottom:
                    grid[2 * i + 1].add(x)
        if not bad:
            return grid
    return None


def span(grid, row=PADDLE_ROW):
    return tuple(sorted(grid[row]))


def open_tui():
    """Fork a fresh TUI session under a pty; return (pid, fd)."""
    os.environ["TERM"] = "xterm"
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(BIN, [BIN, "--tui", ROM])
        os._exit(127)
    try:
        import fcntl

        fcntl.ioctl(
            fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0)
        )
    except OSError:
        pass
    return pid, fd


def make_drain(fd):
    def drain(deadline):
        """Read until an ABSOLUTE deadline (a timer reset on every redraw
        chunk would hang the harness — the ux report's first gotcha)."""
        buf = b""
        while time.time() < deadline:
            r, _, _ = select.select([fd], [], [], 0.05)
            if fd in r:
                try:
                    d = os.read(fd, 65536)
                except OSError:
                    break
                if not d:
                    break
                buf += d
        return buf
    return drain


def close_tui(pid, fd, drain):
    """Send Esc, drain until the child exits; return (exit_status, tty
    attrs captured before closing the fd)."""
    os.write(fd, b"\x1b")  # Esc
    status = None
    deadline = time.time() + 2.0
    while time.time() < deadline:
        p, st = os.waitpid(pid, os.WNOHANG)
        if p == pid:
            status = os.waitstatus_to_exitcode(st)
            break
        drain(time.time() + 0.05)
    if status is None:
        os.kill(pid, 9)
        os.waitpid(pid, 0)
        status = -1
    attrs = termios.tcgetattr(fd)
    os.close(fd)
    return status, attrs


def main():
    if not os.path.isfile(BIN):
        subprocess.run(["cargo", "build", "--workspace"], cwd=ROOT, check=True)
    assert os.path.isfile(ROM), "test ROM missing: %s" % ROM

    os.environ["TERM"] = "xterm"
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(BIN, [BIN, "--tui", ROM])
        os._exit(127)
    try:
        import fcntl

        fcntl.ioctl(
            fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0)
        )
    except OSError:
        pass

    def drain(deadline):
        """Read until an ABSOLUTE deadline (a timer reset on every redraw
        chunk would hang the harness — the ux report's first gotcha)."""
        buf = b""
        while time.time() < deadline:
            r, _, _ = select.select([fd], [], [], 0.05)
            if fd in r:
                try:
                    d = os.read(fd, 65536)
                except OSError:
                    break
                if not d:
                    break
                buf += d
        return buf

    t0 = time.time()
    data = drain(t0 + 1.0)
    base = decode_last_frame(data)
    assert base is not None, "no decodable frame in first 1s of TUI output"
    data += drain(time.time() + 0.4)
    ctrl = decode_last_frame(data)
    assert ctrl is not None, "no decodable frame in control window"

    # (a) stability control: no keys typed -> row-30 span must be identical.
    assert span(base) == span(ctrl), (
        "stability control failed: no-key spans differ (%r vs %r) — the "
        "screen drifts on its own, this run proves nothing" % (span(base), span(ctrl))
    )
    baseline = span(ctrl)
    assert baseline, "row %d is blank in the control frame — not br8kout" % PADDLE_ROW

    # (b) 'a' burst: taps every 100 ms for 2 s, then the span must differ.
    for _ in range(20):
        os.write(fd, b"a")
        data += drain(time.time() + 0.1)
    data += drain(time.time() + 0.4)
    after = decode_last_frame(data)
    assert after is not None, "no decodable frame after the 'a' burst"
    moved = span(after)
    assert moved != baseline, (
        "row %d span unchanged after a 'a' burst (%r) — the TUI paddle key "
        "does nothing end to end" % (PADDLE_ROW, moved)
    )
    print("(a) stability control OK: no-key row-%d span identical (%d px)"
          % (PADDLE_ROW, len(baseline)))
    print("(b) 'a' burst moved row %d: %r -> %r" % (PADDLE_ROW, baseline, moved))

    # (c) durability: the shifted span must persist >=1s after the burst.
    data += drain(time.time() + 1.2)
    persist = decode_last_frame(data)
    assert persist is not None, "no decodable frame in the 1.2s persistence window"
    assert span(persist) != baseline, (
        "row %d snapped back to baseline %r within 1.2s after the burst "
        "(saw %r) — the 'a' response is not durable"
        % (PADDLE_ROW, baseline, span(persist))
    )
    print("(c) shift persists 1.2s after burst: row %d still %r"
          % (PADDLE_ROW, span(persist)))

    status, attrs = close_tui(pid, fd, drain)
    assert status == 0, "session 1: TUI must exit 0 on Esc, got %s" % status
    assert attrs[3] & termios.ECHO, "terminal ECHO not restored"
    assert attrs[3] & termios.ICANON, "terminal ICANON not restored"

    # Session 2: a fresh pty must reproduce the shift on a single tap.
    pid, fd = open_tui()
    drain = make_drain(fd)
    data = drain(time.time() + 1.4)
    base2 = decode_last_frame(data)
    assert base2 is not None, "session 2: no decodable frame in first 1.4s"
    baseline2 = span(base2)
    assert baseline2, "session 2: row %d blank — not br8kout" % PADDLE_ROW

    os.write(fd, b"a")  # single tap
    data += drain(time.time() + 0.5)
    tap = decode_last_frame(data)
    assert tap is not None, "session 2: no decodable frame after the tap"
    tap_span = span(tap)
    assert tap_span != baseline2, (
        "session 2 (fresh pty): row %d unchanged after a single 'a' tap "
        "(%r) — the shift does not reproduce" % (PADDLE_ROW, tap_span)
    )
    print("(d) fresh session reproduces the shift: %r -> %r"
          % (baseline2, tap_span))

    status, attrs = close_tui(pid, fd, drain)
    assert status == 0, "session 2: TUI must exit 0 on Esc, got %s" % status
    assert attrs[3] & termios.ECHO, "terminal ECHO not restored"
    assert attrs[3] & termios.ICANON, "terminal ICANON not restored"

    # (e) session 3: six 'a' repeats from a fresh baseline must drive the
    # paddle >= 22 px from baseline into a WALL region (either wall). With
    # the release-scheduling fix a repeat cancels the pending release, so a
    # held/repeated key stays down and the paddle is driven continuously to
    # the wall (headless ground truth: a held key drives the paddle to a
    # wall — hold 7 -> x58-63, hold 9 -> x2-7). The check is deliberately
    # DIRECTION-agnostic: the TUI's key-to-direction mapping is corrected by
    # a later PLAN item, and this must not lock in the current direction.
    # The old scheduling toggled the key off every 8 frames: six repeats
    # drifted it only ~14-18 px — never a wall; an inert key never moves it.
    pid, fd = open_tui()
    drain = make_drain(fd)
    data = drain(time.time() + 0.6)
    base3 = decode_last_frame(data)
    assert base3 is not None, "session 3: no decodable frame in first 0.6s"
    baseline3 = span(base3)
    assert baseline3, "session 3: row %d blank — not br8kout" % PADDLE_ROW
    for _ in range(6):
        os.write(fd, b"a")
        data += drain(time.time() + 0.1)
    # sample immediately: the paddle is clamped at the wall while the key
    # is held (8 frames after the last press); a later sample can catch the
    # post-wall wrap/reset state instead.
    seven = decode_last_frame(data)
    assert seven is not None, "session 3: no decodable frame after the burst"
    seven_span = span(seven)
    assert seven_span and (seven_span[0] <= 8 or seven_span[0] >= 52), (
        "6x 'a' repeats did not drive row %d >= 22 px from baseline %r to "
        "a wall region (span %r) — repeats do not keep the key down"
        % (PADDLE_ROW, baseline3, seven_span)
    )
    print("(e) 6x 'a' repeats drove row %d to a wall region: %r -> %r"
          % (PADDLE_ROW, baseline3, seven_span))

    # (f) session 4: six 'd' repeats from a fresh baseline must drive the
    # paddle >= 22 px from baseline into a WALL region — the other documented
    # paddle key (headless ground truth: hold 7 -> x58-63, hold 9 -> x2-7;
    # the two keys push the paddle to walls). Direction-agnostic for the
    # same reason as (e): a later PLAN item corrects the TUI key-to-direction
    # mapping, and this check must not lock in the current direction.
    pid, fd = open_tui()
    drain = make_drain(fd)
    data = drain(time.time() + 0.6)
    base4 = decode_last_frame(data)
    assert base4 is not None, "session 4: no decodable frame in first 0.6s"
    baseline4 = span(base4)
    assert baseline4, "session 4: row %d blank — not br8kout" % PADDLE_ROW
    for _ in range(6):
        os.write(fd, b"d")
        data += drain(time.time() + 0.1)
    nine = decode_last_frame(data)
    assert nine is not None, "session 4: no decodable frame after the burst"
    nine_span = span(nine)
    assert nine_span and (nine_span[0] <= 8 or nine_span[0] >= 52), (
        "6x 'd' repeats did not drive row %d >= 22 px from baseline %r to "
        "a wall region (span %r) — repeats do not keep the key down"
        % (PADDLE_ROW, baseline4, nine_span)
    )
    print("(f) 6x 'd' repeats drove row %d to a wall region: %r -> %r"
          % (PADDLE_ROW, baseline4, nine_span))

    status, attrs = close_tui(pid, fd, drain)
    assert status == 0, "session 2: TUI must exit 0 on Esc, got %s" % status
    assert attrs[3] & termios.ECHO, "terminal ECHO not restored"
    assert attrs[3] & termios.ICANON, "terminal ICANON not restored"
    print("exit 0, terminal restored — tui paddle keys 'a'/'d': PASS")


if __name__ == "__main__":
    main()