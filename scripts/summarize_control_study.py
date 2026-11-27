"""Zweck: Kontroll- und Extremfenster einschließlich Darstellungsauflösung vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import json
import math
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent.parent
SIZE = 5
CENTER = SIZE // 2
MANTISSA_BITS = 13
VARIATION_TOLERANCE_M = 1e-9


def summarize(path):
    report = json.loads(path.read_text(encoding="utf-8-sig"))
    neighbors = inside = quantized_lower = 0
    ratios = []
    for window in report["windows"]:
        raw = window["raw"]["ranges_m"]
        reference = window["reference_ranges_m"]
        quantized = [[None] * SIZE for _ in range(SIZE)]
        for row in range(SIZE):
            for col in range(SIZE):
                a, b = raw[row][col], reference[row][col]
                if a is None or b is None or a <= 0 or b <= 0:
                    continue
                step = math.ldexp(1.0, math.frexp(b)[1] - 1 - MANTISSA_BITS)
                lower, upper = math.floor(b / step) * step, math.ceil(b / step) * step
                quantized[row][col] = lower if b - lower <= upper - b else upper
                if (row, col) != (CENTER, CENTER):
                    neighbors += 1
                    inside += a in (lower, upper)
        total = 0.0
        for row in range(SIZE):
            for col in range(SIZE):
                if quantized[row][col] is None:
                    continue
                for rr, cc in ((row + 1, col), (row, col + 1)):
                    if rr < SIZE and cc < SIZE and quantized[rr][cc] is not None:
                        total += abs(quantized[row][col] - quantized[rr][cc])
        original = window["statistics"]["raw_total_variation_m"]
        quantized_lower += total < original - VARIATION_TOLERANCE_M
        if original > 0:
            ratios.append(total / original)
    stats = [w["statistics"] for w in report["windows"]]
    return {
        "windows": len(stats), "unique_requested_cells": report["requested_reference_cells"],
        "missing_cells": report["missing_reference_cells"],
        "neighbor_occurrences": neighbors, "neighbors_inside_13bit_rounding_bracket": inside,
        "windows_with_large_neighbors": sum(s["neighbors_at_least_10mm"] > 0 for s in stats),
        "large_neighbor_occurrences": sum(s["neighbors_at_least_10mm"] for s in stats),
        "windows_with_lower_e57_variation": sum(s["reference_total_variation_m"] < s["raw_total_variation_m"] - VARIATION_TOLERANCE_M for s in stats),
        "windows_with_lower_quantized_e57_variation": quantized_lower,
        "median_quantized_e57_to_raw_variation_ratio": median(ratios) if ratios else None,
    }


def main():
    precision = json.loads((ROOT / "docs/range-precision.json").read_text(encoding="utf-8"))
    results = []
    for control_path in sorted((ROOT / "docs/control-windows").glob("*-controls.json")):
        stem = control_path.name.removesuffix("-controls.json")
        selection = json.loads((ROOT / "docs/control-analysis" / f"{stem}.json").read_text(encoding="utf-8"))
        matches = selection["residual_diagnostics"]["control_matches"]
        found = [m for m in matches if m["control"] is not None]
        extreme_path = ROOT / "docs/paired-windows" / f"{stem}-windows.json"
        for path in (control_path, extreme_path):
            report = json.loads(path.read_text(encoding="utf-8"))
            for window in report["windows"]:
                scan = str((Path(report["source"]) / window["raw"]["source_slice"]).resolve())
                if precision["headers"][scan]["mantissa_bits"] != MANTISSA_BITS:
                    raise ValueError("Nicht unterstützte Mantissenbreite")
        results.append({"source": selection["source"], "matched_controls": len(found),
                        "same_slice_matches": sum(m["same_slice"] for m in found),
                        "maximum_relative_distance_difference": max((m["relative_distance_difference"] for m in found), default=None),
                        "extremes": summarize(extreme_path), "controls": summarize(control_path)})
    if len(results) != 3:
        raise ValueError("Drei abgeschlossene Standpunktvergleiche erforderlich")
    output = {"method": "Nachbarvorkommen ohne Mittelpunkt. Zusätzliche reine Darstellungsprobe: E57-Distanzen auf nächstgelegenen 13-Bit-Mantissenwert gerundet, bei Gleichstand nach unten. Identische gültige Kanten; keine Änderung von Eingangs- oder Exportdaten. Kein Nachweis der tatsächlichen Leica-Rundung oder Filterung.", "setups": results}
    (ROOT / "docs/control-windows/study-summary.json").write_text(json.dumps(output, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(output, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
