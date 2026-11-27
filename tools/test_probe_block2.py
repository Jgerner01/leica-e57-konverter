"""Zweck: Bitgrenzen der Forschungsprobe prüfen.
Hardware: Windows-PC. Autor: Codex für Johann Gerner.
"""
import unittest
from probe_block2 import probe_rice


class RiceProbeTests(unittest.TestCase):
    def test_known_codewords_and_padding(self):
        # MSB: 001 10 / 1 01, also zwei Codes mit Restbreite 2.
        result = probe_rice(bytes([0b00110101]), [2, 2], "msb", 1)
        self.assertTrue(result["length_compatible"])
        self.assertEqual(result["remaining_bits"], 0)
        result = probe_rice(bytes([0b10101100]), [2, 2], "lsb", 1)
        self.assertTrue(result["complete"])
        self.assertEqual(result["samples"], 2)

    def test_truncated_unary_and_remainder(self):
        result = probe_rice(bytes([0]), [0], "msb", 1)
        self.assertFalse(result["complete"])
        self.assertEqual(result["samples"], 0)
        result = probe_rice(bytes([1]), [2], "msb", 1)
        self.assertFalse(result["complete"])
        self.assertEqual(result["reason"], "remainder_truncated")

    def test_extra_full_byte_is_not_padding(self):
        result = probe_rice(bytes([0x80, 0]), [0], "msb", 1)
        self.assertTrue(result["complete"])
        self.assertFalse(result["length_compatible"])


if __name__ == "__main__":
    unittest.main()
