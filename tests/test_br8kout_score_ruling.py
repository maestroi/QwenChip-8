"""Br8kout score ruling (GOAL success item 1 / ACCEPTANCE M6).

roms/br8kout.ch8 is byte-identical to the chip8Archive reference ROM the
project sourced it from (verified with cmp on 2026-12-11), and that ROM's
Octo source draws only paddle/ball/brick sprites — it contains NO score
rendering (no digit sprites, no score counter; reset() just clears and
redraws). Bricks occupy rows 2-14, so rows 0-1 ("score region") can only
ever hold the ball's 1-2 px trail (measured max 4 px over f30..f2400).
A drawn score would need >=8 lit px there (4x5 font glyphs, >=1 digit
spanning rows 0-1) and would persist across frames.

These tests pin the ruling so it cannot silently regress:
1. the ROM still matches the chip8Archive reference (sha256 + size);
2. the score region never shows digit-like lighting over a long run.

BR8KOUT_ROM overrides the ROM path for the negative controls: a doctored
copy fails (1) with the exact wrong hash, and a full-screen ROM (e.g.
1-chip8-logo.ch8) fails (2) with a real wrong count.
"""

import hashlib
import os
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROM = os.environ.get("BR8KOUT_ROM", os.path.join(ROOT, "roms", "br8kout.ch8"))
BIN = os.path.join(ROOT, "target", "debug", "chip8-cli")
# sha256 of chip8Archive master's roms/br8kout.ch8 (downloaded 2026-12-11,
# verified byte-identical to roms/br8kout.ch8 with cmp before recording).
REF_SHA256 = "a1589caa2cd48904a5f77bae12c6887b7ba196d130daecfc2f4d230d20cb1f6b"
REF_SIZE = 199
SCORE_REGION_MAX_LIT = 8  # measured max on br8kout: 4 px (ball trail)


def rows01_lit(px):
    lit = 0
    for y in (0, 1):
        for x in range(64):
            off = (y * 64 + x) * 3
            if px[off] or px[off + 1] or px[off + 2]:
                lit += 1
    return lit


def screenshot_rows01(rom, frames, out):
    r = subprocess.run(
        [BIN, "--frames", str(frames), "--screenshot", out, rom],
        cwd=ROOT, capture_output=True, text=True,
    )
    if r.returncode != 0:
        raise RuntimeError("chip8-cli failed: " + r.stdout + r.stderr)
    with open(out, "rb") as f:
        data = f.read()
    idx, fields = 0, 0
    while fields < 3:  # PPM header is 3 fields (LESSONS gotcha)
        while data[idx] not in b" \n\t" and idx < len(data):
            idx += 1
        while data[idx] in b" \n\t":
            idx += 1
        fields += 1
    return rows01_lit(data[idx:])


class Br8koutScoreRuling(unittest.TestCase):
    def test_rom_matches_chip8archive_reference(self):
        with open(ROM, "rb") as f:
            data = f.read()
        self.assertEqual(len(data), REF_SIZE, "ROM size differs from the reference")
        got = hashlib.sha256(data).hexdigest()
        self.assertEqual(got, REF_SHA256, "ROM bytes differ from the chip8Archive reference")

    def test_score_region_never_draws_digits(self):
        if not os.path.isfile(BIN):
            self.fail("target/debug/chip8-cli missing — run cargo build --workspace")
        worst = 0
        with tempfile.TemporaryDirectory() as td:
            out = os.path.join(td, "frame.ppm")
            for k in range(30, 1230, 30):
                lit = screenshot_rows01(ROM, k, out)
                worst = max(worst, lit)
                self.assertLess(
                    lit, SCORE_REGION_MAX_LIT,
                    "rows 0-1 lit=%d at frame %d — score-region lighting that a "
                    "no-score ROM cannot produce" % (lit, k),
                )
        # the measured br8kout max is 4 (ball trail); report it for the record
        print("max rows0-1 lit over f30..f1200: %d (< %d = no digits)"
              % (worst, SCORE_REGION_MAX_LIT))


if __name__ == "__main__":
    unittest.main()
