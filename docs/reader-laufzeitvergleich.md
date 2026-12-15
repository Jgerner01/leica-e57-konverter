<!--
Zweck: Begrenzter Vergleich der Reader-Laufzeitgrundlagen für 001 und 005.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
-->

# Reader-Laufzeitvergleich 001/005

Historischer Vergleich vor dem Reader-Neubau am 04.12.2026. Nur vorhandene Berichte, Reader-Code, Programmhash und
Dateistatistik geprüft; kein neuer Vollscanlauf und keine Reader-Änderung.

| Merkmal | 001 | 005 |
|---|---:|---:|
| Datensätze laut beiden Berichten | 53.632.254 | 60.222.008 |
| Aktuelle Dateigröße [Byte] | 1.234.141.184 | 1.385.476.096 |
| Fixierte Stichprobenpositionen | 3.360 | 3.360 |
| Bisheriger Release-Lauf | 51,453 s, vollständig | Timeout nach 90 s |

Datensatzzahlen und Referenzpfade stimmen jeweils zwischen
`docs/attribute-ranges-{001,005}.json` und `docs/transfer-setup-{001,005}.json`
überein. Das bestätigt vorhandene Berichte, keine erneute Datensatzzählung.
Die Dateigröße wurde über `Path.stat()` an den dort genannten Referenzen gelesen;
sie ist kein Inhaltsnachweis. Die E57-Dateien wurden nicht gehasht.

Das damalige Release-Programm hatte den im erfolgreichen Ergebnis
`target/real-probe-001-1796360999599490300/result.json` gespeicherten SHA-256:
`1318ab3278994fe0f45356645bdca65b60897224e657b55002e088f36e5bd64e`.
Für 005 liegt nur die erhaltene Übergabe unter
`target/real-probe-005-1796361292974900300/input.json` vor; keine vollständige Antwort.

`read_selected_cells` in `crates/rtc360-core/examples/sample_attribute_probe.rs`
durchläuft `reader.pointcloud_raw(cloud)` bis zum Ende und prüft anschließend
`records_read == cloud.records`. Die feste Auswahl begrenzt die Ausgabe,
nicht die Anzahl gelesener Datensätze. Auch spätere doppelte ausgewählte Zellen
werden dadurch erkannt. Der bestehende Prüflauf liefert vor Prozessende keinen
Fortschrittszähler; nach einem Timeout ist nicht ersichtlich, wie weit er kam.

005 enthält laut Berichten das 1,122869-fache der Datensätze. Ausschließlich
unter der unbewiesenen Annahme gleicher Verarbeitungsgeschwindigkeit ergäben
sich aus 51,453 s etwa 57,775 s. Dies ist keine Laufzeitprognose. Der reine
Mengenzuwachs erklärt unter dieser Annahme den Timeout nicht; I/O-, Cache-,
Systemlast- und Decodierunterschiede sind hier nicht gemessen. Keine belegte
Timeout-Ursache und kein Anlass, allein daraus das Zeitlimit zu erhöhen.

Historischer Reproduktionsbefehl (setzt den damaligen Reader voraus; die
Hash-Assertion besteht nach dem dokumentierten Neubau nicht mehr):

```powershell
@'
from pathlib import Path
import hashlib, json
result = json.loads(Path('target/real-probe-001-1796360999599490300/result.json').read_bytes())
reader = Path('target/release/examples/sample_attribute_probe.exe')
assert hashlib.sha256(reader.read_bytes()).hexdigest() == result['executable_sha256']
counts = []
for setup in ('001', '005'):
    a = json.loads(Path(f'docs/attribute-ranges-{setup}.json').read_bytes())
    b = json.loads(Path(f'docs/transfer-setup-{setup}.json').read_bytes())
    assert a['reference'] == b['reference']
    assert a['reference_records_read'] == b['reference_records_read']
    counts.append(a['reference_records_read'])
    print(setup, counts[-1], Path(a['reference']).stat().st_size, a['sample_count'])
print('Verhaeltnis:', counts[1] / counts[0])
print('Modellzeit [s]:', result['elapsed_seconds'] * counts[1] / counts[0])
'@ | python -
```

Ausgangskontrolle: `python scripts/check_window_reports.py` bestätigt sechs
Berichte / 120 Fenster; maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m, übrige Restabweichungen 0 m.

Offen: reale Status-/XYZ-Prüfung 005/009, unabhängige Quantisierung und kalibrierte
Geometrie. Keine Exportfreigabe. Genau ein nächster kleiner Schritt: einen
begrenzten Fortschrittsnachweis im Einzelpositionsleser vorbereiten und
synthetisch prüfen, ohne realen Vollscanlauf.

