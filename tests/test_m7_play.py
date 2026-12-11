"""M7 sharpened headless proof must show play ACTUALLY STARTS: the craft moves
under a scripted held key — not merely that input changes the frame.

The pre-sharpening m7.sh only compared 600-frame runs with/without --input and
graded PASS on ANY frame difference, so it never showed the craft moving (the
post-start screen is a sparse bullet pattern). The sharpened m7.sh renders the
title (reference band), starts the game with a scripted key, holds a movement
key, and proves the craft sprite changes position plus bullets fire.

Red on the pre-sharpening tree: the old m7.sh prints no craft-movement proof
and exits 0 even for a start-only script (the craft never moves), so BOTH
tests below fail there — the movement regex is absent and the start-only run
still grades PASS.
"""
import os
import re
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def _build():
    r = subprocess.run(["cargo", "build", "-p", "chip8-cli"], cwd=ROOT,
                       capture_output=True, text=True)
    assert r.returncode == 0, "cargo build -p chip8-cli failed: " + r.stderr


def run_m7(keys_file=None):
    env = dict(os.environ)
    env.pop("M7_KEYS_FILE", None)
    if keys_file is not None:
        env["M7_KEYS_FILE"] = keys_file
    return subprocess.run(["sh", "scripts/checks/m7.sh"], cwd=ROOT,
                          capture_output=True, text=True, env=env)


def setUpModule():
    _build()


class M7Play(unittest.TestCase):
    def test_m7_proves_craft_movement(self):
        # Default script: start (key 5) then HOLD movement key 9. The check must
        # exit 0 AND report the craft sprite's x changing between two sampled
        # frames — that is the "play actually starts / craft moves" proof.
        r = run_m7()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        m = re.search(r"craft moved under held key \(x (\d+) -> (\d+)\)", r.stdout)
        self.assertIsNotNone(
            m, "m7.sh did not prove craft movement; stdout was:\n" + r.stdout)
        self.assertNotEqual(
            m.group(1), m.group(2),
            "craft x did not change under the held key: " + m.group(0))

    def test_m7_fails_when_craft_cannot_move(self):
        # Start-only script: the game starts but NO movement key is held, so the
        # craft stays put at its start position. The sharpened check must NOT
        # grade this PASS (the old m7.sh did — it only saw a frame difference).
        with tempfile.TemporaryDirectory() as td:
            start_only = os.path.join(td, "start_only.txt")
            with open(start_only, "w") as f:
                f.write("100 5 press\n110 5 release\n")
            r = run_m7(start_only)
            self.assertNotEqual(
                r.returncode, 0,
                "m7 graded a craft-that-cannot-move (start-only) script as PASS")


if __name__ == "__main__":
    unittest.main()