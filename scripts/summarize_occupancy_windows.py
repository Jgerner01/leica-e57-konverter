"""Zweck: E57-Lückenmuster und lokale Punktabstände vorab ausgewählter Fenster vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
from statistics import median
from summarize_attribute_presence import ROOT, SETUPS

SIZE = 5
CENTER = SIZE // 2
GRID_STEP_M = 0.001
GRID_TOLERANCE_M = 0.000011


def grid_probe(windows):
    points = [p for w in windows for row in w["reference_xyz_m"] for p in row if p is not None]
    if not points:
        return None
    anchor = points[0]
    residuals = [max(abs((p[a]-anchor[a])-round((p[a]-anchor[a])/GRID_STEP_M)*GRID_STEP_M)
                     for a in range(3)) for p in points]
    return {"point_occurrences_including_centers":len(points), "anchor_xyz_m":anchor,
            "step_m":GRID_STEP_M, "tolerance_m":GRID_TOLERANCE_M,
            "within_tolerance":sum(r<=GRID_TOLERANCE_M for r in residuals),
            "maximum_residual_m":max(residuals),
            "windows_with_duplicate_valid_xyz":sum(len(p:=[tuple(p) for row in w["reference_xyz_m"] for p in row if p is not None])!=len(set(p)) for w in windows)}


def metrics(window):
    grid = window["reference_status"]
    xyz = window["reference_xyz_m"]
    if len(grid) != SIZE or any(len(r) != SIZE for r in grid):
        raise ValueError("Falsche Fenstergröße")
    if grid[CENTER][CENTER] != window["sample"]["status"]:
        raise ValueError("Mittelpunkt widersprüchlich")
    if any(s not in ("valid", "missing") for row in grid for s in row):
        raise ValueError("Ungültiger Referenzpunkt: gesonderte Auswertung erforderlich")
    neighbors = [(r,c) for r in range(SIZE) for c in range(SIZE) if (r,c)!=(CENTER,CENTER)]
    patterns = []
    for name, predicate in (("rows",lambda r,c:r%2), ("columns",lambda r,c:c%2),
                            ("checkerboard",lambda r,c:(r+c)%2)):
        errors = [sum((grid[r][c]=="valid") != (predicate(r,c)==phase) for r,c in neighbors)
                  for phase in (0,1)]
        patterns.append({"pattern":name,"mismatches_excluding_center":min(errors)})
    positions = [(r,c) for r,c in neighbors if grid[r][c]=="valid"]
    distances = []
    # Nur Nachbarn; Mittelpunktstatus ist durch Auswahl vorgegeben.
    for r,c in positions:
        distances.append(min((math.dist(xyz[r][c],xyz[rr][cc]) for rr,cc in positions if (r,c)!=(rr,cc)),default=None))
    distances = [d for d in distances if d is not None]
    return {"valid_neighbors":len(positions), "missing_neighbors":len(neighbors)-len(positions),
            "patterns":patterns, "median_nearest_neighbor_m":median(distances) if distances else None,
            "mask":["".join("#" if v=="valid" else "." for v in row) for row in grid]}


def summarize(windows):
    result = {}
    for group in ("missing","control"):
        selected = [w for w in windows if w["group"]==group]
        data = [metrics(w) for w in selected]
        distances = [m["median_nearest_neighbor_m"] for m in data if m["median_nearest_neighbor_m"] is not None]
        result[group] = {"windows":len(data),"valid_neighbor_occurrences":sum(m["valid_neighbors"] for m in data),
            "missing_neighbor_occurrences":sum(m["missing_neighbors"] for m in data),
            "median_valid_neighbors":median(m["valid_neighbors"] for m in data) if data else None,
            "perfect_alternating_windows":sum(any(p["mismatches_excluding_center"]==0 for p in m["patterns"]) for m in data),
            "median_best_alternating_mismatches":median(min(p["mismatches_excluding_center"] for p in m["patterns"]) for m in data) if data else None,
            "median_of_window_nearest_neighbor_m":median(distances) if distances else None}
    return result


def main():
    all_windows, setups = [], []
    for setup in SETUPS:
        before_data=(ROOT/"docs"/f"occupancy-selection-{setup}.json").read_bytes()
        data=(ROOT/"docs"/f"occupancy-windows-{setup}.json").read_bytes()
        before, report=json.loads(before_data),json.loads(data)
        if {k:v for k,v in report.items() if k not in ("windows","occupancy_probe")} != {k:v for k,v in before.items() if k!="windows"}:
            raise ValueError("Auswahlmetadaten geändert")
        if len(before["windows"]) != len(report["windows"]):
            raise ValueError("Fensterzahl geändert")
        for a,b in zip(before["windows"],report["windows"]):
            if a!={k:v for k,v in b.items() if k not in ("reference_status","reference_xyz_m")}:
                raise ValueError("Fensterauswahl geändert")
        setups.append({"setup":setup,"selection_sha256":hashlib.sha256(before_data).hexdigest(),
                       "windows_sha256":hashlib.sha256(data).hexdigest(),
                       "same_slice_pairs":sum(p.get("same_slice",False) for p in report["pairs"]),
                       "max_relative_range_difference":max(p.get("relative_range_difference",0) for p in report["pairs"]),
                       "reference":report["occupancy_probe"],"groups":summarize(report["windows"]),
                       "coordinate_grid_probe":grid_probe(report["windows"]),
                       "window_metrics":[{"pair_index":w["pair_index"],"group":w["group"],**metrics(w)} for w in report["windows"]]})
        all_windows.extend(report["windows"])
    output={"method":"5x5-Fenster; Mittelpunkt bei allen Häufigkeiten, Periodenproben und Abständen ausgeschlossen. Periodenprobe ausschließlich jede zweite Zeile/Spalte oder Schachbrett, jeweils beide Phasen. Abstand nur innerhalb Fenster zwischen vorhandenen Nachbarn, daher durch Fensterrand begrenzt. Keine globale Punktdichte oder allgemeine Periodizitätsaussage.",
            "setups":setups,"combined":summarize(all_windows)}
    (ROOT/"docs/occupancy-summary.json").write_text(json.dumps(output,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(output["combined"],indent=2))


if __name__ == "__main__":
    main()
