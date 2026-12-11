#!/usr/bin/env python3
"""M8 version leg: version = "0.1.0" in all three Cargo.tomls, and m8.sh's
version leg must be satisfiable (per-file grep, not the broken multi-file
`grep -c | grep -q 3` that never matched). Run: python3 tests/test_m8_version.py
"""
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOMLS = ["Cargo.toml", "chip8-core/Cargo.toml", "chip8-cli/Cargo.toml"]
LINE = '^version = "0.1.0"'


class TestM8Version(unittest.TestCase):
    def test_version_line_in_all_three(self):
        for rel in TOMLS:
            with self.subTest(rel=rel):
                text = (ROOT / rel).read_text()
                self.assertRegex(text, re.compile(r'^version = "0\.1\.0"', re.M),
                                 msg=f"{rel} lacks a `version = \"0.1.0\"` line (M8)")

    def test_m8_version_leg_is_satisfiable(self):
        # The old leg `grep -c '^version' f1 f2 f3 | grep -q 3` emits per-file
        # "file:count" lines and can never match; m8.sh must grep each file.
        text = (ROOT / "scripts/checks/m8.sh").read_text()
        code = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))
        self.assertNotIn("grep -q 3", code,
                         msg="m8.sh still uses the unsatisfiable `grep -q 3` version leg")
        for rel in TOMLS:
            self.assertIn(rel, text, msg=f"m8.sh version leg does not check {rel}")

    def test_version_leg_can_fail_on_missing_line(self):
        # Negative control: in a temp copy with the root version line removed,
        # the per-file leg must fail (the check is discriminative, not vacuous).
        tmp = Path(tempfile.mkdtemp(prefix="m8ver-", dir="/tmp/opencode"))
        try:
            for rel in TOMLS:
                dst = tmp / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(ROOT / rel, dst)
            root = (tmp / "Cargo.toml").read_text()
            (tmp / "Cargo.toml").write_text(
                re.sub(r"^version = .*$\n?", "", root, flags=re.M))
            r = subprocess.run(["grep", "-q", LINE, str(tmp / "Cargo.toml")],
                               capture_output=True)
            self.assertNotEqual(r.returncode, 0,
                                msg="version leg passed on a tree WITHOUT the version line")
            for rel in TOMLS[1:]:
                r = subprocess.run(["grep", "-q", LINE, str(tmp / rel)],
                                   capture_output=True)
                self.assertEqual(r.returncode, 0, msg=f"leg fails on intact {rel}")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()