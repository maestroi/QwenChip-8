#!/usr/bin/env python3
"""Pixel-level acceptance checks for check.sh (PLAN.md [checks] m3/m4/m5).

Every assertion is grounded outside this program's own output:
- m3/m4 behaviour facts come from GOAL.md / programs.json (key map, speeds,
  "paddle slides with A/D", "ball bounces", "WASD moves the ship") and the
  danm8ku.8o source semantics;
- m5 screens are compared against the pictures fetched from the URLs in
  REFERENCES.md (not vendored), and the 6-keypad cursor boxes are read from
  the ROM's own keypad-coordinates table.

Usage: pixels.py m3|m4|m5|compare SCREEN.ppm REF.png
"""
import os
import re
import subprocess
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "debug", "chip8-cli")
SCRATCH = "/tmp/opencode/check"
ROMS = os.path.join(ROOT, "roms")
os.makedirs(SCRATCH, exist_ok=True)

# The one COSMAC VIP keypad map (GOAL.md, everywhere; also chip8-cli --help).
KEYMAP = {"1": 1, "2": 2, "3": 3, "4": 12, "q": 4, "w": 5, "e": 6, "r": 13,
          "a": 7, "s": 8, "d": 9, "f": 14, "z": 10, "x": 0, "c": 11, "v": 15}


def run_cli(rom, frames, screenshot, keys=None):
    """Run the real binary headless; return the parsed 64x32 pixel grid.
    `keys` names a keys.txt file already written under SCRATCH."""
    cmd = [BIN, "--headless", "--frames", str(frames), "--screenshot", screenshot]
    if keys:
        cmd += ["--keys", os.path.join(SCRATCH, keys)]
    cmd.append(rom)
    r = subprocess.run(cmd, capture_output=True, cwd=ROOT)
    if r.returncode != 0:
        raise SystemExit(f"FAIL: chip8-cli failed: {r.stderr.decode(errors='replace').strip()}")
    return load_ppm(screenshot)


def load_ppm(path):
    d = open(path, "rb").read()
    if d[:13] != b"P6\n64 32\n255\n" or len(d) != 2061:
        raise SystemExit(f"FAIL: {path} is not a 64x32 P6 PPM")
    return [[d[13 + y * 64 + x] > 127 for x in range(64)] for y in range(32)]


def mismatches(grid, ref_png):
    """Count pixels where grid disagrees with the reference picture
    (box-downscale the 12x reference to 64x32 — exact for these images)."""
    from PIL import Image
    ref = Image.open(ref_png).convert("L").resize((64, 32), Image.BOX)
    return sum(1 for y in range(32) for x in range(64)
               if grid[y][x] != (ref.getpixel((x, y)) > 127))


def fetch(url, dest):
    try:
        data = urllib.request.urlopen(url, timeout=30).read()
    except Exception as e:
        raise SystemExit(f"FAIL: cannot fetch reference {url}: {e}")
    with open(dest, "wb") as f:
        f.write(data)


def ref_urls():
    """The picture URLs listed in REFERENCES.md (ground truth, not vendored)."""
    text = open(os.path.join(ROOT, "REFERENCES.md")).read()
    urls = {}
    for name in ("ibm-logo.png", "corax+.png", "flags.png"):
        m = re.search(r"(https://\S*" + re.escape(name) + r")", text)
        if not m:
            raise SystemExit(f"FAIL: REFERENCES.md lists no URL for {name}")
        urls[name] = m.group(1)
    return urls


