"""Zweck: Verfälschte Nachbarwerte in Fensterberichten erkennen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
"""
import copy
import json
import unittest

from check_window_reports import ROOT, CENTER, WINDOW_SIZE, check_report, count_paired_edges, total_variations

ERROR_SHIFT_M = 0.001


class NeighborReportTests(unittest.TestCase):
    def setUp(self):
        self.report = json.loads((ROOT / "docs/paired-windows/transfer-setup-001-windows.json").read_bytes())
        self.selection = json.loads((ROOT / "docs/range-analysis/transfer-setup-001.json").read_bytes())

    def check(self, report):
        return check_report(report, self.selection, "largest_range_errors")

    def test_existing_neighbors(self):
        result = self.check(self.report)
        self.assertGreater(result["neighbor_occurrences"]["valid"], 0)

    def test_mismatched_provenance(self):
        # Herkunftsfelder beider Quellen einzeln verfälschen, Messwerte erhalten.
        for source in ("window", "selection"):
            for field in ("source", "reference", "reference_records_read"):
                with self.subTest(source=source, field=field):
                    report = copy.deepcopy(self.report)
                    selection = copy.deepcopy(self.selection)
                    target = report if source == "window" else selection
                    target[field] = (target[field] + 1 if field == "reference_records_read"
                                     else target[field] + ".vertauscht")
                    with self.assertRaisesRegex(ValueError, f"Abweichende Herkunft: {field}"):
                        check_report(report, selection, "largest_range_errors")

    def test_swapped_setup_selection(self):
        selection = json.loads(
            (ROOT / "docs/range-analysis/transfer-setup-005.json").read_bytes())
        with self.assertRaisesRegex(ValueError, "Abweichende Herkunft"):
            check_report(self.report, selection, "largest_range_errors")

    def test_corrupted_neighbors(self):
        # Nur Speicherkopien ändern; Mittelpunkte bleiben unberührt.
        for status, field, value in (
            ("valid", "signed_range_errors_m", ERROR_SHIFT_M),
            ("missing", "reference_ranges_m", ERROR_SHIFT_M),
            ("not_requested", "reference_status", "missing"),
            ("valid", "reference_ranges_m", float("nan")),
        ):
            with self.subTest(status=status, field=field):
                report = copy.deepcopy(self.report)
                window, row, column = next(
                    (window, row, column)
                    for window in report["windows"]
                    for row, values in enumerate(window["reference_status"])
                    for column, current in enumerate(values)
                    if current == status and (row, column) != (CENTER, CENTER)
                )
                if field == "signed_range_errors_m":
                    window[field][row][column] += value
                else:
                    window[field][row][column] = value
                with self.assertRaises(ValueError):
                    self.check(report)

    def test_corrupted_statistics(self):
        for field in ("paired_neighbors", "neighbors_at_least_10mm",
                      "large_neighbors_same_sign_as_center"):
            for replacement in (None, True, "1"):
                with self.subTest(field=field, replacement=replacement):
                    report = copy.deepcopy(self.report)
                    statistics = report["windows"][0]["statistics"]
                    statistics[field] = (statistics[field] + 1
                                         if replacement is None else replacement)
                    with self.assertRaisesRegex(ValueError, "Fensterstatistik"):
                        self.check(report)

    def test_invalid_center_measurements(self):
        # Ungültige JSON-Messwerte vor jeder Mittelpunktberechnung abweisen.
        for field in ("ranges_m", "center_range_m", "reference_range_m",
                      "signed_center_error_m", "reference_ranges_m",
                      "signed_range_errors_m", "signed_range_error_m"):
            for value in (None, True, "0", float("nan"), float("inf")):
                with self.subTest(field=field, value=value):
                    report = copy.deepcopy(self.report)
                    selection = copy.deepcopy(self.selection)
                    window = report["windows"][0]
                    if field == "signed_range_error_m":
                        selection["residual_diagnostics"]["largest_range_errors"][0][field] = value
                    elif field in ("reference_ranges_m", "signed_range_errors_m"):
                        window[field][CENTER][CENTER] = value
                    elif field == "ranges_m":
                        window["raw"][field][CENTER][CENTER] = value
                    else:
                        window["raw"][field] = value
                    with self.assertRaisesRegex(ValueError, "Ungültiger Mittelpunktmesswert"):
                        check_report(report, selection, "largest_range_errors")

    def test_invalid_xyz_inputs(self):
        # Beide Quellen getrennt prüfen; Originaldateien bleiben unverändert.
        malformed = (None, "123", [], [0.0, 0.0])
        invalid_values = (None, True, "0", float("nan"), float("inf"))
        for source in ("window", "selection"):
            for field in ("reference_xyz_m", "predicted_xyz_m"):
                for replacement in (*malformed, *([value, 0.0, 0.0]
                                                for value in invalid_values)):
                    with self.subTest(source=source, field=field, replacement=replacement):
                        report = copy.deepcopy(self.report)
                        selection = copy.deepcopy(self.selection)
                        target = (report["windows"][0]["raw"]["original_error"]
                                  if source == "window" else
                                  selection["residual_diagnostics"]["largest_range_errors"][0])
                        target[field] = replacement
                        with self.assertRaisesRegex(ValueError, "Ungültige[r,s] XYZ"):
                            check_report(report, selection, "largest_range_errors")

    def test_corrupted_rms(self):
        original = self.report["windows"][0]["statistics"]["neighbor_error_rms_m"]
        for value in (original + ERROR_SHIFT_M, -original, None, True, "0", float("nan"), float("inf")):
            with self.subTest(value=value):
                report = copy.deepcopy(self.report)
                report["windows"][0]["statistics"]["neighbor_error_rms_m"] = value
                with self.assertRaisesRegex(ValueError, "Nachbar-RMS"):
                    self.check(report)

    def test_corrupted_edges(self):
        original = self.report["windows"][0]["statistics"]["paired_edges"]
        for value in (original + 1, True, "0", None):
            with self.subTest(value=value):
                report = copy.deepcopy(self.report)
                report["windows"][0]["statistics"]["paired_edges"] = value
                with self.assertRaisesRegex(ValueError, "Kantenzähler"):
                    self.check(report)

    def test_edge_topology(self):
        raw = [[1.0] * WINDOW_SIZE for _ in range(WINDOW_SIZE)]
        reference = copy.deepcopy(raw)
        full_edges = 2 * WINDOW_SIZE * (WINDOW_SIZE - 1)
        self.assertEqual(count_paired_edges(raw, reference), full_edges)
        # Eine innere Fehlstelle entfernt vier Kanten, eine Ecke nur zwei.
        for value in (None, 0.0, -1.0, float("nan"), float("inf"), True):
            for grid in (raw, reference):
                grid[CENTER][CENTER] = value
                self.assertEqual(count_paired_edges(raw, reference), full_edges - 4)
                grid[CENTER][CENTER] = 1.0
        reference[0][0] = None
        self.assertEqual(count_paired_edges(raw, reference), full_edges - 2)
        self.assertEqual(count_paired_edges(raw, [[None] * WINDOW_SIZE
                                               for _ in range(WINDOW_SIZE)]), 0)

    def test_corrupted_variations(self):
        for field in ("raw_total_variation_m", "reference_total_variation_m"):
            original = self.report["windows"][0]["statistics"][field]
            for value in (original + ERROR_SHIFT_M, -1.0, None, True, "0", float("nan"), float("inf")):
                with self.subTest(field=field, value=value):
                    report = copy.deepcopy(self.report)
                    report["windows"][0]["statistics"][field] = value
                    with self.assertRaisesRegex(ValueError, "Variationssumme"):
                        self.check(report)

    def test_variation_topology(self):
        # Eine zentrale Stufe hat vier Kanten; Fehlstellen sperren beide Summen.
        raw = [[1.0] * WINDOW_SIZE for _ in range(WINDOW_SIZE)]
        reference = copy.deepcopy(raw)
        raw[CENTER][CENTER] = 2.0
        reference[CENTER][CENTER] = 3.0
        self.assertEqual(total_variations(raw, reference), [4.0, 8.0])
        reference[CENTER][CENTER] = None
        self.assertEqual(total_variations(raw, reference), [0.0, 0.0])
        self.assertEqual(total_variations(raw, [[None] * WINDOW_SIZE
                                              for _ in range(WINDOW_SIZE)]), [0.0, 0.0])

    def test_rms_without_neighbors(self):
        # Einen isolierten Mittelpunkt nachbilden; Auswahl und Mittelpunkt erhalten.
        window = self.report["windows"][0]
        for row, values in enumerate(window["reference_status"]):
            for column, status in enumerate(values):
                if (row, column) != (CENTER, CENTER) and status == "valid":
                    window["reference_status"][row][column] = "missing"
                    window["reference_ranges_m"][row][column] = None
                    window["signed_range_errors_m"][row][column] = None
        for field in ("paired_neighbors", "neighbors_at_least_10mm",
                      "large_neighbors_same_sign_as_center"):
            window["statistics"][field] = 0
        window["statistics"]["neighbor_error_rms_m"] = None
        window["statistics"]["paired_edges"] = 0
        window["statistics"]["raw_total_variation_m"] = 0.0
        window["statistics"]["reference_total_variation_m"] = 0.0
        self.check(self.report)
        window["statistics"]["neighbor_error_rms_m"] = 0.0
        with self.assertRaisesRegex(ValueError, "Nachbar-RMS"):
            self.check(self.report)


