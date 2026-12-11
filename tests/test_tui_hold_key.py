#!/usr/bin/env python3
"""End-to-end proof: a HELD 'a' in the TUI moves the Br8kout paddle smoothly,

T2 (urgent user bug, TICKETS.md): the TUI uses the exact COSMAC VIP map
(ASDF -> 7/8/9/E), so the paddle (hex 7/9) is held with keyboard 'a'/'d';
the headless `--input` reference below still uses the hex keys (that path is
unaffected by T2 and is the known-good direction ground truth).
in the same direction as the headless key-7 hold, with no stalls.

The 2026-12-11 [ux] M6 diagnosis: each stdin byte scheduled its own release
8 frames later and a re-press never cancelled it, so a held/repeated key
toggled off every 8 frames — jerky steps with stalls. The scheduling fix
(chip8-cli/tests/tui_hold_key.rs) keeps a re-pressed key down; this test
proves the e2e behaviour: ~30Hz 'a' repeats drive the paddle continuously.

Direction ground truth is MEASURED IN-TEST, not assumed: the headless
`--input` path (press 7 held at frame 40) is sampled at two deterministic
frame counts before the paddle wraps at the wall, and the TUI movement is
required to go the SAME way. (Measured 2026-12-11: hold-7 moves LEFT
4px/5 frames, f60 x22-28 -> f70 x14-20, then WRAPS at the wall — the old
"x58-63 RIGHT" note was a post-wrap sample; the paddle wraps, so direction
must be judged on the shortest circular delta, and a late sample can land
on the other side.)

Assertions:
  (a) stability control — two consecutive no-key captures give the IDENTICAL
      row-30 span (a drifting span is how earlier trivially-green attempts
      passed);
  (b) the headless reference itself moves >=4px (else the reference is
      unusable and the test fails loudly);
  (c) TUI: from the first window that moves >=4px in the headless direction,
      at least 3 successive 250ms windows ALL move >=4px in that SAME
      direction (no stall, no reversal — the old toggling code stalls every
      ~8 frames) with >=8px total movement.

Negative control (required): clone the repo to /tmp, revert the release
scheduling fix in chip8-cli/src/tui.rs (PendingReleases::press without the
retain-cancel), rebuild, run this file there — the jerky stalled movement
must FAIL (c). Run: python3 tests/test_tui_hold_key.py  (exit 0 = pass)
"""

import os
import pty
import select
import struct
import subprocess
import sys
import tempfile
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
    """Last fully-formed 64x32 grid in the redraw stream, or None."""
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
    return tuple(sorted(grid[row])) if grid else None


def center(s):
    return sum(s) / len(s)


def cdelta(a, b):
    """Signed circular delta a->b on the 64px row (the paddle WRAPS at the
    wall), as the shortest signed step: in (-32, 32]."""
    return ((b - a + 32) % 64) - 32


def headless_paddle_span(script, frames):
    """Run the real binary headless with a key script, return the row-30 lit
    x-span of the final PPM (or None if row 30 is blank)."""
    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as kf:
        kf.write(script)
        kpath = kf.name
    ppath = kpath + ".ppm"
    r = subprocess.run(
        [BIN, "--frames", str(frames), "--input", kpath,
         "--screenshot", ppath, ROM],
        capture_output=True,
    )
    os.unlink(kpath)
    assert r.returncode == 0, "headless reference run failed: %s" % r.stderr.decode()
    data = open(ppath, "rb").read()
    os.unlink(ppath)
    toks, i = [], 0
    while len(toks) < 4:  # P6 <w> <h> <maxval> <ws>
        j = i
        while data[j] not in b" \n\r\t":
            j += 1
        toks.append(data[i:j])
        i = j + 1
    assert toks[0] == b"P6"
    w = int(toks[1])
    off = PADDLE_ROW * w * 3
    lit = [x for x in range(w) if data[off + x * 3:off + x * 3 + 3] != b"\x00\x00\x00"]
    return tuple(lit) if lit else None


def headless_direction():
    """Direction of the headless held-key-7 paddle movement, measured at two
    deterministic frame counts INSIDE the paddle's movement window and before
    the wall wrap (press 7 held at frame 40; f60 -> f70 measured 12px one
    way). Returns (sign, span60, span70); sign -1 = LEFT, +1 = RIGHT."""
    a = headless_paddle_span("40 7 press\n", 60)
    b = headless_paddle_span("40 7 press\n", 70)
    assert a and b, (
        "headless reference row %d blank at f60/f70 (%r/%r) — reference "
        "unusable" % (PADDLE_ROW, a, b)
    )
    d = cdelta(center(a), center(b))
    assert abs(d) >= 4, (
        "headless hold-7 reference did not move >=4px (f60 %r -> f70 %r) — "
        "reference unusable" % (a, b)
    )
    return (-1 if d < 0 else 1), a, b


