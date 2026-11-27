"""Zweck: Reproduzierbarer Vergleich von Rohdaten mit vorhandenen E57-Referenzen.
Hardware: RTC360-Projektordner. Autor: Codex für Johann Gerner.
"""

import argparse
import json
import subprocess
import xml.etree.ElementTree as ET
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parent.parent
TOC_FILENAME = "VGFibGVPZkNvbnRlbnQ="


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("job", type=Path)
    parser.add_argument("references", type=Path)
    parser.add_argument("--output", type=Path, default=PROJECT_ROOT / "docs/reference-comparison.json")
    args = parser.parse_args()
    executable = Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")
    job = ET.parse(args.job / TOC_FILENAME).getroot()
    reports = []
    for setup in sorted(path for path in args.job.iterdir() if path.is_dir()):
        if not (setup / TOC_FILENAME).is_file():
            continue
        metadata = ET.parse(setup / TOC_FILENAME).getroot()
        name = metadata.attrib["Name"]
        reference = args.references / f'{job.attrib["Name"]}- {name}.e57'
        slices = list(setup.glob("0-*.scan"))
        if len(slices) != 1:
            raise ValueError(f"{setup}: erster Slice fehlt oder ist nicht eindeutig")
        command = [str(executable), "compare-reference", str(slices[0]), str(reference)]
        result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", check=True)
        report = json.loads(result.stdout)
        report["setup"] = setup.name
        report["reference"] = reference.name
        reports.append(report)
        print(f'{name}: {report["matched"]} Vergleiche, XYZ-RMS {report["xyz_rms_m"]:.6f} m, '
              f'Tilt-RMS {report["tilt_forward_rms_m"]:.6f} m', flush=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(reports, ensure_ascii=False, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
