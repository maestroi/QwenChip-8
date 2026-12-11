"""Harness contract test for the Phase 0.5 checks harness (PLAN.md).

Contract under test:
  - `sh scripts/checks.sh --list` exits 0 and lists M1-M8
  - every `scripts/checks/m<N>.sh` exists, is executable, and parses under
    POSIX sh (the harness runs them with `sh`, not bash)
  - an unknown milestone exits non-zero (the harness must be able to fail)

Red until the harness lands; the loop re-runs it against old code, where
scripts/checks.sh does not exist.
"""
import os
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def run_sh(*args):
    return subprocess.run(["sh", *args], cwd=ROOT, capture_output=True, text=True)


class ChecksHarness(unittest.TestCase):
    def test_list_exits_zero_and_lists_m1_to_m8(self):
        r = run_sh("scripts/checks.sh", "--list")
        self.assertEqual(r.returncode, 0, r.stderr)
        for i in range(1, 9):
            self.assertIn(f"M{i}", r.stdout, f"--list output missing M{i}")

    def test_every_milestone_script_exists_and_is_executable(self):
        for i in range(1, 9):
            p = os.path.join(ROOT, "scripts", "checks", f"m{i}.sh")
            self.assertTrue(os.path.isfile(p), f"missing {p}")
            self.assertTrue(os.access(p, os.X_OK), f"{p} is not executable")

    def test_milestone_scripts_are_posix_sh(self):
        for i in range(1, 9):
            p = os.path.join(ROOT, "scripts", "checks", f"m{i}.sh")
            if not os.path.isfile(p):
                continue
            r = subprocess.run(["sh", "-n", p], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, f"{p}: sh -n failed: {r.stderr}")

    def test_unknown_milestone_exits_nonzero(self):
        r = run_sh("scripts/checks.sh", "m99")
        self.assertNotEqual(r.returncode, 0)

    def test_dispatch_runs_the_matching_script(self):
        # m1 is already satisfied (verify.sh green + --help), so dispatching
        # it must exit 0; this proves checks.sh really runs the script.
        r = run_sh("scripts/checks.sh", "m1")
        self.assertEqual(r.returncode, 0, f"m1 dispatch failed:\n{r.stdout}\n{r.stderr}")


if __name__ == "__main__":
    unittest.main()