## Fortschrittsdiagnose 005 nach Reader-Neubau – 04.12.2026

Die erhaltene Datei `target/real-probe-005-1796379002120086500/timeout.json`
hat SHA-256 `6a5a5b04ed4ea155eaa3b82467f0253c3e03aacfc66a6420172654bfd6ba0924`.
Ihr Programmhash stimmt mit dem vorhandenen Release-Reader überein;
Eingangs-Hash und Referenz stimmen mit dem Eintrag 005 in `input.json` überein.
Keine `result.json` vorhanden. Dies prüft die Diagnosezuordnung, nicht den
Inhalt der realen E57-Datei oder die Übereinstimmung von Quellcode und Binary.

33 Meldungen bestätigen Start und jede Million bis 32.000.000 von 60.222.008
Datensätzen; alle tragen `vollständig=false`. Erstes Intervall: 5,941 s;
die folgenden 31 Intervalle: 0,781–0,934 s, Median 0,794 s.
Letzte Reader-Zeit: 31,225 s, gemessene Prozesslaufzeit: 90,282 s.
Die rechnerische Differenz 59,057 s ist keine gemessene Dauer einer Reader-Phase:
Elternprozess und Reader starten ihre Zeitmessung an verschiedenen Stellen.

Im aktuellen `read_selected_cells_with_progress` folgt die Startmeldung auf
Dateiöffnung, Wolken- und Attributprüfung. Jede weitere Meldung folgt auf
Iterator-Lieferung, Rasterindexprüfung, Auswahlabfrage und gegebenenfalls
XYZ-/Statusübernahme. Der letzte gespeicherte Meilenstein liegt damit am Ende
der Verarbeitung des 32-millionsten Datensatzes. Die Abschlussmeldung steht
vor Ergebniszusammenstellung und JSON-Ausgabe; sie fehlt in der Diagnose.
Ein Engpass bei abschließender JSON-Ausgabe ist somit nicht belegt.

Die Meldelücke unterscheidet weder E57-I/O/Decodierung, Verarbeitung innerhalb
des nächsten Millionenblocks noch Ausgabe-/Erfassungsprobleme. Insbesondere
ist nicht nachgewiesen, dass gerade Datensatz 32.000.001 blockiert oder dass
der Reader während der ganzen Lücke stillstand. Kein neuer Scanlauf und
keine Reader-Änderung; eine konkrete Timeout-Ursache bleibt offen.

Reproduktion im Projektverzeichnis (PowerShell; ausschließlich vorhandene Dateien):

```powershell
@'
from pathlib import Path
import hashlib, json, re, statistics
folder = Path('target/real-probe-005-1796379002120086500')
diagnostic = json.loads((folder/'timeout.json').read_bytes())
payload = json.loads((folder/'input.json').read_bytes())
entry = next(e for e in payload['reports'] if e['setup'] == '005')
assert diagnostic['input_sha256'] == entry['input_sha256']
assert diagnostic['reference'] == entry['report']['reference']
assert hashlib.sha256(Path(diagnostic['executable_path']).read_bytes()).hexdigest() == diagnostic['executable_sha256']
matches = [re.fullmatch(r'Lesefortschritt: (\d+)/(\d+) Datens\u00e4tze; ([\d.]+) s; vollst\u00e4ndig=false', line)
           for line in diagnostic['stderr'].splitlines()]
assert len(matches) == 33 and all(matches)
rows = [(int(m[1]), int(m[2]), float(m[3])) for m in matches]
assert [r[0] for r in rows] == list(range(0, 32000001, 1000000))
assert all(r[1] == 60222008 for r in rows)
intervals = [b[2]-a[2] for a,b in zip(rows, rows[1:])]
assert not (folder/'result.json').exists()
print('Erstes Intervall:', intervals[0])
print('Weitere Intervalle min/max/Median:', min(intervals[1:]), max(intervals[1:]), statistics.median(intervals[1:]))
print('Diagnose-SHA256:', hashlib.sha256((folder/'timeout.json').read_bytes()).hexdigest())
'@ | python -
```

Ausgangsvergleich erneut bestanden: sechs Berichte / 120 Fenster,
`geometry_verified=false`. Reale Prüfung 005/009, Quantisierung und kalibrierte
Geometrie bleiben offen; keine Exportfreigabe. Genau ein nächster kleiner Schritt:
eine getrennte Zeitmessung für Iterator-Lieferung und Datensatzverarbeitung
im Reader vorbereiten und synthetisch prüfen, ohne realen Scanlauf.
