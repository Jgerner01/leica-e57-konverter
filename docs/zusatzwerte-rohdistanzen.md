<!-- Zweck: Positive und ungültige Rohdistanzklassen in der E57-Anwesenheitsstichprobe trennen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Rohdistanzen der festen Zusatzwertstichprobe

Stand: 26.11.2026. Die [räumliche Stichprobe](zusatzwerte-stichprobe.md) wurde an denselben **10.080 Positionen** um die unveränderten Rohdistanzen ergänzt. Dazu wurden alle 63 Slices der drei Standpunkte mit dem bestehenden Decoder gelesen: insgesamt 508.329.666 Roh-Rasterwerte. Die Statistik unten bezieht sich ausschließlich auf die 10.080 ausgewählten Positionen, nicht auf alle decodierten Werte.

## Ergebnis

| Rohdistanzklasse | Gültig im E57 | Fehlend im E57 | Summe |
|---|---:|---:|---:|
| Positiv und endlich | 3.456 | 6.498 | 9.954 |
| Negativ und endlich | 0 | 126 | 126 |
| Null | 0 | 0 | 0 |
| Nicht endlich | 0 | 0 | 0 |
| **Summe** | **3.456** | **6.624** | **10.080** |

Damit haben **98,1 % der fehlenden E57-Positionen dieser Stichprobe positive Rohdistanzen**. Eine Regel, die ausschließlich nicht positive oder nicht endliche Distanzen ausschließt, reproduziert die Leica-Referenzauswahl nicht.

### Nibble 2 ist nicht gleichbedeutend mit negativer Distanz

Von den 5.680 Positionen mit Nibble 2 haben 5.554 eine positive und 126 eine negative Rohdistanz. Alle fehlen weiterhin im E57. Positive Werte dieser Gruppe reichen von etwa 0,0524 bis 66,0625 m, der Median beträgt 30,3389 m. Es handelt sich nicht um einen einzigen konstanten positiven Ersatzwert. Diese Verteilung beweist aber weder gültige Echos noch eine bestimmte Qualitäts- oder Filtersemantik.

Alle 810 fehlenden Positionen mit Nibble 4 haben ebenfalls positive Rohdistanzen. Ihr Median beträgt 2,2161 m, gegenüber 4,5554 m bei den 3.454 vorhandenen Positionen mit Nibble 4. Die Bereiche überlappen: fehlend 1,7433–57,0508 m, vorhanden 1,6326–64,7188 m. Eine einfache globale Mindest- oder Höchstdistanz erklärt die Trennung deshalb nicht vollständig.

Die übrigen 134 fehlenden Positionen mit Nibble 6, 12 oder 13 besitzen ebenfalls positive Rohdistanzen. Eine einzelne positive Rohdistanz bestätigt keine zuverlässige Messung: Ursache können weiterhin unbekannte Qualitätseigenschaften, Exportauswahl, interne Verarbeitung oder noch unvollständig verstandene Datenbedeutungen sein. Eine tatsächliche spätere Löschung durch Leica ist mit dieser Prüfung nicht bewiesen.

## Integrität und Reproduktion

`attribute_range_probe.rs` ergänzt Kopien der ursprünglichen Anwesenheitsberichte. Die E57-Dateien wurden in diesem Schritt nicht erneut gelesen. Der ursprüngliche Referenzstatus und sämtliche übrigen Originalfelder wurden anschließend durch `summarize_attribute_ranges.py` vollständig gegen die Eingabeberichte verglichen. Zeilenoffset, Slice-Grenzen und E57-Rasterzuordnung werden geprüft. Der Originalbericht bleibt unverändert.

Jeder Rohwert besitzt zusätzlich sein Float32-Bitmuster. Endliche Werte werden exakt als Float64-JSON-Zahl gespeichert; nicht endliche Werte würden als `null` mit eigener Klasse und erhaltenem Bitmuster erscheinen. Die Zusammenfassung prüft Bitmuster, Zahl und Klasse auf Übereinstimmung und hält SHA-256-Hashes der ursprünglichen und ergänzten Berichte fest.

```powershell
cargo build --offline --release -p rtc360-core --example attribute_range_probe --target-dir target
# Je Standpunkt 001, 005, 009; Ausgabedatei muss noch nicht existieren.
& target/release/examples/attribute_range_probe.exe docs/attribute-presence-001.json docs/attribute-ranges-001.json
python scripts/summarize_attribute_ranges.py
python -m unittest discover -s scripts -p 'test_summarize_attribute_ranges.py' -v
```

[Zusammenfassung](attribute-ranges-summary.json), Einzelberichte [001](attribute-ranges-001.json), [005](attribute-ranges-005.json), [009](attribute-ranges-009.json). Die Zusammenfassung enthält auch Verteilungen nach Standpunkt, Nibble und Kombinationen aus Nibble, Maske und RLE innerhalb jeder Distanzklasse.

45 Rust-Tests bestanden: 37 Kerntests, vier Integrationstests sowie vier Tests der Anwesenheits-/Rohdistanzproben. Zwei neue Python-Tests bestanden. Geprüft werden unter anderem nicht endliche Werte, negatives Null, Slice-Grenzen, unveränderte Originalfelder und absichtlich widersprüchliche Bitmuster. Release-Build, Clippy mit `-D warnings` und Workspace-Formatprüfung erfolgreich. Der produktive Decoder und Export wurden nicht geändert.

## Nächster Schritt

**Nachtrag:** Der [Winkel-/Umgebungsvergleich](zusatzwerte-winkel-umgebung.md) ist abgeschlossen. Fehlende Punkte häufen sich bei niedrigen Elevationen, besitzen jedoch überwiegend ruhige Rohdatenumgebungen. Lokale E57-Anwesenheitsmuster sind der nächste Prüfschritt.

Die positiven vorhandenen und fehlenden Nibble-4-Positionen nach Spiegelwinkel, Azimut, Slice und lokaler Umgebung vergleichen. Die Entfernungsbereiche überlappen, daher sind insbesondere räumliche Auswahlgrenzen und Nachbarschaftseigenschaften zu prüfen. Nibble 2 bleibt ein starker Anwesenheitsindikator in den bisherigen Daten, aber ohne bestätigte physikalische Bedeutung oder allgemeine Exportfreigabe.
