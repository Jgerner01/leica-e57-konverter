"""Zweck: Paarweise E57-/Rohdatenfenster aus vorhandenen Referenzvergleichen prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import json
import subprocess
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent.parent
VARIATION_TOLERANCE_M = 1e-9


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/paired-windows")
    parser.add_argument("--controls", action="store_true", help="Distanzähnliche Kontrollfenster statt Extremfenster")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    summaries = []
    for path in args.reports:
        comparison = json.loads(path.read_text(encoding="utf-8-sig"))
        print(f'Prüfe {comparison["source"]}', flush=True)
        command = [str(Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")), "compare-control-windows" if args.controls else "compare-windows", comparison["source"], str(path)]
        result = subprocess.run(command, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True)
        report = json.loads(result.stdout)
        output = args.output / (path.stem + ("-controls.json" if args.controls else "-windows.json"))
        output.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
        stats = [w["statistics"] for w in report["windows"]]
        ratios = [s["reference_total_variation_m"] / s["raw_total_variation_m"] for s in stats if s["raw_total_variation_m"] > 0]
        summary = {"source": report["source"], "report": str(output),
                   "selection": report["selection"],
                   "records_read": report["reference_records_read"], "windows": len(stats),
                   "unique_requested_reference_cells": report["requested_reference_cells"],
                   "missing_reference_cells": report["missing_reference_cells"], "invalid_reference_cells": report["invalid_reference_cells"],
                   "neighbor_occurrences": sum(s["paired_neighbors"] for s in stats),
                   "neighbor_occurrences_at_least_10mm": sum(s["neighbors_at_least_10mm"] for s in stats),
                   "large_neighbor_occurrences_same_sign": sum(s["large_neighbors_same_sign_as_center"] for s in stats),
                   "windows_without_large_neighbors": sum(s["neighbors_at_least_10mm"] == 0 for s in stats),
                   "windows_with_lower_e57_variation": sum(s["reference_total_variation_m"] < s["raw_total_variation_m"] - VARIATION_TOLERANCE_M for s in stats),
                   "median_e57_to_raw_variation_ratio": median(ratios) if ratios else None}
        summaries.append(summary)
        (args.output / "summary.json").write_text(json.dumps(summaries, ensure_ascii=False, indent=2), encoding="utf-8")
        print(json.dumps(summary, ensure_ascii=True), flush=True)


if __name__ == "__main__":
    main()
