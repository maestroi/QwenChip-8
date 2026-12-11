#!/usr/bin/env python3
"""Ground-truth check: the ROM list must be readable at narrow widths.

PLAN.md fix item ("List is unreadable at narrow widths"): at 100 cols the
Br8kout/Danm8ku how-to lines truncate mid-sentence (a stray fragment lands on
the next row) and the footer hint is garbled by that fragment. This check runs
the real binary in tmux at 100x40 — the way the item's check and QA inspect
it — and inspects the RENDERED screen (tmux capture-pane):

1. the footer hint is whole and begins with its first key name ("U" of
   "Up/Down move, Enter plays, Esc or q quits") at column 0;
2. every non-blank rendered row is a ROM row or the footer — no stray
   fragment rows from wrapped lines;
3. every ROM row's description is intact (ends in a full stop) or cleanly
   elided (ends in an ellipsis) — never a mid-sentence cut;
4. the number of ROM rows equals the number of roms/*.ch8 files.

Exit 0 = all of it. Ground: the rendered terminal itself, the footer wording
from the GOAL/skeleton spec, and the roms/ directory contents.
"""
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "debug", "chip8-cli")
SESSION = "chip8-narrow-list"
FOOTER = "Up/Down move, Enter plays, Esc or q quits"


def fail(msg):
    print(f"FAIL: {msg}", file=sys.stderr)
    sys.exit(1)


def capture(cols=100, rows=40):
    if not os.path.exists(BIN):
        fail(f"binary not built: {BIN}")
    subprocess.run(["tmux", "kill-session", "-t", SESSION],
                   capture_output=True)
    subprocess.run(["tmux", "new-session", "-d", "-s", SESSION,
                    "-c", ROOT, "-x", str(cols), "-y", str(rows)], check=True)
    try:
        subprocess.run(["tmux", "send-keys", "-t", SESSION, BIN, "Enter"],
                       check=True)
        time.sleep(1.5)  # let a full redraw land
        out = subprocess.run(["tmux", "capture-pane", "-t", SESSION, "-p"],
                             capture_output=True, text=True, check=True).stdout
    finally:
        subprocess.run(["tmux", "kill-session", "-t", SESSION],
                       capture_output=True)
    return out


def main():
    out = capture()
    rows = [l.rstrip() for l in out.splitlines() if l.strip()]
    for l in rows:
        if "chip8-cli:" in l:  # the binary itself reported an error
            fail(f"chip8-cli reported: [{l.strip()}]")

    # 1. footer whole, at column 0, beginning with its first key name.
    foot = [l for l in rows if "move, Enter plays" in l]
    if len(foot) != 1:
        fail(f"expected exactly one footer-hint row, got {foot!r}")
    if foot[0][:1] != "U" or foot[0] != FOOTER:
        fail(f"footer hint is not whole / does not begin with its first key "
             f"name: [{foot[0]}]")

    # 4. one ROM row per roms/*.ch8 file (ground: the roms/ directory).
    n_roms = len([f for f in os.listdir(os.path.join(ROOT, "roms"))
                  if f.endswith(".ch8")])
    # A ROM row is: two indent columns, a marker ('>' or ' '), a space, then
    # a title starting with a capital letter. Anything else (a wrapped-line
    # fragment such as "." or "past you.") is a stray row.
    stray = []
    rom = []
    for l in rows:
        if l is foot[0]:
            continue
        body = l[2:] if l.startswith("  ") else l.lstrip(" ")
        if len(body) >= 2 and body[0] in "> " and body[1] == " " \
                and body[2:3].isupper():
            rom.append(l)
        else:
            stray.append(l)
    if stray:
        fail(f"stray fragment rows on the rendered list (wrapped lines): "
             f"{stray!r}")
    if len(rom) != n_roms:
        fail(f"list shows {len(rom)} ROM rows, roms/ has {n_roms}")

    # 3. every description intact or cleanly elided. The list prints the
    # line at column 2 as: marker(1) space(1) title-field(14) space(1)
    # how-to — so the how-to starts at rendered column 19.
    for l in rom:
        howto = l[19:] if len(l) > 19 else ""
        if not howto:
            fail(f"ROM row has no how-to text: [{l}]")
        if not (howto.endswith(".") or howto.endswith("\u2026")):
            fail(f"description truncated mid-sentence (not intact, not "
                 f"cleanly elided): [{l}]")

    print("narrow-list ok: 100x40 footer whole at col 0, no stray fragment "
          "rows, every description intact or cleanly elided")


if __name__ == "__main__":
    main()