"""Zweck: Mittelpunkt-Ausschluss, ungültige Nachbarn und Gruppenzähler prüfen.
Hardware: Keine; synthetische Raster. Autor: Codex für Johann Gerner.
"""
import unittest
from summarize_attribute_context import metrics, statistics, SIZE, CENTER


class ContextTests(unittest.TestCase):
    def sample(self):
        return {"raw_range_m": 1.0, "status": "missing",
                "context": {"ranges_m": [[1.0] * SIZE for _ in range(SIZE)]}}

    def test_neighbors_exclude_center_and_nonpositive_values(self):
        sample = self.sample()
        sample["raw_range_m"] = 3.0
        sample["context"]["ranges_m"][CENTER][CENTER] = 3.0
        sample["context"]["ranges_m"][0][:3] = [None, -1.0, 0.0]
        result = metrics(sample)
        self.assertEqual(result["positive_neighbors"], 21)
        self.assertEqual(result["neighbor_span_m"], 0.0)
        self.assertEqual(result["center_minus_neighbor_median_abs_m"], 2.0)
        self.assertTrue(result["large_neighbor_jump"])

    def test_empty_group_and_center_mismatch(self):
        sample = self.sample()
        sample["metrics"] = metrics(sample)
        result = statistics([sample])
        self.assertEqual(result["valid"]["count"], 0)
        self.assertIsNone(result["valid"]["median_neighbor_span_m"])
        self.assertEqual(result["missing"]["windows_with_10cm_neighbor_jump"], 0)
        sample["context"]["ranges_m"][CENTER][CENTER] = 2.0
        with self.assertRaises(ValueError):
            metrics(sample)


if __name__ == "__main__":
    unittest.main()
