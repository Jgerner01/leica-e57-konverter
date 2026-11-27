"""Zweck: Zusatzwerte nach E57-Anwesenheit in bestehenden Vergleichsfenstern prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import hashlib
import json
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

from probe_block2 import read_block

ROOT = Path(__file__).resolve().parent.parent
CLI = Path("C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe")
SIZE = 5
CENTER = SIZE // 2
BITS = 8
NIBBLE_BITS = 4
NIBBLE_MASK = 15
MAX_COLUMNS = 1_048_576
BLOCKS = (0, 1, 3, 4)
LARGE_ERROR_M = 0.01
STATUSES = ("valid", "missing", "invalid")


def decode(columns, mask, sparse, runs, nibbles):
    """Gleiche Strukturregeln wie packed_rows.rs; keine Qualitätsinterpretation."""
    if not 0 < columns <= MAX_COLUMNS:
        raise ValueError("Ungültige Spaltenzahl")
    if len(mask) != (columns + BITS - 1) // BITS or len(nibbles) != (columns + 1) // 2:
        raise ValueError("Bit-/Nibble-Länge passt nicht")
    present = [bool(mask[c // BITS] & (1 << (c % BITS))) for c in range(columns)]
    if sum(present) != len(sparse):
        raise ValueError("Sparse-Länge passt nicht")
    if len(runs) % 2:
        raise ValueError("Unvollständiges RLE-Paar")
    expanded = []
    for count, value in zip(runs[::2], runs[1::2]):
        if count == 0 or len(expanded) + count > columns:
            raise ValueError("Ungültige RLE-Länge")
        expanded.extend([value] * count)
    if len(expanded) != columns:
        raise ValueError("RLE-Raster unvollständig")
    values = iter(sparse)
    return [{"mask": int(present[c]), "sparse": next(values) if present[c] else None,
             "run": expanded[c],
             "nibble": (nibbles[c // 2] >> (NIBBLE_BITS if c % 2 == 0 else 0)) & NIBBLE_MASK}
            for c in range(columns)]


def collect_cells(report):
    cells = {}
    excluded = 0
    for window in report["windows"]:
        raw = window["raw"]
        point = raw["original_error"]
        for r in range(SIZE):
            for c in range(SIZE):
                status = window["reference_status"][r][c]
                if status == "not_requested":
                    excluded += 1
                    continue
                if status not in STATUSES:
                    raise ValueError("Unbekannter Referenzstatus")
                key = (raw["source_slice"], point["raw_global_row"] + r - CENTER,
                       point["raw_column"] + c - CENTER)
                cell = {"status": status, "raw_range_m": raw["ranges_m"][r][c],
                        "error_m": window["signed_range_errors_m"][r][c]}
                if key in cells and cells[key] != cell:
                    raise ValueError("Überlappende Zellen widersprechen sich")
                cells[key] = cell
    counts = Counter(c["status"] for c in cells.values())
    if (len(cells) != report["requested_reference_cells"]
            or counts["missing"] != report["missing_reference_cells"]
            or counts["invalid"] != report["invalid_reference_cells"]):
        raise ValueError("Zellzahlen widersprechen Fensterbericht")
    return cells, excluded


def summarize(cells):
    groups = defaultdict(list)
    for cell in cells:
        groups[cell["status"]].append(cell)
        if cell["status"] == "valid" and cell["error_m"] is not None:
            groups["valid_error_ge_10mm" if abs(cell["error_m"]) >= LARGE_ERROR_M
                   else "valid_error_lt_10mm"].append(cell)
    return {name: {"cells": len(rows),
                   "nonpositive_raw_cells": sum(c["raw_range_m"] <= 0 for c in rows),
                   "attributes": {field: dict(sorted(Counter(
                       "absent" if c[field] is None else str(c[field]) for c in rows
                   ).items())) for field in ("mask", "sparse", "run", "nibble")}}
            for name, rows in sorted(groups.items())}


class RowReader:
    def __init__(self, cli):
        self.cli = cli
        self.metadata = {}
        self.rows = {}
        self.evidence = []

    def row(self, path, row_index):
        key = (path, row_index)
        if key in self.rows:
            return self.rows[key]
        if path not in self.metadata:
            result = subprocess.run([str(self.cli), "inspect-rows", str(path)],
                                    check=True, capture_output=True)
            rows = json.loads(result.stdout)["rows"]
            self.metadata[path] = {r["prefix"]["row_offset_candidate"]: r for r in rows}
            if len(rows) != len(self.metadata[path]):
                raise ValueError("Doppelte Rohdatenzeile")
        row = self.metadata[path][row_index]
        with path.open("rb") as stream:
            blocks = [read_block(stream, row["blocks"][i]) for i in BLOCKS]
        self.rows[key] = decode(row["prefix"]["columns_candidate"], *blocks)
        self.evidence.append({"path": str(path), "row": row_index,
                              "blocks": [{"index": i, **row["blocks"][i],
                                          "sha256": hashlib.sha256(b).hexdigest()}
                                         for i, b in zip(BLOCKS, blocks)]})
        return self.rows[key]


def analyze(path, reader):
    data = path.read_bytes()
    report = json.loads(data.decode("utf-8-sig"))
    cells, excluded = collect_cells(report)
    root = Path(report["source"]).resolve()
    for (filename, row, column), cell in cells.items():
        source = (root / filename).resolve()
        if not source.is_relative_to(root):
            raise ValueError("Quelldatei außerhalb des Standpunkts")
        values = reader.row(source, row)
        if not 0 <= column < len(values):
            raise ValueError("Spalte außerhalb des Rasters")
        cell.update(values[column])
    # Bereits gespeicherte Mittelpunkte sind eine unabhängige Zuordnungsprüfung.
    for window in report["windows"]:
        raw = window["raw"]
        p = raw["original_error"]
        cell = cells[(raw["source_slice"], p["raw_global_row"], p["raw_column"])]
        for field in ("sparse", "run", "nibble"):
            if cell[field] != raw[f"center_{field}_raw"]:
                raise ValueError("Zusatzwert widerspricht gespeichertem Mittelpunkt")
    return {"report": str(path), "report_sha256": hashlib.sha256(data).hexdigest(),
            "source": str(root), "windows": len(report["windows"]),
            "excluded_not_requested_occurrences": excluded,
            "unique_cells": len(cells), "groups": summarize(cells.values()),
            "cells": [{"slice": k[0], "row": k[1], "column": k[2], **v}
                      for k, v in sorted(cells.items())]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=CLI)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/window-attributes.json")
    args = parser.parse_args()
    reader = RowReader(args.cli)
    reports = []
    for group, directory, pattern in (("extremes", "paired-windows", "*-windows.json"),
                                      ("controls", "control-windows", "*-controls.json")):
        paths = sorted((ROOT / "docs" / directory).glob(pattern))
        if len(paths) != 3:
            raise ValueError("Drei Standpunktberichte je Gruppe erforderlich")
        for path in paths:
            report = analyze(path, reader)
            report["selection"] = group
            reports.append(report)
            print(f"Geprüft: {path.name}, {report['unique_cells']} Zellen", flush=True)
    combined = {group: summarize(c for r in reports if r["selection"] == group
                                 for c in r["cells"]) for group in ("extremes", "controls")}
    output = {"method": "Eindeutige angeforderte Rasterzellen je Standpunkt und Auswahl, einschließlich Mittelpunkten. Not_requested ausgeschlossen; missing, invalid und valid getrennt. Zusatzwerte ohne physikalische Bedeutung. Selektive, räumlich abhängige Fenster; keine Gesamtpunktstatistik oder Filterregel.",
              "large_error_threshold_m": LARGE_ERROR_M, "combined": combined,
              "reports": reports, "row_evidence": reader.evidence}
    args.output.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(combined, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
