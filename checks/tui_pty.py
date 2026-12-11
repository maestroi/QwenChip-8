#!/usr/bin/env python3
"""Pty-driven TUI acceptance checks for check.sh (PLAN.md [checks] m2/m7).

Spawns `bash --norc -i` (PS1='PROMPT> ') on a pty, runs the real chip8-cli
inside it and drives it with real key bytes, then inspects the real terminal
output: the ROM list (every roms/*.ch8 with a title + how-to line), arrow-key
selection, Enter into the game view, Esc/q back out, and the terminal state
afterwards (cursor shown, echo on, prompt back). Ground: ACCEPTANCE.md M2/M7
and the roms/ directory contents — no titles are hardcoded from our output.

Usage: tui_pty.py m2|m7
"""
import fcntl
import os
import pty
import re
import signal
import struct
import subprocess
import sys
import termios
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# CHIP8_TUI_BIN lets a check run against a different build (e.g. a pre-fix
# binary from a git worktree, to prove the check can still fail); the default
# is the repo's current debug build.
BIN = os.environ.get("CHIP8_TUI_BIN") or os.path.join(ROOT, "target", "debug", "chip8-cli")
ANSI_RE = re.compile(rb"\x1b\[[0-9;]*[A-Za-z]")
LIST_HINT = b"Up/Down move, Enter plays, Esc or q quits"
GAME_STATUS = b"P pause  Esc back/quit"


class Pty:
    def __init__(self):
        self.master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
        env = dict(os.environ, PS1="PROMPT> ", PS2="", TERM="xterm-256color")
        self.proc = subprocess.Popen(
            ["bash", "--norc", "-i"], stdin=slave, stdout=slave, stderr=slave,
            env=env, cwd=ROOT, close_fds=True, start_new_session=True)
        os.close(slave)
        self.buf = bytearray()
        self.lock = threading.Lock()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        while True:
            try:
                data = os.read(self.master, 65536)
            except OSError:
                return
            if not data:
                return
            with self.lock:
                if len(self.buf) < 64 * 1024 * 1024:
                    self.buf.extend(data)

    def send(self, data):
        os.write(self.master, data if isinstance(data, bytes) else data.encode())

    def wait(self, pat, timeout=15.0, start=0):
        pat = pat if isinstance(pat, bytes) else pat.encode()
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            with self.lock:
                i = bytes(self.buf).find(pat, start)
            if i >= 0:
                return i
            time.sleep(0.02)
        raise AssertionError(f"timeout waiting for {pat!r}")

    def close(self):
        # Kill the whole process group (start_new_session=True): terminating
        # only bash leaves the chip8-cli child orphaned, still drawing at
        # full speed — 31 such orphans piled up and drove the box to load
        # 31, making every timing-based check flaky.
        def kill_group(sig):
            try:
                os.killpg(os.getpgid(self.proc.pid), sig)
            except OSError:
                pass

        kill_group(signal.SIGTERM)
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            kill_group(signal.SIGKILL)
            try:
                self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        try:
            os.close(self.master)
        except OSError:
            pass


def norm(name):
    """Filename -> comparable token: strip the '1-'-style prefix and the
    extension, keep alphanumerics only, lowercase ('1-chip8-logo.ch8' ->
    'chip8logo')."""
    stem = name.rsplit("/", 1)[-1]
    stem = re.sub(r"\.ch8$", "", stem)
    stem = re.sub(r"^\d+-", "", stem)
    return re.sub(r"[^a-z0-9]", "", stem.lower())


def list_screen(buf):
    """Parse the newest complete ROM-list redraw out of the pty output.
    Returns the list of (selected, title, howto) lines, or None."""
    blocks = bytes(buf).split(b"\x1b[2J")  # Clear(All) starts each redraw
    for block in reversed(blocks):
        lines = []
        for seg in block.split(b"\x1b[0m"):  # ResetColor ends each printed line
            text = ANSI_RE.sub(b"", seg).decode("utf-8", "replace").rstrip()
            if text:
                lines.append(text)
        roms = []
        for line in lines:
            if not line[:1] in (">", " "):
                continue  # hint line and anything else
            body = line[2:]
            if not body.strip():
                continue
            title, _, howto = body[:14].strip(), None, body[14:].strip()
            roms.append((line.startswith(">"), title, howto))
        if len(roms) >= 9:
            return roms
    return None


