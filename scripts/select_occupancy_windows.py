"""Zweck: Ruhige niedrige Fehlstellen und passende Kontrollen vor E57-Lesung festlegen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
from summarize_attribute_presence import ROOT, SETUPS
from summarize_attribute_context import metrics

LIMIT = 20
MIN_ELEVATION = -60
MAX_ELEVATION = -45
MAX_RELATIVE_RANGE = 0.2


def eligible(sample):
    if sample["nibble"] != 4 or "context" not in sample:
        return False
    m = metrics(sample)
    return (MIN_ELEVATION <= sample["context"]["direction_elevation_deg"] < MAX_ELEVATION
            and m["positive_neighbors"] == 24 and not m["large_neighbor_jump"])


def select(samples):
    candidates = sorted((s for s in samples if eligible(s) and s["status"] == "missing"),
                        key=lambda s:(s["raw_row"], s["raw_column"]))
    controls = [s for s in samples if eligible(s) and s["status"] == "valid"]
    count = min(LIMIT, len(candidates))
    chosen = [candidates[(2*i+1)*len(candidates)//(2*count)] for i in range(count)]
    used = set()
    pairs = []
    for missing in chosen:
        options = []
        for control in controls:
            key = (control["raw_row"], control["raw_column"])
            relative = abs(control["raw_range_m"] / missing["raw_range_m"] - 1)
            if key in used or control["raw_column"] != missing["raw_column"] or relative > MAX_RELATIVE_RANGE:
                continue
            options.append((control["slice"] != missing["slice"], relative,
                            abs(control["raw_row"]-missing["raw_row"]), key, control))
        if options:
            same_slice, relative, _, key, control = min(options, key=lambda o:o[:4])
            used.add(key)
            pairs.append({"missing":missing, "control":control,
                          "same_slice":not same_slice, "relative_range_difference":relative})
        else:
            pairs.append({"missing":missing, "control":None})
    return {"eligible_missing":len(candidates), "eligible_controls":len(controls), "pairs":pairs}


def main():
    for setup in SETUPS:
        data = (ROOT / "docs" / f"attribute-context-{setup}.json").read_bytes()
        report = json.loads(data)
        selection = select(report["samples"])
        windows = []
        for i,pair in enumerate(selection["pairs"]):
            for group in ("missing", "control"):
                if pair[group] is not None:
                    windows.append({"pair_index":i, "group":group, "sample":pair[group]})
        output = {"source":report["source"], "reference":report["reference"],
                  "input_sha256":hashlib.sha256(data).hexdigest(),
                  "method":"Nibble 4; Elevation [-60,-45); 24 positive Roh-Nachbarn, kein Sprung >=0,1 m. Bis 20 Fehlstellen über sortierte Rasterpositionen verteilt. Kontrolle: gleiche Rohspalte, <=20% Distanzabweichung, keine Wiederverwendung; gleicher Slice bevorzugt, dann kleinste relative Entfernung, Zeilenabstand, Rasterindex. Keine Kenntnis der E57-Nachbaranwesenheit.",
                  **selection, "windows":windows}
        path = ROOT / "docs" / f"occupancy-selection-{setup}.json"
        with path.open("x",encoding="utf-8") as stream:
            json.dump(output,stream,ensure_ascii=False,indent=2)
        print(setup, "Paare",len(selection["pairs"]),"Kontrollen",sum(p["control"] is not None for p in selection["pairs"]))


if __name__ == "__main__":
    main()