def m3():
    """br8kout: paddle slides with A/D, ball bounces, bricks clear."""
    base = run_cli("roms/br8kout.ch8", frames=120, screenshot=f"{SCRATCH}/b-base.ppm")
    # paddle: baseline vs A held vs D held (keys pressed at frame 100)
    def paddle(g):
        return sorted((x, y) for y in range(29, 32) for x in range(64) if g[y][x])
    with open(f"{SCRATCH}/b-a.txt", "w") as f:
        f.write("100 a press\n")
    with open(f"{SCRATCH}/b-d.txt", "w") as f:
        f.write("100 d press\n")
    a = run_cli("roms/br8kout.ch8", frames=120, screenshot=f"{SCRATCH}/b-a.ppm",
                keys="b-a.txt")
    d = run_cli("roms/br8kout.ch8", frames=120, screenshot=f"{SCRATCH}/b-d.ppm",
                keys="b-d.txt")
    pb, paa, pd = paddle(base), paddle(a), paddle(d)
    if not pb or not paa or not pd:
        raise SystemExit("FAIL: m3: no paddle pixels found")
    if min(x for x, _ in paa) > min(x for x, _ in pb) - 6:
        raise SystemExit(f"FAIL: m3: paddle did not move left with A: {paa}")
    if min(x for x, _ in pd) < min(x for x, _ in pb) + 6:
        raise SystemExit(f"FAIL: m3: paddle did not move right with D: {pd}")

    # ball bounce: sample the open field (rows 15-28) every 5 frames; the ball
    # must move, span both axes and reverse direction at least twice.
    ys = []
    found = 0
    xs = set()
    for n in range(80, 341, 5):
        g = run_cli("roms/br8kout.ch8", frames=n, screenshot=f"{SCRATCH}/b-ball.ppm")
        ball = [(x, y) for y in range(15, 29) for x in range(64) if g[y][x]]
        if ball:
            found += 1
            xs.add(ball[0][0])
            ys.append(ball[0][1])
    if found < 25 or len(xs) < 8 or len(set(ys)) < 6:
        raise SystemExit(f"FAIL: m3: ball did not move enough: found={found} "
                         f"distinct_x={len(xs)} distinct_y={len(set(ys))}")
    signs = [1 if ys[i] - ys[i - 1] >= 2 else (-1 if ys[i] - ys[i - 1] <= -2 else 0)
             for i in range(1, len(ys))]
    signs = [s for s in signs if s]
    revs = sum(1 for i in range(1, len(signs)) if signs[i] != signs[i - 1])
    if revs < 2:
        raise SystemExit(f"FAIL: m3: ball never bounced (y reversals={revs})")

    # bricks: the field (rows 0-15) must lose pixels between f200 and f900.
    g200 = run_cli("roms/br8kout.ch8", frames=200, screenshot=f"{SCRATCH}/b-200.ppm")
    g900 = run_cli("roms/br8kout.ch8", frames=900, screenshot=f"{SCRATCH}/b-900.ppm")
    c200 = sum(g200[y][x] for y in range(16) for x in range(64))
    c900 = sum(g900[y][x] for y in range(16) for x in range(64))
    if not (0 < c900 < c200 - 20):
        raise SystemExit(f"FAIL: m3: bricks did not clear: {c200} -> {c900}")
    print(f"m3 ok: paddle A/D slide ({min(x for x,_ in pb)}->{min(x for x,_ in paa)}/"
          f"{min(x for x,_ in pd)}), ball bounced ({revs} reversals), "
          f"bricks {c200}->{c900}")


def m4():
    """danm8ku: title pixels, a key starts the game, WASD moves the ship,
    bullet pixels appear (GOAL.md: keys hex 5/7/8/9 = W A S D, 1000 inst/frame)."""
    ROM = "roms/danm8ku.ch8"
    nokey = run_cli(ROM, frames=30, screenshot=f"{SCRATCH}/d-nokey.ppm")
    n_nokey = sum(map(sum, nokey))
    if n_nokey < 200:
        raise SystemExit(f"FAIL: m4: title screen has too few pixels at f30: {n_nokey}")
    with open(f"{SCRATCH}/d-w.txt", "w") as f:
        f.write("2 w press\n")
    started = run_cli(ROM, frames=30, screenshot=f"{SCRATCH}/d-w30.ppm", keys="d-w.txt")
    n_started = sum(map(sum, started))
    if n_started > 120:
        raise SystemExit(f"FAIL: m4: a key press did not start the game "
                         f"(screen still title-like: {n_started} px)")

    # WASD moves the ship: the ship is the sprite in the left field (x<20);
    # each key must give a different position (danm8ku.8o update_player).
    ships = {}
    for k in "wasd":
        with open(f"{SCRATCH}/d-{k}.txt", "w") as f:
            f.write(f"2 {k} press\n")
        g = run_cli(ROM, frames=12, screenshot=f"{SCRATCH}/d-{k}12.ppm", keys=f"d-{k}.txt")
        ship = sorted((x, y) for y in range(32) for x in range(20) if g[y][x])
        if len(ship) < 4:
            raise SystemExit(f"FAIL: m4: no ship found for key {k}")
        ships[k] = ship
    for k in "asd":
        if ships[k] == ships["w"]:
            raise SystemExit(f"FAIL: m4: ship did not move with {k}")

    # bullets appear: enemy bullet pixels fill the mid field over time.
    mid30 = sum(started[y][x] for y in range(32) for x in range(20, 56))
    late = run_cli(ROM, frames=300, screenshot=f"{SCRATCH}/d-w300.ppm", keys="d-w.txt")
    mid300 = sum(late[y][x] for y in range(32) for x in range(20, 56))
    if mid300 < 20 or mid300 <= mid30 + 15:
        raise SystemExit(f"FAIL: m4: no bullets appeared (mid field {mid30} -> {mid300})")
    print(f"m4 ok: title {n_nokey}px, key starts game ({n_started}px), "
          f"WASD moves ship, bullets {mid30}->{mid300} mid-field px")


def keypad_table():
    """Read the 6-keypad ROM's own keypad-coordinates table: 16 (x,y) pairs,
    x in {16,24,32,40}, y in {2,9,16,23}, all distinct (the .8o source's
    cursor positions per key code)."""
    rom = open(os.path.join(ROMS, "6-keypad.ch8"), "rb").read()
    for off in range(len(rom) - 32):
        pairs = [(rom[off + 2 * i], rom[off + 2 * i + 1]) for i in range(16)]
        if all(x in (16, 24, 32, 40) and y in (2, 9, 16, 23) for x, y in pairs) \
                and len(set(pairs)) == 16:
            return pairs
    raise SystemExit("FAIL: m5: no keypad-coordinates table found in roms/6-keypad.ch8")


