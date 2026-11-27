"""Zweck: Rasterzuordnung und Fehlerschranken der Zusatzwertanalyse prüfen.
Hardware: Keine; synthetische Daten. Autor: Codex für Johann Gerner.
"""
import unittest
from copy import deepcopy

from probe_window_attributes import collect_cells, decode, summarize, SIZE, CENTER


class AttributeTests(unittest.TestCase):
    def test_sparse_zero_padding_and_nibble_order(self):
        rows = decode(5, bytes([0b11110101]), bytes([0, 127, 255]),
                      bytes([2, 8, 3, 9]), bytes([0x12, 0x34, 0x5F]))
        self.assertEqual([r["sparse"] for r in rows], [0, None, 127, None, 255])
        self.assertEqual([r["run"] for r in rows], [8, 8, 9, 9, 9])
        self.assertEqual([r["nibble"] for r in rows], [1, 2, 3, 4, 5])

    def test_corrupt_blocks_rejected(self):
        for runs in (bytes([1]), bytes([0, 1, 2, 0]), bytes([3, 0]), bytes([1, 0])):
            with self.assertRaises(ValueError):
                decode(2, bytes([3]), bytes([1, 2]), runs, bytes([0]))
        with self.assertRaises(ValueError):
            decode(2, bytes([3]), bytes([1]), bytes([2, 0]), bytes([0]))
        with self.assertRaises(ValueError):
            decode(2, b"", b"", bytes([2, 0]), bytes([0]))

    def test_overlap_deduplicated_and_conflicts_rejected(self):
        status = [["not_requested"] * SIZE for _ in range(SIZE)]
        status[CENTER][CENTER] = "missing"
        window = {"raw": {"source_slice": "slice.scan",
                          "original_error": {"raw_global_row": 10, "raw_column": 20},
                          "ranges_m": [[1.0] * SIZE for _ in range(SIZE)]},
                  "reference_status": status,
                  "signed_range_errors_m": [[None] * SIZE for _ in range(SIZE)]}
        report = {"windows": [window, deepcopy(window)], "requested_reference_cells": 1,
                  "missing_reference_cells": 1, "invalid_reference_cells": 0}
        cells, _ = collect_cells(report)
        self.assertEqual(list(cells), [("slice.scan", 10, 20)])
        report["windows"][1]["reference_status"][CENTER][CENTER] = "invalid"
        with self.assertRaises(ValueError):
            collect_cells(report)

    def test_status_error_and_sparse_absence_remain_distinct(self):
        base = {"mask": 0, "sparse": None, "run": 0, "nibble": 6, "raw_range_m": 1.0}
        cells = [{**base, "status": status, "error_m": error}
                 for status, error in (("missing", None), ("invalid", None),
                                       ("valid", -0.01), ("valid", 0.009))]
        result = summarize(cells)
        self.assertEqual(result["valid"]["cells"], 2)
        self.assertEqual(result["valid_error_ge_10mm"]["cells"], 1)
        self.assertEqual(result["missing"]["attributes"]["sparse"], {"absent": 1})
        self.assertEqual(result["invalid"]["cells"], 1)


if __name__ == "__main__":
    unittest.main()
