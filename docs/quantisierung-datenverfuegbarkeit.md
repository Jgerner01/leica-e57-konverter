<!-- Zweck: Datenlücke vor der unabhängigen Quantisierungsprüfung belegen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner. -->
# Datenverfügbarkeit für die Quantisierungsprüfung

Stand: 03.12.2026. Nur Prüfung vorhandener Berichte, keine Quantisierungsmessung.

Der vorhandene Prüfer `python scripts/check_window_reports.py` bestätigt sechs
Fensterberichte mit 120 Mittelpunkten und 2.880 Nachbarvorkommen. Maximale
Mittelpunktabweichung 2,1316282072803006e-14 m; Nachbarfehlerabweichung 0 m.
Die abgeschlossene Fensteranalyse wurde nicht neu implementiert.

Die zwölf Berichte `attribute-{presence,ranges,context,angles}-{001,005,009}.json`
enthalten je Standpunkt dieselben 3.360 eindeutigen Positionen in gleicher
Reihenfolge und mit gleicher Quelle/Referenz. Die SHA-256 der drei Distanzberichte
stimmen weiterhin mit der [Vorabauswahl](quantisierung-vorabauswahl.md) überein.

| Standpunkt | Positionen | Status valid | Status missing | Gespeicherte E57-XYZ in diesen Stichproben |
|---|---:|---:|---:|---:|
| 001 | 3.360 | 1.075 | 2.285 | 0 |
| 005 | 3.360 | 1.183 | 2.177 | 0 |
| 009 | 3.360 | 1.198 | 2.162 | 0 |
| Gesamt | 10.080 | 3.456 | 6.624 | 0 |

Alle Stichprobenfelder sowie die verschachtelten Kontextfelder wurden geprüft:
`presence` enthält Rasterindizes, Zusatzwerte und Status; `ranges` ergänzt
Rohdistanzen; `context` ergänzt Rohfenster und Winkelparameter; `angles` enthält
Rasteridentität und Diagnosewinkel. Keiner dieser Berichte speichert die
E57-XYZ der gültigen Punkte. Auch eine E57-Attributtyp-/Auflösungsbeschreibung
ist in diesen Berichten nicht enthalten. `valid` allein reicht für die
Quantisierungsprüfung nicht aus. XYZ aus Rohdistanz und Diagnosewinkeln zu
berechnen würde die zu untersuchenden E57-Koordinaten nicht ersetzen.

Reproduzierbare lesende Kontrolle aus dem Projektordner (Python):

```python
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path
sys.path.insert(0, 'scripts')
from complete_sample_angles import SETUPS, RANGE_HASHES, EXPECTED_SAMPLES

identity_fields = ('slice', 'raw_row', 'raw_column')
for setup, expected_hash in zip(SETUPS, RANGE_HASHES):
    reports = {}
    for kind in ('presence', 'ranges', 'context', 'angles'):
        data = Path(f'docs/attribute-{kind}-{setup}.json').read_bytes()
        if kind == 'ranges':
            assert hashlib.sha256(data).hexdigest() == expected_hash
        reports[kind] = json.loads(data)
    baseline = reports['ranges']
    identities = [tuple(s[k] for k in identity_fields) for s in baseline['samples']]
    assert len(identities) == len(set(identities)) == EXPECTED_SAMPLES
    for kind, report in reports.items():
        assert [tuple(s[k] for k in identity_fields) for s in report['samples']] == identities
        assert all(report[k] == baseline[k] for k in ('source', 'reference'))
        print(setup, kind, sorted(set().union(*(s.keys() for s in report['samples']))))
    print('Kontextfelder:', sorted(set().union(*(
        s.get('context', {}).keys() for s in reports['context']['samples']))))
    print(setup, Counter(s['status'] for s in baseline['samples']))
    print('Referenz vorhanden:', Path(baseline['reference']).is_file())
```

Alle drei referenzierten E57-Dateien sind am gespeicherten Pfad vorhanden
(`Path.is_file()` bestätigt). Ihre Lesbarkeit und Unverändertheit wurden in
diesem Schritt nicht durch erneutes Öffnen oder Hashen nachgewiesen.

Benötigte Abhilfe: einen separaten Stichprobenbericht mit E57-XYZ und
Attributtypen einschließlich Scale/Offset bzw. Float-Präzision erzeugen.
Der vorhandene Readerpfad in
`crates/rtc360-core/examples/occupancy_window_probe.rs` liest scannerlokale
XYZ ohne Pose und prüft Rastergrenzen, Doppelindizes sowie vollständige
Datensatzzahl. Seine aktuelle Schnittstelle erwartet jedoch 5×5-Fenster;
sie kann die feste Stichprobenliste nicht unverändert verarbeiten.

Genau ein nächster kleiner Schritt: einen separaten Probe-Reader für die
fixierte Stichprobenliste auf Basis dieses vorhandenen Readerpfads ergänzen
und gezielt testen. Alle Positionen und Statusfälle beibehalten, keine
Ersatzpositionen auswählen, Originalberichte nicht überschreiben.

Keine menschliche Abhilfe oder Zusatzrechte derzeit nachgewiesen erforderlich.
Quantisierung, kalibrierte Geometrie und Exportfreigabe bleiben offen.