def open_tui():
    """Fork a fresh TUI session under a pty; return (pid, fd)."""
    os.environ["TERM"] = "xterm"
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(BIN, [BIN, "--tui", ROM])
        os._exit(127)
    try:
        import fcntl

        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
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

    # (b) headless ground truth, measured in-test.
    hdir, hs60, hs70 = headless_direction()
    hname = "LEFT" if hdir < 0 else "RIGHT"

    pid, fd = open_tui()
    drain = make_drain(fd)

    # (a) stability control: two consecutive no-key captures must be identical.
    t0 = time.time()
    data = drain(t0 + 0.5)
    base_a = decode_last_frame(data)
    data += drain(t0 + 0.75)
    base_b = decode_last_frame(data)
    assert base_a is not None and base_b is not None, (
        "no decodable frame in the first 0.75s of TUI output"
    )
    assert span(base_a) == span(base_b), (
        "stability control failed: no-key spans differ (%r vs %r) — the "
        "screen drifts on its own, this run proves nothing"
        % (span(base_a), span(base_b))
    )
    baseline = span(base_b)
    assert baseline, "row %d is blank in the control frame — not br8kout" % PADDLE_ROW
    print("(a) stability control OK: no-key row-%d span identical (%d px)"
          % (PADDLE_ROW, len(baseline)))
    print("(b) headless hold-7 reference: f60 %r -> f70 %r (direction %s)"
          % (hs60, hs70, hname))

    # (c) ~30Hz 'a' repeats for 2s; sample row 30 every 250ms. The ROM's
    # paddle-movement window opens ~f52 after session start (measured), so a
    # 2s press phase from t=0.75s covers it with margin (a 1s phase measured
    # to sometimes miss the window entirely).
    next_press = time.time()
    next_sample = time.time() + 0.25
    end = time.time() + 2.0
    samples = []
    while time.time() < end:
        now = time.time()
        if now >= next_press:
            os.write(fd, b"a")
            next_press += 1.0 / 30
        if now >= next_sample:
            data += drain(min(now + 0.03, next_sample + 0.01))
            samples.append(span(decode_last_frame(data)))
            next_sample += 0.25
    moved_idx = [i for i, s in enumerate(samples) if s]
    assert moved_idx, "no decodable row-%d frame in the press window" % PADDLE_ROW

    # first window that moved >=4px in the headless direction
    i0 = None
    for i in moved_idx:
        d = cdelta(center(baseline), center(samples[i]))
        if abs(d) >= 4 and (d < 0) == (hdir < 0):
            i0 = i
            break
    assert i0 is not None, (
        "row %d never moved >=4px toward %s (headless direction) during a "
        "2s 30Hz 'a' hold (samples %r) — the held key does not drive the "
        "paddle" % (PADDLE_ROW, hname, samples)
    )

    # run: successive visible windows must ALL move >=4px the same way
    # (no stall, no reversal); blank windows (round transitions erase the
    # paddle row) are skipped, not stalls.
    run = [i0]
    total = 0.0
    for i in moved_idx:
        if i <= i0:
            continue
        d = cdelta(center(samples[run[-1]]), center(samples[i]))
        if abs(d) >= 4 and (d < 0) == (hdir < 0):
            total += abs(d)
            run.append(i)
            if len(run) >= 4:
                break
        else:
            break
    assert len(run) >= 4, (
        "held 'a' movement stalls or reverses: only %d consecutive same-"
        "direction windows (%r), expected >=4 — the key toggles off "
        "mid-hold" % (len(run), [samples[i] for i in run])
    )
    assert total >= 8, (
        "held 'a' moved only %.0fpx total (<8px) in %d windows (%r)"
        % (total, len(run), [samples[i] for i in run])
    )
    print("(c) TUI 30Hz 'a' hold: %d consecutive %s-direction windows, "
          "%.0fpx total: %r" % (len(run), hname, total,
                                [samples[i] for i in run]))

    status, attrs = close_tui(pid, fd, drain)
    assert status == 0, "TUI must exit 0 on Esc, got %s" % status
    assert attrs[3] & termios.ECHO, "terminal ECHO not restored"
    assert attrs[3] & termios.ICANON, "terminal ICANON not restored"
    print("exit 0, terminal restored — tui held key 'a' smooth %s movement: PASS"
          % hname)


if __name__ == "__main__":
    main()
