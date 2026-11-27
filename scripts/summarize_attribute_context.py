"""Zweck: Winkel- und Nachbarschaftsverteilungen der Nibble-4-Stichprobe vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
from collections import defaultdict
from statistics import median
from summarize_attribute_presence import ROOT, SETUPS

SIZE = 5
CENTER = SIZE // 2
JUMP_M = 0.1
ELEVATION_BIN_DEG = 15
AZIMUTH_BIN_DEG = 30


def metrics(sample):
    grid = sample["context"]["ranges_m"]
    if len(grid) != SIZE or any(len(row) != SIZE for row in grid):
        raise ValueError("Falsche Fenstergröße")
    center = sample["raw_range_m"]
    if grid[CENTER][CENTER] != center or center <= 0:
        raise ValueError("Fenstermittelpunkt widersprüchlich")
    neighbors = [v for r, row in enumerate(grid) for c, v in enumerate(row)
                 if (r, c) != (CENTER, CENTER) and v is not None and v > 0]
    middle = median(neighbors) if neighbors else None
    return {"positive_neighbors": len(neighbors),
            "neighbor_span_m": max(neighbors) - min(neighbors) if neighbors else None,
            "center_minus_neighbor_median_abs_m": abs(center - middle) if middle is not None else None,
            "large_neighbor_jump": any(abs(v - center) >= JUMP_M for v in neighbors)}


def statistics(rows):
    result = {}
    for status in ("valid", "missing"):
        selected = [s for s in rows if s["status"] == status]
        result[status] = {"count":len(selected),
            "windows_with_10cm_neighbor_jump":sum(s["metrics"]["large_neighbor_jump"] for s in selected),
            "windows_with_fewer_than_24_positive_neighbors":sum(s["metrics"]["positive_neighbors"] < SIZE * SIZE - 1 for s in selected)}
        for field in ("neighbor_span_m", "center_minus_neighbor_median_abs_m"):
            values = [s["metrics"][field] for s in selected if s["metrics"][field] is not None]
            result[status]["median_" + field] = median(values) if values else None
    return result


def tables(rows, key):
    groups = defaultdict(list)
    for sample in rows:
        groups[key(sample)].append(sample)
    return [{"bin":k, **statistics(v)} for k,v in sorted(groups.items())]


def summarize(rows):
    return {"overall":statistics(rows),
        "elevation_bins":tables(rows, lambda s: math.floor(s["context"]["direction_elevation_deg"] / ELEVATION_BIN_DEG) * ELEVATION_BIN_DEG),
        "azimuth_bins":tables(rows, lambda s: math.floor(s["context"]["direction_azimuth_deg"] / AZIMUTH_BIN_DEG) * AZIMUTH_BIN_DEG),
        "slice_bins":tables(rows, lambda s:s["context"]["slice_index"]),
        "raw_column_bins":tables(rows, lambda s:s["raw_column"])}


def main():
    all_rows, reports = [], []
    for setup in SETUPS:
        before_data = (ROOT / "docs" / f"attribute-ranges-{setup}.json").read_bytes()
        after_data = (ROOT / "docs" / f"attribute-context-{setup}.json").read_bytes()
        before, after = json.loads(before_data), json.loads(after_data)
        if {k:v for k,v in after.items() if k not in ("samples", "context_probe")} != {k:v for k,v in before.items() if k != "samples"}:
            raise ValueError("Originalmetadaten verändert")
        if len(before["samples"]) != len(after["samples"]):
            raise ValueError("Stichprobenzahl verändert")
        rows = []
        for original, sample in zip(before["samples"], after["samples"]):
            if original != {k:v for k,v in sample.items() if k != "context"}:
                raise ValueError("Originalstichprobe verändert")
            if (sample["nibble"] == 4) != ("context" in sample):
                raise ValueError("Falsche Kontextauswahl")
            if "context" in sample:
                if sample["status"] not in ("valid", "missing"):
                    raise ValueError("Nicht unterstützter Referenzstatus")
                sample["metrics"] = metrics(sample)
                rows.append(sample)
        if len(rows) != after["context_probe"]["enriched_samples"]:
            raise ValueError("Kontextzahl widersprüchlich")
        reports.append({"setup":setup, "input_sha256":hashlib.sha256(before_data).hexdigest(),
                        "context_sha256":hashlib.sha256(after_data).hexdigest(), **summarize(rows)})
        all_rows.extend(rows)
    output = {"method":"Nur positive Nibble-4-Stichprobe; Rohfenster ohne E57-Nachbarn. Winkel unkalibriert ohne Neigung. Bin-Untergrenzen inklusiv, Obergrenzen exklusiv. Nachbarstatistik ohne Mittelpunkt; Sprung mindestens 0,1 m zum Mittelpunkt. Deskriptive Gruppen, keine kausale Filterregel und keine Gesamtpunktstatistik.",
              "elevation_bin_deg":ELEVATION_BIN_DEG, "azimuth_bin_deg":AZIMUTH_BIN_DEG,
              "neighbor_jump_threshold_m":JUMP_M, "setups":reports, "combined":summarize(all_rows)}
    (ROOT / "docs/attribute-context-summary.json").write_text(json.dumps(output,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    print(json.dumps({k:output["combined"][k] for k in ("overall", "elevation_bins")},indent=2))


if __name__ == "__main__":
    main()
