#!/usr/bin/env python3
"""Pixel-level acceptance checks for check.sh (PLAN.md [checks] m3/m4/m5).

Every assertion is grounded outside this program's own output:
- m3/m4 behaviour facts come from GOAL.md / programs.json (key map, speeds,
  "paddle slides with A/D", "ball bounces", "WASD moves the ship") and the
  danm8ku.8o source semantics;
- m5 screens are compared against the pictures fetched from the URLs in
  REFERENCES.md (not vendored), and the 6-keypad cursor boxes are read from
  the ROM's own keypad-coordinates table.

Usage: pixels.py m3|m4|m4-title|m5|compare SCREEN.ppm REF.png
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
    # Real P6: 13-byte header + one RGB triplet per pixel (6157 bytes total).
    if d[:13] != b"P6\n64 32\n255\n" or len(d) != 13 + 64 * 32 * 3:
        raise SystemExit(f"FAIL: {path} is not a 64x32 P6 PPM (real RGB format)")
    return [[d[13 + (y * 64 + x) * 3] > 127 for x in range(64)] for y in range(32)]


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
    """The reference URLs listed in REFERENCES.md (ground truth, not vendored)."""
    text = open(os.path.join(ROOT, "REFERENCES.md")).read()
    urls = {}
    for name in ("ibm-logo.png", "corax+.png", "flags.png", "danm8ku.8o"):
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


def danm8ku_title_bitmap():
    """The known-good DANM8KU title bitmap from the danm8ku.8o source (the
    URL in REFERENCES.md; never vendored): the 10 rows x 8 bytes of the
    `: title` data block, mapped to the screen the way the ROM's own
    title_screen loop draws them — disassembly-verified 2026-12-11 against
    roms/danm8ku.ch8 0x2CA..0x2E2: CLS / LD VA,56 / LD VB,11 / LD I,title /
    loop: DRW VA,VB,1 / FX65 x=0 (I += 1) / ADD VA,-8 / SE VB,0x15 / JP loop.
    Byte k lands at row 11 + k//8, x = 56 - 8*(k % 8), MSB = leftmost pixel."""
    path = os.path.join(ROOT, ".git", "openloop-ref", "danm8ku.8o")
    if not os.path.exists(path):
        fetch(ref_urls()["danm8ku.8o"], f"{SCRATCH}/danm8ku.8o")
        path = f"{SCRATCH}/danm8ku.8o"
    text = open(path, encoding="utf-8-sig").read()
    m = re.search(r"^: title\n((?:[ \t]+0x[0-9A-Fa-f]{2}[^\n]*\n)+)", text, re.M)
    if not m:
        raise SystemExit("FAIL: danm8ku.8o lists no `: title` data block")
    data = bytes(int(t, 16) for t in re.findall(r"0x([0-9A-Fa-f]{2})", m.group(1)))
    if len(data) != 80:
        raise SystemExit(f"FAIL: title block has {len(data)} bytes, want 80")
    screen = [[False] * 64 for _ in range(32)]
    for k, b in enumerate(data):
        r, c = divmod(k, 8)
        y, x0 = 11 + r, 56 - 8 * c
        for j in range(8):
            screen[y][x0 + j] = bool(b & (0x80 >> j))
    return screen


def m4_title():
    """danm8ku title rows vs the danm8ku.8o bitmap (T1 ratchet, threshold 0):
    the pre-fix core (FX55/FX65 leave I unchanged) redraws title[0] = 0x00
    eighty times, so the title rows come out blank and this fails with 307."""
    ROM = "roms/danm8ku.ch8"
    want = danm8ku_title_bitmap()
    nokey = run_cli(ROM, frames=30, screenshot=f"{SCRATCH}/d-nokey.ppm")
    bad = [(x, y) for y in range(11, 21) for x in range(64)
           if nokey[y][x] != want[y][x]]
    if bad:
        raise SystemExit(
            f"FAIL: m4: title rows 11-20 differ from the danm8ku.8o bitmap: "
            f"{len(bad)} mismatching pixels (e.g. {bad[:4]})")
    print("danm8ku title rows 11-20 vs danm8ku.8o bitmap: mismatches=0")


def m4():
    """danm8ku: title bitmap, a key starts the game, WASD moves the ship,
    bullet pixels appear (GOAL.md: keys hex 5/7/8/9 = W A S D, 1000 inst/frame)."""
    ROM = "roms/danm8ku.ch8"
    m4_title()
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

    # Bullets appear: waves cross the mid field (x 20..55) over time. Ground
    # truth: the .8o bullet sprites light 4-6 px each (bul_r/bul_l/bul/bul_d
    # = 4 px, bul_dr/bul_dl/bul_ur/bul_ul = 6 px), so >= 12 mid-field px is
    # >= 2-3 bullets ("waves") and the count must vary — bullets fly and are
    # destroyed at the walls. (The old growth threshold was calibrated on the
    # pre-fix game, which mis-cleared its bullet table: the .8o clear loop
    # relies on FX65/FX55 advancing I to write 32x8 bytes; with I frozen all
    # saves hit one slot and 31 phantom bullets stayed "active".)
    samples = {}
    for n in range(30, 601, 30):
        g = run_cli(ROM, frames=n, screenshot=f"{SCRATCH}/d-bul{n}.ppm",
                    keys="d-w.txt")
        samples[n] = sum(g[y][x] for y in range(32) for x in range(20, 56))
    lo, hi = min(samples.values()), max(samples.values())
    if hi < 12 or hi - lo < 16:
        raise SystemExit(f"FAIL: m4: no bullet waves in the mid field over "
                         f"f30..f600 (min {lo}, max {hi})")
    print(f"m4 ok: title vs danm8ku.8o bitmap mismatches=0, key starts game "
          f"({n_started}px), WASD moves ship, bullets {lo}->{hi} mid-field px "
          f"over f30..f600")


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
    if len(sys.argv) == 2 and sys.argv[1] in ("m3", "m4", "m4-title", "m5"):
        {"m3": m3, "m4": m4, "m4-title": m4_title, "m5": m5}[sys.argv[1]]()
        return
    raise SystemExit("usage: pixels.py m3|m4|m4-title|m5|keypad-grid|"
                     "compare SCREEN.ppm REF.png|check-screen ROM FRAMES ref.png")


if __name__ == "__main__":
    main()