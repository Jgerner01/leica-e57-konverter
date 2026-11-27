"""Zweck: Räumliche Zusatzwertstichprobe getrennt nach Standpunkt und Hemisphäre auswerten.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
"""
import hashlib
import json
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SETUPS = ("001", "005", "009")
STATUSES = ("valid", "missing", "invalid")


def summarize(samples):
    counts = defaultdict(Counter)
    joint = defaultdict(Counter)
    for sample in samples:
        status = sample["status"]
        if status not in STATUSES:
            raise ValueError("Unbekannter E57-Status")
        counts[sample["nibble"]][status] += 1
        key = (sample["nibble"], sample["mask"], sample["run"])
        joint[key][status] += 1
    return {"nibbles": [{"nibble": n, **{s: c[s] for s in STATUSES}}
                        for n, c in sorted(counts.items())],
            "joint": [{"nibble": n, "mask": m, "run": r,
                       **{s: c[s] for s in STATUSES}}
                      for (n, m, r), c in sorted(joint.items())]}


def main():
    results = []
    all_samples = []
    for setup in SETUPS:
        path = ROOT / "docs" / f"attribute-presence-{setup}.json"
        data = path.read_bytes()
        report = json.loads(data)
        samples = report["samples"]
        keys = {(s["raw_row"], s["raw_column"]) for s in samples}
        if len(keys) != len(samples) or len(samples) != report["sample_count"]:
            raise ValueError("Doppelte oder fehlende Stichproben")
        hemispheres = {"first": [], "second": []}
        for sample in samples:
            name = "first" if sample["e57_column"] == sample["raw_row"] else "second"
            hemispheres[name].append(sample)
        results.append({"setup": setup, "report_sha256": hashlib.sha256(data).hexdigest(),
                        "reference_records_read": report["reference_records_read"],
                        "sample_count": len(samples), **summarize(samples),
                        "hemispheres": {name: summarize(group) for name, group in hemispheres.items()}})
        all_samples.extend(samples)
    output = {"method": "Feste räumliche Stichprobe; keine Auswahl anhand von Zusatzwerten, E57-Anwesenheit oder Fehlern. Keine Rohdistanzprüfung, daher keine Aussage über Entfernung oder fehlende Echos. Kein Nachweis einer allgemeinen Filterregel.",
              "setups": results, "sample_count": len(all_samples),
              "reference_records_read": sum(r["reference_records_read"] for r in results),
              "combined": summarize(all_samples)}
    (ROOT / "docs/attribute-presence-summary.json").write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in output.items() if k != "setups"}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
