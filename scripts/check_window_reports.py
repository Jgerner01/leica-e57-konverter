"""Zweck: Gespeicherte Fensteridentitäten und Mittelpunktwerte reproduzierbar prüfen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SETUPS = ("001", "005", "009")
WINDOW_SIZE = 5
CENTER = WINDOW_SIZE // 2
EXPECTED_WINDOWS = 20
DISTANCE_TOLERANCE_M = 1e-8
LARGE_ERROR_M = 0.01
IDENTITY_FIELDS = ("hemisphere", "slice_index", "raw_global_row", "raw_column")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def paired_edges(raw, reference):
    """Positive endliche Paare verbinden; Mittelpunkt einbeziehen, Kanten einmal zählen."""
    positions = {
        (row, column)
        for row in range(WINDOW_SIZE)
        for column in range(WINDOW_SIZE)
        if all(type(value) in (int, float) and math.isfinite(value) and value > 0.0
               for value in (raw[row][column], reference[row][column]))
    }
    for row, column in sorted(positions):
        for neighbor in ((row + 1, column), (row, column + 1)):
            if neighbor in positions:
                yield (row, column), neighbor


def count_paired_edges(raw, reference):
    return sum(1 for _ in paired_edges(raw, reference))


def total_variations(raw, reference):
    """Beide Variationen über dieselben Kanten; kurze Rohwerte als Float32 lesen."""
    totals = [0.0, 0.0]
    for (row, column), (other_row, other_column) in paired_edges(raw, reference):
        for index, grid in enumerate((raw, reference)):
            values = (grid[row][column], grid[other_row][other_column])
            if index == 0:
                values = tuple(struct.unpack("<f", struct.pack("<f", value))[0]
                               for value in values)
            totals[index] += abs(values[0] - values[1])
    return totals


def check_report(report, selection, point_key):
    for field in ("source", "reference", "reference_records_read"):
        require(report[field] == selection[field], f"Abweichende Herkunft: {field}")
    points = selection["residual_diagnostics"][point_key]
    windows = report["windows"]
    require(len(windows) == len(points) == EXPECTED_WINDOWS, "Unerwartete Fensterzahl")
    identities = set()
    point_map = {tuple(point[key] for key in IDENTITY_FIELDS): point for point in points}
    require(len(point_map) == len(points), "Doppelte Auswahlidentität")
    max_residual = 0.0
    neighbor_counts = {"valid": 0, "missing": 0, "not_requested": 0}
    max_neighbor_residual = 0.0
    max_rms_residual = 0.0
    max_variation_residual = 0.0
    for window in windows:
        raw = window["raw"]
        original = raw["original_error"]
        identity = tuple(original[key] for key in IDENTITY_FIELDS)
        require(identity in point_map, "Rasteridentität abweichend")
        point = point_map[identity]
        require(identity not in identities, "Doppelter Mittelpunkt")
        identities.add(identity)
        for field in ("reference_xyz_m", "predicted_xyz_m"):
            for coordinates in (original[field], point[field]):
                require(isinstance(coordinates, list) and len(coordinates) == 3,
                        "Ungültiges XYZ-Tripel")
                require(all(type(value) in (int, float) and math.isfinite(value)
                            for value in coordinates), "Ungültiger XYZ-Messwert")
            require(all(math.isfinite(a - b) and abs(a - b) <= DISTANCE_TOLERANCE_M
                        for a, b in zip(original[field], point[field])), "Auswahlkoordinaten abweichend")
        for field in ("reference_ranges_m", "reference_status", "signed_range_errors_m"):
            grid = window[field]
            require(len(grid) == WINDOW_SIZE and all(len(row) == WINDOW_SIZE for row in grid),
                    f"Ungültige Rastergröße: {field}")
        grid = raw["ranges_m"]
        require(len(grid) == WINDOW_SIZE and all(len(row) == WINDOW_SIZE for row in grid),
                "Ungültige Rohdatenrastergröße")
        require(window["reference_status"][CENTER][CENTER] == "valid", "Mittelpunkt nicht gültig")
        neighbor_errors = []
        for row in range(WINDOW_SIZE):
            for column in range(WINDOW_SIZE):
                if (row, column) == (CENTER, CENTER):
                    continue
                status = window["reference_status"][row][column]
                require(status in neighbor_counts, "Ungeprüfter Nachbarstatus")
                neighbor_counts[status] += 1
                raw_value = grid[row][column]
                reference_value = window["reference_ranges_m"][row][column]
                error = window["signed_range_errors_m"][row][column]
                if status != "valid":
                    require(reference_value is None and error is None,
                            "Fehlender Nachbar enthält Referenzwerte")
                    require((raw_value is None) == (status == "not_requested"),
                            "Rohwert und Anforderungsstatus widersprüchlich")
                    continue
                require(all(isinstance(value, (int, float)) and not isinstance(value, bool)
                            and math.isfinite(value) for value in (raw_value, reference_value, error)),
                        "Gültiger Nachbar ohne endliche Messwerte")
                raw_value = struct.unpack("<f", struct.pack("<f", raw_value))[0]
                residual = abs(raw_value - reference_value - error)
                require(residual <= DISTANCE_TOLERANCE_M,
                        f"Nachbarfehler abweichend: {identity}, {row}, {column}")
                max_neighbor_residual = max(max_neighbor_residual, residual)
                neighbor_errors.append(error)
        # Die JSON-Raster enthalten kurze Float32-Dezimaldarstellungen.
        center_values = (
            grid[CENTER][CENTER], raw["center_range_m"], raw["reference_range_m"],
            raw["signed_center_error_m"], point["signed_range_error_m"],
            window["reference_ranges_m"][CENTER][CENTER],
            window["signed_range_errors_m"][CENTER][CENTER],
        )
        require(all(type(value) in (int, float) and math.isfinite(value)
                    for value in center_values),
                f"Ungültiger Mittelpunktmesswert: {identity}")
        raw_center = struct.unpack("<f", struct.pack("<f", grid[CENTER][CENTER]))[0]
        reference_center = math.sqrt(sum(value * value for value in point["reference_xyz_m"]))
        expected_error = raw_center - reference_center
        pairs = (
            (raw_center, raw["center_range_m"]),
            (reference_center, raw["reference_range_m"]),
            (reference_center, window["reference_ranges_m"][CENTER][CENTER]),
            (expected_error, raw["signed_center_error_m"]),
            (expected_error, point["signed_range_error_m"]),
            (expected_error, window["signed_range_errors_m"][CENTER][CENTER]),
        )
        for expected, actual in pairs:
            residual = abs(expected - actual)
            require(math.isfinite(residual) and residual <= DISTANCE_TOLERANCE_M,
                    f"Mittelpunktwert abweichend: {identity}")
            max_residual = max(max_residual, residual)
        # Zähler aus geprüften Einzelwerten bilden; Mittelpunkt ausschließen.
        center_error = window["signed_range_errors_m"][CENTER][CENTER]
        large_errors = [error for error in neighbor_errors if abs(error) >= LARGE_ERROR_M]
        expected_counts = {
            "paired_neighbors": len(neighbor_errors),
            "neighbors_at_least_10mm": len(large_errors),
            "large_neighbors_same_sign_as_center": sum(
                error * center_error > 0.0 for error in large_errors),
        }
        for field, expected in expected_counts.items():
            actual = window["statistics"][field]
            require(type(actual) is int and actual == expected,
                    f"Fensterstatistik abweichend: {identity}, {field}")
        # RMS nur über gültige Nachbarn bilden, ohne Mittelpunkt oder Fehlstellen.
        actual_rms = window["statistics"]["neighbor_error_rms_m"]
        if neighbor_errors:
            expected_rms = math.sqrt(sum(error * error for error in neighbor_errors)
                                     / len(neighbor_errors))
            require(type(actual_rms) in (int, float) and math.isfinite(actual_rms)
                    and actual_rms >= 0.0
                    and abs(actual_rms - expected_rms) <= DISTANCE_TOLERANCE_M,
                    f"Nachbar-RMS abweichend: {identity}")
            max_rms_residual = max(max_rms_residual, abs(actual_rms - expected_rms))
        else:
            require(actual_rms is None, f"Nachbar-RMS ohne gültige Nachbarn: {identity}")
        expected_edges = count_paired_edges(grid, window["reference_ranges_m"])
        actual_edges = window["statistics"]["paired_edges"]
        require(type(actual_edges) is int and actual_edges == expected_edges,
                f"Kantenzähler abweichend: {identity}")
        for field, expected in zip(
                ("raw_total_variation_m", "reference_total_variation_m"),
                total_variations(grid, window["reference_ranges_m"])):
            actual = window["statistics"][field]
            require(type(actual) in (int, float) and math.isfinite(actual)
                    and actual >= 0.0 and abs(actual - expected) <= DISTANCE_TOLERANCE_M,
                    f"Variationssumme abweichend: {identity}, {field}")
            max_variation_residual = max(max_variation_residual, abs(actual - expected))
    return {"windows": len(windows), "maximum_residual_m": max_residual,
            "neighbor_occurrences": neighbor_counts,
            "maximum_neighbor_residual_m": max_neighbor_residual,
            "maximum_rms_residual_m": max_rms_residual,
            "maximum_variation_residual_m": max_variation_residual}


def main():
    results = []
    for setup in SETUPS:
        stem = f"transfer-setup-{setup}"
        for group, folder, suffix, selection_folder, point_key in (
            ("extrem", "paired-windows", "windows", "range-analysis", "largest_range_errors"),
            ("kontrolle", "control-windows", "controls", "control-analysis", "control_points"),
        ):
            paths = [ROOT / "docs" / folder / f"{stem}-{suffix}.json",
                     ROOT / "docs" / selection_folder / f"{stem}.json"]
            contents = [path.read_bytes() for path in paths]
            result = check_report(*(json.loads(data) for data in contents), point_key)
            result.update(setup=setup, group=group, inputs=[
                {"path": path.relative_to(ROOT).as_posix(), "sha256": hashlib.sha256(data).hexdigest()}
                for path, data in zip(paths, contents)])
            results.append(result)
    print(json.dumps({"results": results, "geometry_verified": False}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