def keypad_grid():
    """6-keypad: select the Ex9E test via the menu (press 1, then release —
    the menu's waitKeyRelease blocks while a key is held), press all 16
    keyboard keys; each must toggle its 7x6 cursor box and nothing else.
    Returns the number of changed pixels."""
    sel = "40 1 press\n46 1 release\n"
    with open(f"{SCRATCH}/k-sel.txt", "w") as f:
        f.write(sel)
    grid = run_cli("roms/6-keypad.ch8", frames=140, screenshot=f"{SCRATCH}/k-grid.ppm",
                   keys="k-sel.txt")
    for band in (range(3, 8), range(10, 15), range(17, 22), range(24, 29)):
        n = sum(grid[y][x] for y in band for x in range(14, 64))
        if n < 25:
            raise SystemExit(f"FAIL: m5: 6-keypad grid row band {band.start}-{band.stop - 1} "
                             f"not drawn ({n} px)")
    table = keypad_table()
    with open(f"{SCRATCH}/k-16.txt", "w") as f:
        f.write(sel + "".join(f"70 {k} press\n" for k in KEYMAP))
    all16 = run_cli("roms/6-keypad.ch8", frames=140, screenshot=f"{SCRATCH}/k-16.ppm",
                    keys="k-16.txt")
    diff = [(x, y) for y in range(32) for x in range(64) if all16[y][x] != grid[y][x]]
    for k, code in KEYMAP.items():
        bx, by = table[code]
        n = sum(1 for x, y in diff if bx <= x <= bx + 6 and by <= y <= by + 5)
        if n < 40:
            raise SystemExit(f"FAIL: m5: key {k} (hex {code}) did not light its box "
                             f"at ({bx},{by}): {n} px changed")
    boxes = [(x, y) for x, y in table]
    outside = [p for p in diff
               if not any(bx <= p[0] <= bx + 6 and by <= p[1] <= by + 5 for bx, by in boxes)]
    if outside:
        raise SystemExit(f"FAIL: m5: pixels changed outside the cursor boxes: {outside[:8]}")
    return len(diff)


def m5():
    """Test ROMs vs the pictures fetched from REFERENCES.md, plus the
    6-keypad grid: each of the 16 keys lights its own cursor box."""
    urls = ref_urls()
    screens = [("roms/2-ibm-logo.ch8", 10, "ibm-logo.png"),
               ("roms/3-corax+.ch8", 2000, "corax+.png"),
               ("roms/4-flags.ch8", 2000, "flags.png")]
    for rom, frames, name in screens:
        fetch(urls[name], f"{SCRATCH}/{name}")
        g = run_cli(rom, frames=frames, screenshot=f"{SCRATCH}/m5-{name}.ppm")
        n = mismatches(g, f"{SCRATCH}/{name}")
        if n:
            raise SystemExit(f"FAIL: m5: {rom} vs {name}: {n} mismatching pixels")
        print(f"  {rom} vs fetched {name}: mismatches=0")
    changed = keypad_grid()
    print(f"m5 ok: ibm/corax+/flags match fetched references; 6-keypad grid "
          f"lights all 16 boxes ({changed} px, none outside)")


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "compare":
        n = mismatches(load_ppm(sys.argv[2]), sys.argv[3])
        print(f"mismatches={n}")
        sys.exit(1 if n else 0)
    if len(sys.argv) == 5 and sys.argv[1] == "check-screen":
        # check-screen ROM FRAMES ref.png: fetch the reference named in
        # REFERENCES.md, render the ROM headless, compare. Exit 0 = 0 mismatches.
        rom, frames, name = sys.argv[2], int(sys.argv[3]), sys.argv[4]
        urls = ref_urls()
        if name not in urls:
            raise SystemExit(f"FAIL: REFERENCES.md lists no URL for {name}")
        fetch(urls[name], f"{SCRATCH}/{name}")
        g = run_cli(rom, frames=frames, screenshot=f"{SCRATCH}/cs.ppm")
        n = mismatches(g, f"{SCRATCH}/{name}")
        print(f"{rom} vs fetched {name}: mismatches={n}")
        sys.exit(1 if n else 0)
    if len(sys.argv) == 2 and sys.argv[1] == "keypad-grid":
        changed = keypad_grid()
        print(f"keypad-grid ok: all 16 boxes light ({changed} px, none outside)")
        return
    if len(sys.argv) == 2 and sys.argv[1] in ("m3", "m4", "m5"):
        {"m3": m3, "m4": m4, "m5": m5}[sys.argv[1]]()
        return
    raise SystemExit("usage: pixels.py m3|m4|m5|keypad-grid|"
                     "compare SCREEN.ppm REF.png|check-screen ROM FRAMES ref.png")


if __name__ == "__main__":
    main()