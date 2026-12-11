"""M7 keypress check must compare input vs no-input at MATCHED frame counts.

QA found the original m7.sh compared a 10-frame title against a 40-frame
with-input run: the difference it saw was the title animation, so an inert
scripted key (danm8ku ignores key 1; its start chain reads keys 5/7/8/9)
still graded PASS — a false green masking whether --input does anything.

The fixed m7.sh runs the same frame count with and without --input and must
differ; it honours M7_KEYS_FILE so this test can prove the check fails when
the scripted input is inert.

Red on the pre-fix tree: the old m7.sh ignores M7_KEYS_FILE and exits 0 even
with an inert key script, so test_m7_fails_on_inert_input fails there.
"""
import os
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def run_m7(keys_file=None):
    env = dict(os.environ)
    env.pop("M7_KEYS_FILE", None)
    if keys_file is not None:
        env["M7_KEYS_FILE"] = keys_file
    return subprocess.run(
        ["sh", "scripts/checks/m7.sh"], cwd=ROOT, capture_output=True, text=True, env=env
    )


class M7Keypress(unittest.TestCase):
    def test_m7_passes_with_reactive_key(self):
        r = run_m7()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_m7_fails_on_inert_input(self):
        # danm8ku ignores key 1: its ExA1 start chain and Ex9E gameplay read
        # keys 5/7/8/9 only, so an inert script must NOT grade PASS.
        with tempfile.TemporaryDirectory() as td:
            inert = os.path.join(td, "inert.txt")
            with open(inert, "w") as f:
                f.write("100 1 press\n110 1 release\n")
            r = run_m7(inert)
            self.assertNotEqual(
                r.returncode, 0, "m7 graded inert scripted input as PASS"
            )


if __name__ == "__main__":
    unittest.main()