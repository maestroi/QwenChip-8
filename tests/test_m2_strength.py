"""M2 ratchet-honesty test: the mismatch ratchet must catch a defect at
single-pixel scale, not only gross ones (test_m2_refs.py covers a solid-white
reference; this covers a one-block perturbation of the real reference).

Flip the top-left 12x12 block of scripts/checks/refs/chip-8-logo.png
(off (153,102,0) -> on (255,204,0)): after the NEAREST 12x downscale exactly
one 64x32 grid pixel differs, so m2.sh must fail with "mismatch 1 px"
(M2_MAXDIFF default 0). Measured 2026-12-11; the reference is restored in
finally and m2 must pass again afterwards.
"""
import shutil
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
M2 = ROOT / "scripts" / "checks" / "m2.sh"
REF = ROOT / "scripts" / "checks" / "refs" / "chip-8-logo.png"
OFF = (153, 102, 0)
ON = (255, 204, 0)


def run_m2():
    subprocess.run(["cargo", "build", "--workspace"], check=True,
                   cwd=ROOT, capture_output=True)
    return subprocess.run(["sh", str(M2)], cwd=ROOT, capture_output=True,
                          text=True)


class M2StrengthTest(unittest.TestCase):
    def test_m2_fails_on_single_block_perturbation(self):
        backup = REF.with_suffix(".png.bak")
        shutil.copy(REF, backup)
        try:
            from PIL import Image
            im = Image.open(REF).convert("RGB")
            px = im.load()
            self.assertEqual(px[0, 0], OFF,
                             "ref top-left block is not the measured off colour")
            for x in range(12):
                for y in range(12):
                    px[x, y] = ON
            im.save(REF)
            r = run_m2()
            self.assertNotEqual(r.returncode, 0,
                                "m2.sh passed against a one-block-perturbed ref")
            self.assertIn("mismatch 1 px", r.stderr,
                          "ratchet must count the perturbation proportionally")
        finally:
            shutil.move(backup, REF)
        r2 = run_m2()
        self.assertEqual(r2.returncode, 0,
                         f"reference not restored cleanly:\n{r2.stdout}\n{r2.stderr}")


if __name__ == "__main__":
    unittest.main()
