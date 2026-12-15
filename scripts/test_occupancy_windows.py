"""Zweck: Vorabauswahl und E57-Musterdiagnose an synthetischen Fenstern prüfen.
Hardware: Keine. Autor: Codex für Johann Gerner.
"""
import unittest
import hashlib
import json
from copy import deepcopy
from select_occupancy_windows import select
from summarize_occupancy_windows import metrics, paired_metrics, verify_selection, grid_probe


class OccupancyTests(unittest.TestCase):
    def window(self, group, pair_index=0):
        status = "valid" if group == "control" else "missing"
        grid = [["valid"]*5 for _ in range(5)]
        grid[2][2] = status
        return {"pair_index":pair_index, "group":group, "sample":{"status":status},
                "reference_status":grid,
                "reference_xyz_m":[[[float(r),float(c),1.0] if grid[r][c]=="valid" else None
                                    for c in range(5)] for r in range(5)]}

    def sample(self,row,status,column=20,distance=2.0):
        return {"nibble":4,"raw_row":row,"raw_column":column,"status":status,
                "raw_range_m":distance,"slice":"test.scan",
                "context":{"direction_elevation_deg":-50,"ranges_m":[[distance]*5 for _ in range(5)]}}

    def test_selection_requires_same_column_and_range_without_reuse(self):
        rows=[self.sample(10,"missing"),self.sample(100,"missing"),self.sample(200,"valid"),
              self.sample(300,"valid",column=21),self.sample(400,"valid",distance=3.0)]
        result=select(rows)
        self.assertEqual(len(result["pairs"]),2)
        self.assertEqual(sum(p["control"] is not None for p in result["pairs"]),1)

    def test_checkerboard_and_center_exclusion(self):
        grid=[["valid" if (r+c)%2==0 else "missing" for c in range(5)] for r in range(5)]
        grid[2][2]="missing"
        window={"sample":{"status":"missing"},"reference_status":grid,
                "reference_xyz_m":[[[float(r),float(c),0.0] if grid[r][c]=="valid" else None for c in range(5)] for r in range(5)]}
        result=metrics(window)
        self.assertEqual(result["valid_neighbors"],12)
        self.assertEqual(result["patterns"][2]["mismatches_excluding_center"],0)
        self.assertGreater(result["median_nearest_neighbor_m"],0)

    def test_pair_comparison_excludes_selected_center(self):
        missing, control = self.window("missing"), self.window("control")
        self.assertEqual(paired_metrics([missing, control])["equal_valid_neighbors"], 1)
        missing["reference_status"][0][0] = "missing"
        missing["reference_xyz_m"][0][0] = None
        result = paired_metrics([missing, control, self.window("missing", 1)])
        self.assertEqual(result["control_has_more_valid_neighbors"], 1)
        self.assertEqual(result["sum_valid_neighbor_difference_control_minus_missing"], 1)
        self.assertEqual(result["unmatched_missing"], 1)

    def test_rejects_duplicate_and_unmatched_controls(self):
        for windows in ([self.window("control")], [self.window("missing")]*2):
            with self.assertRaises(ValueError):
                paired_metrics(windows)

    def test_rejects_inconsistent_coordinates(self):
        for value in (None, [1.0, 2.0], [1.0, float("nan"), 2.0]):
            window = self.window("control")
            window["reference_xyz_m"][0][0] = value
            with self.assertRaises(ValueError):
                metrics(window)
        window = self.window("missing")
        window["reference_xyz_m"][2][2] = [1.0, 2.0, 3.0]
        with self.assertRaises(ValueError):
            metrics(window)

    def test_selection_provenance_and_pair_membership(self):
        context = {"source":"raw", "reference":"ref",
                   "samples":[self.sample(10,"missing"), self.sample(100,"valid")]}
        data = json.dumps(context).encode()
        result = select(context["samples"])
        selection = {"source":"raw", "reference":"ref", **result,
                     "input_sha256":hashlib.sha256(data).hexdigest(),
                     "windows":[{"pair_index":i,"group":group,"sample":pair[group]}
                                for i,pair in enumerate(result["pairs"])
                                for group in ("missing","control")]}
        verify_selection(selection, data)
        changed = deepcopy(selection)
        changed["windows"][0]["sample"]["raw_row"] += 1
        with self.assertRaises(ValueError):
            verify_selection(changed, data)
        with self.assertRaises(ValueError):
            verify_selection(selection, data+b" ")

    def test_coordinate_grid_detects_off_grid_point(self):
        window = self.window("control")
        self.assertEqual(grid_probe([window])["within_tolerance"], 25)
        window["reference_xyz_m"][4][4][0] += 0.0005
        self.assertEqual(grid_probe([window])["within_tolerance"], 24)

    def test_empty_selection(self):
        self.assertEqual(select([])["pairs"], [])
        self.assertEqual(paired_metrics([])["complete_pairs"], 0)


if __name__=="__main__":
    unittest.main()
