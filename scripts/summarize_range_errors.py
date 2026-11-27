"""Zweck: Distanzfehler, Fehleranteile und lokale Extremfälle zusammenfassen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import json
import math
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SMALL_ERROR_M = 0.001
LARGE_ERROR_M = 0.01
PERCENT = 100.0


def summarize(report_path):
    report = json.loads(report_path.read_text(encoding="utf-8-sig"))
    diagnostics = report["residual_diagnostics"]
    distance_bins = [b for b in diagnostics["bins"] if b["dimension"] == "reference_distance_m"]
    count = sum(b["count"] for b in distance_bins)
    if not count:
        raise ValueError(f"Keine verglichenen Punkte in {report_path}")
    squared_sum = sum(b["count"] * b["range_rms_m"] ** 2 for b in distance_bins)
    mean = sum(b["count"] * b["signed_range_mean_m"] for b in distance_bins) / count
    distribution = diagnostics["range_error_distribution"]
    assert sum(b["count"] for b in distribution) == count
    small = sum(b["count"] for b in distribution if b["absolute_error_upper_exclusive_m"] is not None
                and b["absolute_error_upper_exclusive_m"] <= SMALL_ERROR_M)
    large = [b for b in distribution if b["absolute_error_lower_inclusive_m"] >= LARGE_ERROR_M]
    external = next(m for m in report["direction_diagnostics"]["models"] if m["model"] == "frozen_external_profile")
    assert sum(g["count"] for g in external["groups"]) == count
    xyz_squared_sum = sum(g["count"] * g["fitted_xyz_rms_m"] ** 2 for g in external["groups"])
    neighborhood_path = report_path.with_name(report_path.name.replace("transfer-setup", "range-outliers"))
    neighborhoods = json.loads(neighborhood_path.read_text(encoding="utf-8-sig"))["neighborhoods"]
    codes = Counter((p["center_run_raw"], p["center_nibble_raw"]) for p in neighborhoods)
    return {
        "source": report["source"], "report": str(report_path.resolve()), "compared": count,
        "sampled": report["sampled_records"], "range_rms_m": math.sqrt(squared_sum / count),
        "signed_range_mean_m": mean,
        "range_squared_fraction_of_frozen_xyz": squared_sum / xyz_squared_sum if xyz_squared_sum else None,
        "below_1mm_count": small, "below_1mm_percent": PERCENT * small / count,
        "at_least_10mm_count": sum(b["count"] for b in large),
        "at_least_10mm_percent": PERCENT * sum(b["count"] for b in large) / count,
        "at_least_10mm_squared_error_fraction": sum(b["squared_error_fraction"] for b in large),
        "best_constant_offset_squared_error_reduction_fraction": count * mean ** 2 / squared_sum if squared_sum else 0.0,
        "neighborhoods": len(neighborhoods),
        "reference_inside_window_count": sum(p["reference_inside_window_range"] for p in neighborhoods),
        "neighbor_median_closer_count": sum(abs(p["neighbor_median_m"] - p["reference_range_m"]) < abs(p["signed_center_error_m"])
                                            for p in neighborhoods if p["neighbor_median_m"] is not None),
        "negative_range_error_count": sum(p["signed_center_error_m"] < 0 for p in neighborhoods),
        "window_span_min_m": min(p["window_span_m"] for p in neighborhoods),
        "window_span_max_m": max(p["window_span_m"] for p in neighborhoods),
        "center_codes": [{"run": code[0], "nibble": code[1], "count": n} for code, n in sorted(codes.items())],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, nargs="?", default=ROOT / "docs/range-analysis")
    args = parser.parse_args()
    reports = sorted(args.directory.glob("transfer-setup-*.json"))
    if not reports:
        parser.error("Keine Vergleichsberichte gefunden")
    results = [summarize(path) for path in reports]
    output = args.directory / "range-summary.json"
    output.write_text(json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(results, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
