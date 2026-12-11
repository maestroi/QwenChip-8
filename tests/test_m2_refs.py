"""M2 ground-truth test: logo frames must pixel-match the upstream
reference pictures stored under scripts/checks/refs/ (never a golden from
our own output). Run: python3 -m unittest tests.test_m2_refs from repo root.

Red on the pre-fix m2.sh: its RGB-exact + bicubic comparison reports
"mismatch 2048 px" against the amber-toned 768x384 reference, exit 1.
Green after the fix: luminance-binarised NEAREST compare, mismatch 0.
"""
import shutil
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
M2 = ROOT / "scripts" / "checks" / "m2.sh"
REF = ROOT / "scripts" / "checks" / "refs" / "chip-8-logo.png"


def run_m2():
    subprocess.run(["cargo", "build", "--workspace"], check=True,
                   cwd=ROOT, capture_output=True)
    return subprocess.run(["sh", str(M2)], cwd=ROOT, capture_output=True,
                          text=True)


class M2RefsTest(unittest.TestCase):
    def test_m2_passes_with_references(self):
        r = run_m2()
        self.assertEqual(r.returncode, 0,
                         f"m2.sh failed:\n{r.stdout}\n{r.stderr}")
        self.assertIn("m2: PASS", r.stdout)
        self.assertIn("0 mismatch px", r.stdout)

    def test_m2_fails_on_deliberately_wrong_reference(self):
        # Swap in a solid-white reference: the check must go red, not pass.
        backup = REF.with_suffix(".png.bak")
        shutil.copy(REF, backup)
        try:
            from PIL import Image
            Image.new("RGB", (768, 384), (255, 255, 255)).save(REF)
            r = run_m2()
            self.assertNotEqual(r.returncode, 0,
                                "m2.sh passed against a wrong reference")
            self.assertIn("mismatch", r.stderr)
        finally:
            shutil.move(backup, REF)
        r2 = run_m2()
        self.assertEqual(r2.returncode, 0,
                         "reference not restored cleanly")


if __name__ == "__main__":
    unittest.main()