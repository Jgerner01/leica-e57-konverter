"""Zweck: Strukturproben mit bekannten Codes und abgeschnittenen Daten prüfen.
Hardware: Windows-PC. Autor: Codex für Johann Gerner.
"""
import unittest
from probe_block2_families import Bits, grouped, packbits, variable_code


class FamilyProbeTests(unittest.TestCase):
    def test_bit_order_and_bounds(self):
        self.assertEqual(Bits(bytes([0x35]), "msb").integer(4), 3)
        self.assertEqual(Bits(bytes([0x35]), "lsb").integer(4), 5)
        with self.assertRaises(ValueError):
            Bits(b"", "msb").bit()
        with self.assertRaises(ValueError):
            Bits(b"\x00", "msb").skip(9)

    def test_rice_remainder_before_and_after_prefix(self):
        self.assertTrue(variable_code(bytes([0b00110101]), [2, 2], "msb", 1, "rice"))
        # Zwei Codes: Rest 10 / Praefix 001, Rest 01 / Praefix 1.
        self.assertTrue(variable_code(bytes([0b10001011]), [2, 2], "msb", 1, "rice", True))
        self.assertFalse(variable_code(bytes([0]), [2], "msb", 1, "rice"))

    def test_exp_golomb_and_delta(self):
        # Exp-Golomb k=0 fuer 0,1,2: 1 / 010 / 011, ein Paddingbit.
        self.assertTrue(variable_code(bytes([0xa6]), [0, 0, 0], "msb", 1, "exp_golomb"))
        self.assertFalse(variable_code(bytes([0xa6, 0]), [0, 0, 0], "msb", 1, "exp_golomb"))
        # Elias-Delta fuer 1,2,3: 1 / 0100 / 0101, sieben Paddingbits.
        self.assertTrue(variable_code(bytes([0xa2, 0x80]), [0, 0, 0], "msb", 1, "delta"))
        self.assertFalse(variable_code(bytes([0xa2]), [0, 0, 0], "msb", 1, "delta"))

    def test_group_headers_padding_and_truncation(self):
        self.assertTrue(grouped(bytes([0x26]), 2, "msb", 2, 4, False, False))
        self.assertTrue(grouped(bytes([0x4c]), 2, "msb", 2, 3, True, False))
        self.assertFalse(grouped(bytes([0x26]), 3, "msb", 2, 4, False, False))
        self.assertFalse(grouped(bytes([0x26]), 2, "msb", 4, 4, False, True))

    def test_packbits_literals_runs_and_truncation(self):
        data = bytes([1, 11, 22, 254, 33])
        self.assertTrue(packbits(data, 5))
        self.assertTrue(packbits(data + bytes([128]), 5))
        self.assertFalse(packbits(data, 4))
        self.assertFalse(packbits(data[:-1], 5))
        self.assertFalse(packbits(bytes([2, 11]), 3))

    def test_prefix_limit_and_full_byte_tail(self):
        self.assertFalse(variable_code(bytes(5), [0], "msb", 1, "rice"))
        self.assertFalse(grouped(bytes([0x26, 0]), 2, "msb", 2, 4, False, False))


if __name__ == "__main__":
    unittest.main()
