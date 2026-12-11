#!/usr/bin/env python3
"""End-to-end proof: typing '7' in the TUI visibly moves the Br8kout paddle.

Drives the real binary `chip8-cli --tui roms/br8kout.ch8` under a python3 pty
(TERM set, 80x24, absolute-deadline idle drain — the two harness gotchas the
M6 ux report records), decodes every half-block redraw into a 64x32 grid and
asserts TWO things:

  (a) stability control — two consecutive no-key captures give the IDENTICAL
      lit row-30 span (a spuriously drifting span is exactly how the earlier
      trivially-green pty attempts passed on the pre-change code);
  (b) after a '7' burst the row-30 span DIFFERS from the baseline — never
      "moves and comes back", which would also hold for an inert key.

Negative control (required before trusting this test): copy the repo to
/tmp, delete the `b'7' => Some(0x7),` arm from chip8-cli/src/tui.rs, rebuild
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
            cells = parse_line(lines[i])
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

    # (b) '7' burst: taps every 100 ms for 2 s, then the span must differ.
    for _ in range(20):
        os.write(fd, b"7")
        data += drain(time.time() + 0.1)
    data += drain(time.time() + 0.4)
    after = decode_last_frame(data)
    assert after is not None, "no decodable frame after the '7' burst"
    moved = span(after)
    assert moved != baseline, (
        "row %d span unchanged after a '7' burst (%r) — the TUI paddle key "
        "does nothing end to end" % (PADDLE_ROW, moved)
    )
    print("(a) stability control OK: no-key row-%d span identical (%d px)"
          % (PADDLE_ROW, len(baseline)))
    print("(b) '7' burst moved row %d: %r -> %r" % (PADDLE_ROW, baseline, moved))

    os.write(fd, b"\x1b")  # Esc
    status = None
    deadline = time.time() + 2.0
    while time.time() < deadline:
        p, st = os.waitpid(pid, os.WNOHANG)
        if p == pid:
            status = os.waitstatus_to_exitcode(st)
            break
        data += drain(time.time() + 0.05)
    if status is None:
        os.kill(pid, 9)
        os.waitpid(pid, 0)
        status = -1
    attrs = termios.tcgetattr(fd)
    os.close(fd)
    assert status == 0, "TUI must exit 0 on Esc, got %s" % status
    assert attrs[3] & termios.ECHO, "terminal ECHO not restored"
    assert attrs[3] & termios.ICANON, "terminal ICANON not restored"
    print("exit 0, terminal restored — tui paddle key '7': PASS")


if __name__ == "__main__":
    main()