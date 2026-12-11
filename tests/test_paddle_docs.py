"""roms/LICENSES.md and ACCEPTANCE.md must document the br8kout paddle keys as
the hex keys 7 and 9 (the 2026-12-11 ux probe measured only 7/9 move the
paddle; a/d are byte-identical to no-input), and must not claim "A and D"."""

import os
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LICENSES = os.path.join(ROOT, "roms", "LICENSES.md")
ACCEPTANCE = os.path.join(ROOT, "ACCEPTANCE.md")


class TestPaddleDocs(unittest.TestCase):
    def test_licenses_names_hex_keys_7_and_9(self):
        with open(LICENSES, encoding="utf-8") as f:
            text = f.read()
        self.assertIn(
            "7 and 9",
            text,
            "roms/LICENSES.md does not document the paddle keys as '7 and 9'",
        )

    def test_licenses_does_not_claim_ad(self):
        with open(LICENSES, encoding="utf-8") as f:
            text = f.read()
        self.assertNotIn(
            "A and D",
            text,
            "roms/LICENSES.md still claims the paddle is 'A and D' — "
            "the ux probe showed a/d do not move the paddle",
        )

    def test_acceptance_does_not_claim_ad(self):
        with open(ACCEPTANCE, encoding="utf-8") as f:
            text = f.read()
        self.assertNotIn(
            "A and D",
            text,
            "ACCEPTANCE.md still claims the paddle is 'A and D' — "
            "the ux probe showed a/d do not move the paddle",
        )
        self.assertNotIn(
            "paddle moves with A/D",
            text,
            "ACCEPTANCE.md M6 still claims 'paddle moves with A/D' — "
            "a user pressing A/D sees nothing",
        )

    def test_acceptance_names_hex_keys_7_and_9(self):
        with open(ACCEPTANCE, encoding="utf-8") as f:
            text = f.read()
        self.assertIn(
            "7 and 9",
            text,
            "ACCEPTANCE.md does not document the paddle keys as '7 and 9'",
        )


if __name__ == "__main__":
    unittest.main()