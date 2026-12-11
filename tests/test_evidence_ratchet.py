"""M4 contract test: the evidence ratchet must have a meaningful floor.

Contract under test (PLAN.md M4, DIRECTION.md focus):
  - `evidence.min` is a meaningful raise-only floor (>= 1000; the logo frame
    measures 1573 non-zero bytes), and `sh scripts/evidence.sh` passes today
  - the gate can fail: with evidence.min raised above the measured non-zero
    count, evidence.sh exits non-zero (restored afterwards, raise-only file)

Red on the pre-M4 tree where evidence.min is still 1 (the "ok" floor proves
almost nothing); the loop re-runs it against old code.
"""
import os
import re
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MIN_FILE = os.path.join(ROOT, "evidence.min")


def run_evidence():
    return subprocess.run(["sh", "scripts/evidence.sh"], cwd=ROOT,
                          capture_output=True, text=True)


def read_floor():
    with open(MIN_FILE) as f:
        return int(f.read().strip())


def measured_nonzero():
    """Run the gate and read the measured non-zero byte count."""
    r = run_evidence()
    if r.returncode != 0:
        raise AssertionError(f"evidence.sh failed: {r.stderr}")
    m = re.search(r"(\d+) non-zero", r.stdout)
    assert m, f"no non-zero count in evidence.sh output: {r.stdout!r}"
    return int(m.group(1))


class EvidenceRatchet(unittest.TestCase):
    def test_floor_is_meaningful_and_gate_passes_today(self):
        floor = read_floor()
        nonzero = measured_nonzero()
        self.assertGreaterEqual(
            floor, 1000,
            f"evidence.min is {floor}: not a meaningful raise-only floor "
            "(M4 must raise it; logo frame measures 1573 non-zero bytes)")
        self.assertLessEqual(
            floor, nonzero,
            f"evidence.min {floor} exceeds the measured {nonzero} non-zero "
            "bytes — the gate would fail today")

    def test_gate_fails_when_floor_exceeds_measured(self):
        orig = read_floor()
        try:
            with open(MIN_FILE, "w") as f:
                f.write(str(measured_nonzero() + 1))
            r = run_evidence()
            self.assertNotEqual(r.returncode, 0,
                                "evidence.sh passed with the floor raised "
                                "above the measured non-zero count")
        finally:
            with open(MIN_FILE, "w") as f:
                f.write(str(orig))


if __name__ == "__main__":
    unittest.main()