"""Zweck: Headergrenzen und Rundungsintervalle der Präzisionsprobe prüfen.
Hardware: Windows-PC. Autor: Codex für Johann Gerner.
"""
import math
import unittest
from probe_range_precision import parse_header, rounding_bracket

HEADER = bytes.fromhex("574d50484f544f001145400700004119000001f3000d04802008000001000094")


class PrecisionTests(unittest.TestCase):
    def test_observed_header_fields(self):
        result = parse_header(HEADER)
        self.assertEqual((result["columns"], result["rows"]), (16666, 500))
        self.assertEqual(result["mantissa_bits"], 13)
        self.assertEqual(result["exponent_bias"], 4)
        self.assertEqual(result["quantizer_indices_dc_lp_hp"], [0, 0, 0])
        self.assertFalse(result["trim_flexbits"])

    def test_truncated_and_unsupported_headers_fail(self):
        for length in range(27):
            with self.subTest(length=length), self.assertRaises(ValueError):
                parse_header(HEADER[:length])
        tiled = bytearray(HEADER)
        tiled[9] |= 128
        with self.assertRaises(ValueError):
            parse_header(tiled)
        bad_mantissa = bytearray(HEADER)
        bad_mantissa[21] = 24
        with self.assertRaises(ValueError):
            parse_header(bad_mantissa)

    def test_exact_values_and_exponent_boundary(self):
        self.assertEqual(rounding_bracket(16.0, 13), (16.0, 16.0, 1 / 512))
        lower, upper, step = rounding_bracket(math.nextafter(16.0, 0.0), 13)
        self.assertEqual(step, 1 / 1024)
        self.assertEqual((lower, upper), (16 - step, 16.0))
        self.assertEqual(rounding_bracket(20.001, 13), (20.0, 20 + 1 / 512, 1 / 512))

    def test_invalid_distance_and_precision(self):
        for value in (0.0, -1.0, math.inf, math.nan):
            with self.assertRaises(ValueError):
                rounding_bracket(value, 13)
        for precision in (0, 24):
            with self.assertRaises(ValueError):
                rounding_bracket(1.0, precision)


if __name__ == "__main__":
    unittest.main()
