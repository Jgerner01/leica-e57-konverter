"""Zweck: Vorabauswahl und E57-Musterdiagnose an synthetischen Fenstern prüfen.
Hardware: Keine. Autor: Codex für Johann Gerner.
"""
import unittest
from select_occupancy_windows import select
from summarize_occupancy_windows import metrics


class OccupancyTests(unittest.TestCase):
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


if __name__=="__main__":
    unittest.main()
