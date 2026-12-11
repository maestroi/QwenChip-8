"""M5 fixture tests: keys.txt paddle script and the m5.sh check itself.

The check must pass on the real fixture and must FAIL on an inert script
(key 'a' is byte-identical to no input in br8kout, measured 2026-12-11),
proving the bottom-rows comparison is discriminative.
"""

import os
import shutil
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KEYS = os.path.join(ROOT, "keys.txt")
INERT = "10 a press\n20 a release\n"


def parse_script(path):
    events = []
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            frame, key, action = line.split()
            events.append((int(frame), int(key, 16), action))
    return events


class M5Keys(unittest.TestCase):
    def test_keys_file_scripts_paddle_press_and_release(self):
        self.assertTrue(os.path.isfile(KEYS), "keys.txt missing (M5 fixture)")
        events = parse_script(KEYS)
        self.assertTrue(events, "keys.txt has no events")
        keys = {k for _, k, _ in events}
        self.assertEqual(
            keys, {7, 9}, "keys.txt must script only hex paddle keys 7 and 9"
        )
        for k in (7, 9):
            acts = [a for _, kk, a in events if kk == k]
            self.assertIn("press", acts, "key %d never pressed" % k)
            self.assertIn("release", acts, "key %d never released" % k)
        for frame, _, _ in events:
            self.assertLess(frame, 60, "event beyond the 60-frame m5.sh run")

    def test_m5_check_passes_on_fixture(self):
        if not os.path.isfile(KEYS):
            self.fail("keys.txt missing — m5.sh cannot run")
        r = subprocess.run(
            ["sh", "scripts/checks/m5.sh"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("m5: PASS", r.stdout)

    def test_m5_check_fails_on_inert_input(self):
        if not os.path.isfile(KEYS):
            self.fail("keys.txt missing — cannot test the inert fail mode")
        backup = KEYS + ".bak"
        shutil.copyfile(KEYS, backup)
        try:
            with open(KEYS, "w") as f:
                f.write(INERT)
            r = subprocess.run(
                ["sh", "scripts/checks/m5.sh"],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0, "m5.sh passed on inert key 'a' input")
        finally:
            shutil.move(backup, KEYS)


if __name__ == "__main__":
    unittest.main()