"""Zweck: Diagnoseprofil unverändert an weiteren RTC360-Standpunkten prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import hashlib
import json
import math
import subprocess
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOC = "VGFibGVPZkNvbnRlbnQ="
PROFILE_NAME = "profile_tangents_1_sin_el_cos_el"


def metadata(setup):
    xml = ET.parse(setup / TOC).getroot()
    parameters = json.loads(xml.findtext(".//KinematicParameters"))
    canonical = json.dumps(parameters, sort_keys=True, separators=(",", ":"))
    return {
        "setup": str(setup),
        "attributes": {key: xml.attrib.get(key) for key in
                       ("Id", "Name", "CreatorDevice", "Creation", "Temperature", "WarmUpState", "ApiVersion")},
        "kinematic_sha256": hashlib.sha256(canonical.encode("utf-8")).hexdigest(),
        "kinematic_parameters": parameters,
    }


def summarize(model, held_out_only=False):
    groups = [g for g in model["groups"] if not held_out_only or g["partition"] == "held_out_odd_slices"]
    count = sum(g["count"] for g in groups)
    result = {"count": count, "coefficients_rad": model["coefficients_rad"]}
    for key in ("baseline_xyz_rms_m", "fitted_xyz_rms_m", "fitted_direction_rms_arcsec"):
        result[key] = math.sqrt(sum(g["count"] * g[key] ** 2 for g in groups) / count) if count else None
    result["fitted_xyz_max_m"] = max((g["fitted_xyz_max_m"] for g in groups), default=None)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("job", type=Path)
    parser.add_argument("references", type=Path)
    parser.add_argument("profile_report", type=Path)
    parser.add_argument("--setups", nargs="+", required=True, help="Standpunktnummern, z.B. 001 005 009")
    parser.add_argument("--output", type=Path, default=ROOT / "docs/transfer-comparison.json")
    parser.add_argument("--range-outliers", action="store_true", help="Zusätzlich die größten Distanzfehler lokal untersuchen")
    args = parser.parse_args()
    original = json.loads(args.profile_report.read_text(encoding="utf-8-sig"))
    source_metadata = metadata(Path(original["source"]))
    job_name = ET.parse(args.job / TOC).getroot().attrib["Name"]
    result = {"profile_report": str(args.profile_report.resolve()), "source_metadata": source_metadata, "setups": []}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    for number in args.setups:
        if not number.isdecimal() or len(number) != 3:
            raise ValueError("Standpunktnummer muss genau drei Ziffern enthalten")
        matches = list(args.job.glob(f"Setup {number}-*"))
        if len(matches) != 1:
            raise ValueError(f"Standpunkt {number} nicht eindeutig")
        setup = matches[0]
        meta = metadata(setup)
        reference = args.references / f'{job_name}- {meta["attributes"]["Name"]}.e57'
        command = [str(Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")), "compare-grid", str(setup), str(reference), str(args.profile_report)]
        print(f"Prüfe {setup.name}", flush=True)
        completed = subprocess.run(command, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True)
        report = json.loads(completed.stdout)
        report_path = args.output.parent / f"transfer-setup-{number}.json"
        report_path.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
        models = {model["model"]: model for model in report["direction_diagnostics"]["models"]}
        entry = {
            "metadata": meta,
            "same_kinematic_parameters": meta["kinematic_sha256"] == source_metadata["kinematic_sha256"],
            "report": str(report_path),
            "reference_records_read": report["reference_records_read"],
            "frozen_all_slices": summarize(models["frozen_external_profile"]),
            "local_fit_held_out_slices": summarize(models[PROFILE_NAME], held_out_only=True),
            "range_error_distribution": report["residual_diagnostics"].get("range_error_distribution"),
        }
        if args.range_outliers:
            neighborhood_command = [str(Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")), "inspect-range-outliers", str(setup), str(report_path)]
            neighborhoods = subprocess.run(neighborhood_command, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True)
            neighborhood_path = args.output.parent / f"range-outliers-{number}.json"
            neighborhood_path.write_text(neighborhoods.stdout, encoding="utf-8")
            entry["range_neighborhood_report"] = str(neighborhood_path)
        result["setups"].append(entry)
        args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
        frozen = entry["frozen_all_slices"]
        print(f'{number}: unverändertes Profil XYZ-RMS {frozen["baseline_xyz_rms_m"] * 1000:.3f} -> '
              f'{frozen["fitted_xyz_rms_m"] * 1000:.3f} mm', flush=True)


if __name__ == "__main__":
    main()
