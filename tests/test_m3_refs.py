"""M3 ground-truth test: 3-corax+ and 4-flags must pixel-match the upstream
reference pictures stored under scripts/checks/refs/ (never a golden recorded
from our own output), and the ratchet must be honest in both directions.
Run: python3 -m unittest tests.test_m3_refs from repo root.

Red on the pre-fix m3.sh: its RGB-exact comparison reports a 2048-px
mismatch against the amber-toned 768x384 references, exit 1, and it never
reaches the keypad/beep legs. Green after: luminance-binarised NEAREST
compare, flags 0 px, corax+ 2 px (measured residual, ceiling 2).
"""
import os
import shutil
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
M3 = ROOT / "scripts" / "checks" / "m3.sh"
FLAGS = ROOT / "scripts" / "checks" / "refs" / "flags.png"


def run_m3(env_extra=None):
    subprocess.run(["cargo", "build", "--workspace"], check=True,
                   cwd=ROOT, capture_output=True)
    env = dict(os.environ)
    env.update(env_extra or {})
    return subprocess.run(["sh", str(M3)], cwd=ROOT, capture_output=True,
                          text=True, env=env)


class M3RefsTest(unittest.TestCase):
    def test_m3_passes_with_references(self):
        r = run_m3()
        self.assertEqual(r.returncode, 0,
                         f"m3.sh failed:\n{r.stdout}\n{r.stderr}")
        self.assertIn("m3: PASS", r.stdout)
        self.assertIn("4-flags pass screen matches", r.stdout)
        self.assertIn("0 px <= 0", r.stdout)
        self.assertIn("6-keypad lights key 4", r.stdout)
        self.assertIn("7-beep exposes the beep flag", r.stdout)

    def test_m3_fails_on_deliberately_wrong_reference(self):
        # Swap in a solid-white reference: the check must go red, not pass.
        backup = FLAGS.with_suffix(".png.bak")
        shutil.copy(FLAGS, backup)
        try:
            from PIL import Image
            Image.new("RGB", (768, 384), (255, 255, 255)).save(FLAGS)
            r = run_m3()
            self.assertNotEqual(r.returncode, 0,
                                "m3.sh passed against a wrong reference")
            self.assertIn("mismatch", r.stderr)
        finally:
            shutil.move(backup, FLAGS)
        r2 = run_m3()
        self.assertEqual(r2.returncode, 0,
                         "reference not restored cleanly")

    def test_m3_ratchet_catches_the_corax_residual(self):
        # With the ceiling forced to 0 the measured 2-px corax+ residual must
        # fail: proof the ratchet is a real ceiling, not an rubber stamp.
        r = run_m3({"M3_MAXDIFF": "0"})
        self.assertNotEqual(r.returncode, 0,
                            "m3.sh passed with M3_MAXDIFF=0")
        self.assertIn("3-corax+ mismatch 2 px", r.stderr)


if __name__ == "__main__":
    unittest.main()