class ControlIdentityTests(unittest.TestCase):
    def setUp(self):
        self.report = json.loads((ROOT / "docs/control-windows/transfer-setup-001-controls.json").read_bytes())
        self.selection = json.loads((ROOT / "docs/control-analysis/transfer-setup-001.json").read_bytes())

    def check(self, report, selection):
        return check_report(report, selection, "control_points")

    def test_independent_order_preserves_result(self):
        expected = self.check(self.report, self.selection)
        # Beide Listen unabhängig permutieren; keine Zuordnung über Listenplätze.
        report = copy.deepcopy(self.report)
        selection = copy.deepcopy(self.selection)
        report["windows"].reverse()
        self.assertEqual(self.check(report, selection), expected)
        points = selection["residual_diagnostics"]["control_points"]
        points.append(points.pop(0))
        self.assertEqual(self.check(self.report, selection), expected)
        self.assertEqual(self.check(report, selection), expected)

    def test_duplicate_and_foreign_identities_rejected(self):
        for case, message in (("window", "Doppelter Mittelpunkt"),
                              ("selection", "Doppelte Auswahlidentität"),
                              ("foreign", "Rasteridentität abweichend")):
            with self.subTest(case=case):
                report = copy.deepcopy(self.report)
                selection = copy.deepcopy(self.selection)
                windows = report["windows"]
                points = selection["residual_diagnostics"]["control_points"]
                if case == "window":
                    windows[-1] = copy.deepcopy(windows[0])
                elif case == "selection":
                    points[-1] = copy.deepcopy(points[0])
                else:
                    # Eine garantiert nicht ausgewählte Zeile erzeugen.
                    windows[0]["raw"]["original_error"]["raw_global_row"] = (
                        max(point["raw_global_row"] for point in points) + 1)
                with self.assertRaisesRegex(ValueError, message):
                    self.check(report, selection)


if __name__ == "__main__":
    unittest.main()