def wait_list(p, expected_selected, timeout=10.0):
    """Poll until the list shows `expected_selected` (a norm token) marked."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        screen = list_screen(p.buf)
        if screen:
            for sel, title, _ in screen:
                if sel and norm_title(title) == expected_selected:
                    return
        time.sleep(0.05)
    raise AssertionError(f"list never showed {expected_selected!r} selected")


def norm_title(title):
    return re.sub(r"[^a-z0-9]", "", title.lower())


def rom_files():
    return sorted(f for f in os.listdir(os.path.join(ROOT, "roms"))
                  if f.endswith(".ch8"))


def check_terminal_clean(p, mark, echo_tag):
    """After quitting: cursor shown again, echo on, prompt back on a clean
    line, and the shell still works."""
    p.wait(b"PROMPT> ", start=mark)
    tail = bytes(p.buf)[mark:]
    if b"?25h" not in tail:
        raise AssertionError("terminal cursor was not shown again on exit")
    p.send(f"echo {echo_tag}\r")
    p.wait(echo_tag)
    with p.lock:
        echoed = bytes(p.buf).count(echo_tag.encode())
    if echoed < 2:
        raise AssertionError(f"echo is not on (typed {echo_tag} seen {echoed}x, "
                             "expected the tty echo plus the command output)")


def m2():
    p = Pty()
    try:
        p.wait("PROMPT> ")  # shell ready
        p.send(f"{BIN}\r")  # open the ROM list
        p.wait(LIST_HINT)
        time.sleep(0.4)  # let a few full redraws land
        screen = list_screen(p.buf)
        if not screen:
            raise AssertionError("the ROM list never rendered")
        roms = rom_files()
        if len(screen) != len(roms):
            raise AssertionError(f"list shows {len(screen)} ROMs, roms/ has {len(roms)}")
        shown = {norm_title(t): (sel, howto) for sel, t, howto in screen}
        for f in roms:
            token = norm(f)
            if token not in shown:
                raise AssertionError(f"list is missing {f} (title {token!r})")
            sel, howto = shown[token]
            if not howto:
                raise AssertionError(f"list entry for {f} has no how-to line")
        if not any(sel for sel, _, _ in screen):
            raise AssertionError("no ROM is marked as selected")
        first = norm(roms[0])
        wait_list(p, first)  # selection starts on the first ROM
        # arrows move the selection
        p.send(b"\x1b[B")  # Down
        wait_list(p, norm(roms[1]))
        p.send(b"\x1b[A")  # Up
        wait_list(p, first)
        # Enter starts the game view
        p.send(b"\r")
        p.wait(GAME_STATUS)
        with p.lock:
            game = bytes(p.buf)[-20000:]
        if not any(c.encode() in game for c in "\u2580\u2584\u2588"):
            raise AssertionError("game view shows no half-block pixels")
        # Esc back to the list, then q quits
        mark = len(p.buf)
        p.send(b"\x1b")
        p.wait(LIST_HINT, start=mark)
        mark = len(p.buf)
        p.send(b"q")
        check_terminal_clean(p, mark, "PTYECHO2")
        print("m2 ok: list (all ROMs, title+how-to), arrows, Enter, Esc/q, "
              "cursor shown, echo on, prompt back")
    finally:
        p.close()


def m7():
    p = Pty()
    try:
        p.wait("PROMPT> ")
        p.send(f"{BIN}\r")
        p.wait(LIST_HINT)
        p.send(b"\r")  # Enter -> game view
        p.wait(GAME_STATUS)
        # Esc in the game returns to the list
        mark = len(p.buf)
        p.send(b"\x1b")
        p.wait(LIST_HINT, start=mark)
        screen = list_screen(p.buf)
        if not screen or len(screen) != len(rom_files()):
            raise AssertionError("Esc in the game did not return to the ROM list")
        # Esc in the list quits; terminal clean after both
        mark = len(p.buf)
        p.send(b"\x1b")
        check_terminal_clean(p, mark, "PTYECHO7")
        print("m7 ok: Esc game->list, Esc list->quit, terminal clean "
              "(cursor shown, echo on, prompt back)")
    finally:
        p.close()


def main():
    if len(sys.argv) == 2 and sys.argv[1] in ("m2", "m7"):
        try:
            {"m2": m2, "m7": m7}[sys.argv[1]]()
        except AssertionError as e:
            print(f"FAIL: {e}", file=sys.stderr)
            sys.exit(1)
        return
    raise SystemExit("usage: tui_pty.py m2|m7")


if __name__ == "__main__":
    main()