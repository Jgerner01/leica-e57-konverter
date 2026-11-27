"""Zweck: Rohdistanzklassen und E57-Anwesenheit derselben Stichprobe vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
import struct
from collections import Counter
from statistics import median
from pathlib import Path

from summarize_attribute_presence import SETUPS, ROOT, summarize

RANGE_FIELDS = {"raw_range_m", "raw_range_bits", "raw_range_class"}
CLASSES = ("positive", "negative", "zero", "nonfinite")


def validate(original, enriched):
    if {k: v for k, v in enriched.items() if k not in ("samples", "range_probe")} != {
            k: v for k, v in original.items() if k != "samples"}:
        raise ValueError("Ursprüngliche Berichtsmetadaten verändert")
    if len(original["samples"]) != len(enriched["samples"]):
        raise ValueError("Stichprobenzahl verändert")
    for before, after in zip(original["samples"], enriched["samples"]):
        if before != {k: v for k, v in after.items() if k not in RANGE_FIELDS}:
            raise ValueError("Ursprüngliche Stichprobe verändert")
        value = struct.unpack("<f", struct.pack("<I", after["raw_range_bits"]))[0]
        expected = "nonfinite" if not math.isfinite(value) else (
            "positive" if value > 0 else "negative" if value < 0 else "zero")
        if after["raw_range_class"] != expected:
            raise ValueError("Rohdistanzklasse widerspricht Bitmuster")
        if after["raw_range_m"] != (value if math.isfinite(value) else None):
            raise ValueError("Rohdistanz widerspricht Bitmuster")


def grouped(samples):
    result = {}
    for category in CLASSES:
        selected = [s for s in samples if s["raw_range_class"] == category]
        distributions = []
        for nibble, status in sorted({(s["nibble"], s["status"]) for s in selected}):
            values = [s["raw_range_m"] for s in selected
                      if s["nibble"] == nibble and s["status"] == status
                      and s["raw_range_m"] is not None]
            distributions.append({"nibble": nibble, "status": status, "finite_count": len(values),
                                  "minimum_m": min(values) if values else None,
                                  "median_m": median(values) if values else None,
                                  "maximum_m": max(values) if values else None,
                                  "distinct_values": len(set(values))})
        result[category] = {"samples": len(selected), "range_distributions": distributions,
                            "status": dict(Counter(s["status"] for s in selected)),
                            **summarize(selected)}
    return result


def main():
    reports, samples = [], []
    for setup in SETUPS:
        original_data = (ROOT / "docs" / f"attribute-presence-{setup}.json").read_bytes()
        data = (ROOT / "docs" / f"attribute-ranges-{setup}.json").read_bytes()
        original, report = json.loads(original_data), json.loads(data)
        validate(original, report)
        reports.append({"setup": setup, "original_sha256": hashlib.sha256(original_data).hexdigest(),
                        "enriched_sha256": hashlib.sha256(data).hexdigest(),
                        "decoded_raw_samples": report["range_probe"]["decoded_raw_samples"],
                        "classes": grouped(report["samples"])})
        samples.extend(report["samples"])
    output = {"method": "Unveränderte feste räumliche Stichprobe; Originalfelder vollständig verglichen, Float32-Bitmuster geprüft. E57-Anwesenheit übernommen. Keine Filterung und keine Gleichsetzung positiver Rohdistanz mit gültigem Echo.",
              "sample_count": len(samples), "setups": reports,
              "decoded_raw_samples": sum(r["decoded_raw_samples"] for r in reports),
              "classes": grouped(samples)}
    (ROOT / "docs/attribute-ranges-summary.json").write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"samples":len(samples), "decoded":output["decoded_raw_samples"],
                     "classes":{k:{f:v[f] for f in ("samples", "status", "nibbles")}
                                for k,v in output["classes"].items()}}, indent=2))


if __name__ == "__main__":
    main()
