"""Zweck: E57-Lückenmuster und lokale Punktabstände vorab ausgewählter Fenster vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
import math
from statistics import median
from summarize_attribute_presence import ROOT, SETUPS
from select_occupancy_windows import select

SIZE = 5
CENTER = SIZE // 2
GRID_STEP_M = 0.001
GRID_TOLERANCE_M = 0.000011
GROUP_STATUS = {"missing": "missing", "control": "valid"}


def verify_selection(selection, context_data):
    """Auswahl aus Originalkontext reproduzieren, ohne Berichte zu überschreiben."""
    if hashlib.sha256(context_data).hexdigest() != selection["input_sha256"]:
        raise ValueError("Kontext-Prüfsumme widersprüchlich")
    context = json.loads(context_data)
    if any(selection[key] != context[key] for key in ("source", "reference")):
        raise ValueError("Auswahlquelle widersprüchlich")
    expected = select(context["samples"])
    if any(selection[key] != value for key, value in expected.items()):
        raise ValueError("Vorabauswahl nicht reproduzierbar")
    windows = [{"pair_index":i, "group":group, "sample":pair[group]}
               for i, pair in enumerate(expected["pairs"])
               for group in GROUP_STATUS if pair[group] is not None]
    if selection["windows"] != windows:
        raise ValueError("Fenster stimmen nicht mit Paaren überein")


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
    if len(xyz) != SIZE or any(len(r) != SIZE for r in xyz):
        raise ValueError("Falsche XYZ-Fenstergröße")
    if grid[CENTER][CENTER] != window["sample"]["status"]:
        raise ValueError("Mittelpunkt widersprüchlich")
    if any(s not in ("valid", "missing") for row in grid for s in row):
        raise ValueError("Ungültiger Referenzpunkt: gesonderte Auswertung erforderlich")
    for r in range(SIZE):
        for c in range(SIZE):
            point = xyz[r][c]
            if grid[r][c] == "missing":
                if point is not None:
                    raise ValueError("Fehlende Referenzposition enthält XYZ")
            elif (not isinstance(point, list) or len(point) != 3
                  or any(isinstance(v, bool) or not isinstance(v, (int, float))
                         or not math.isfinite(v) for v in point)):
                raise ValueError("Vorhandene Referenzposition ohne endliches XYZ")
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


def paired_metrics(windows):
    """Kontrolle minus Fehlstellenfenster; Mittelpunkte bleiben ausgeschlossen."""
    pairs = {}
    for window in windows:
        group = window["group"]
        if group not in GROUP_STATUS or window["sample"]["status"] != GROUP_STATUS[group]:
            raise ValueError("Fenstergruppe und Mittelpunktstatus widersprüchlich")
        pair = pairs.setdefault(window["pair_index"], {})
        if group in pair:
            raise ValueError("Doppelte Fenstergruppe im Paar")
        pair[group] = metrics(window)
    differences = []
    for pair in pairs.values():
        if "missing" not in pair:
            raise ValueError("Kontrolle ohne Fehlstellenfenster")
        if "control" in pair:
            differences.append(pair["control"]["valid_neighbors"] - pair["missing"]["valid_neighbors"])
    return {"complete_pairs":len(differences), "unmatched_missing":len(pairs)-len(differences),
            "control_has_more_valid_neighbors":sum(d > 0 for d in differences),
            "equal_valid_neighbors":sum(d == 0 for d in differences),
            "control_has_fewer_valid_neighbors":sum(d < 0 for d in differences),
            "median_valid_neighbor_difference_control_minus_missing":median(differences) if differences else None,
            "sum_valid_neighbor_difference_control_minus_missing":sum(differences)}


def main():
    all_windows, setups, all_pair_windows = [], [], []
    for setup in SETUPS:
        before_data=(ROOT/"docs"/f"occupancy-selection-{setup}.json").read_bytes()
        data=(ROOT/"docs"/f"occupancy-windows-{setup}.json").read_bytes()
        before, report=json.loads(before_data),json.loads(data)
        verify_selection(before, (ROOT/"docs"/f"attribute-context-{setup}.json").read_bytes())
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
                       "paired_comparison":paired_metrics(report["windows"]),
                       "coordinate_grid_probe":grid_probe(report["windows"]),
                       "window_metrics":[{"pair_index":w["pair_index"],"group":w["group"],**metrics(w)} for w in report["windows"]]})
        all_windows.extend(report["windows"])
        # Paarindizes sind nur innerhalb eines Standpunkts eindeutig.
        all_pair_windows.extend({**w, "pair_index":(setup,w["pair_index"])} for w in report["windows"])
    output={"method":"5x5-Fenster; Mittelpunkt bei allen Häufigkeiten, Periodenproben und Abständen ausgeschlossen. Periodenprobe ausschließlich jede zweite Zeile/Spalte oder Schachbrett, jeweils beide Phasen. Abstand nur innerhalb Fenster zwischen vorhandenen Nachbarn, daher durch Fensterrand begrenzt. Keine globale Punktdichte oder allgemeine Periodizitätsaussage.",
            "setups":setups,"combined":summarize(all_windows),
            "paired_comparison":paired_metrics(all_pair_windows)}
    (ROOT/"docs/occupancy-summary.json").write_text(json.dumps(output,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(output["combined"],indent=2))


if __name__ == "__main__":
    main()
