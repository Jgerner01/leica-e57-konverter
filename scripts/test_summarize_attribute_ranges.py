"""Zweck: Erhalt der Stichprobe und Bitmusterprüfung der Distanzanalyse testen.
Hardware: Keine; synthetische Werte. Autor: Codex für Johann Gerner.
"""
import unittest
from copy import deepcopy
from summarize_attribute_ranges import validate, grouped


class RangeSummaryTests(unittest.TestCase):
    def test_original_changes_and_incorrect_bits_are_rejected(self):
        original = {"source": "test", "samples": [{"status": "missing", "raw_row": 4}]}
        enriched = deepcopy(original)
        enriched["samples"][0].update(raw_range_m=1.0, raw_range_bits=0x3f800000,
                                      raw_range_class="positive")
        validate(original, enriched)
        for field, value in (("raw_row", 5), ("raw_range_bits", 0), ("raw_range_class", "negative")):
            broken = deepcopy(enriched)
            broken["samples"][0][field] = value
            with self.assertRaises(ValueError):
                validate(original, broken)

    def test_positive_missing_and_negative_missing_stay_separate(self):
        base = {"nibble": 2, "status": "missing", "mask": False, "run": 0}
        samples = [{**base, "raw_range_class": category, "raw_range_m": value}
                   for category, value in (("positive", 1.0), ("negative", -0.5))]
        result = grouped(samples)
        self.assertEqual(result["positive"]["status"], {"missing": 1})
        self.assertEqual(result["negative"]["samples"], 1)
        self.assertEqual(result["nonfinite"]["samples"], 0)
        self.assertEqual(result["positive"]["range_distributions"][0]["median_m"], 1.0)


if __name__ == "__main__":
    unittest.main()
