<!-- Zweck: Distanzähnliche Kontrollfenster mit Extremfenstern vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Kontrollfenster zu den Distanzextremen

Stand: 16.11.2026. Zu jedem der 60 zuvor untersuchten Distanzextreme wurde ein Kontrollpunkt aus derselben verteilten Referenzstichprobe gesucht. Der Mittelpunkt muss weniger als 1 mm absolute Distanzabweichung besitzen. Diese Eigenschaft wird nicht für die gesamte Nachbarschaft vorausgesetzt.

## Auswahl ohne Kenntnis der Nachbarfehler

Ein Kontrollpunkt muss aus derselben Hemisphäre stammen und seine Referenzdistanz darf höchstens 20 % von der des zugeordneten Extrempunkts abweichen. Sein 5×5-Fenster darf weder eines der Extremfenster noch ein bereits gewähltes Kontrollfenster überlappen. Kandidaten aus demselben Slice werden bevorzugt; danach entscheidet die kleinste relative Entfernungsdifferenz, bei Gleichstand der Rasterindex. Die Auswahl erfolgt deterministisch in der Rangfolge der Extremfehler. Fehlende Zuordnungen würden als `null` erhalten bleiben, statt die Kriterien zu lockern.

Für **alle 60 Extrempunkte** wurde ein Kontrollpunkt gefunden, jeweils im selben Slice. Die größten relativen Entfernungsunterschiede betragen 5,57 % / 16,46 % / 1,55 % für die Standpunkte 001 / 005 / 009. Das kontrolliert Hemisphäre, groben Aufnahmeabschnitt und Entfernung, aber nicht sämtliche Unterschiede in Einfallswinkel, Oberflächenart, Elevation oder lokaler Szenengeometrie. Die Kontrollen sind keine Zufallsstichprobe aller Messpunkte.

Die Auswahl benutzt ausschließlich Mittelpunktdaten. Erst danach wurden beide 5×5-Raster mit derselben unveränderten Fensterprüfung gelesen. Für Auswahl und Fensterprüfung wurden die drei Referenzen jeweils vollständig durchlaufen. Alle neuen Mittelpunkte wurden gegen die gespeicherten Referenzkoordinaten bestätigt. Die ursprünglichen Extrempunkte und Vergleichszellen blieben bei der erweiterten Auswertung unverändert.

## Ergebnisse

Je Gruppe und Standpunkt sind 20 Fenster enthalten. „Großer Nachbarfehler“ bedeutet mindestens 10 mm absolute Distanzabweichung; der Mittelpunkt zählt nicht mit.

| Standpunkt | Extremfenster mit großem Nachbarfehler | Kontrollfenster mit großem Nachbarfehler | Fehlende E57-Zellen Extrem / Kontrolle | Fenster mit kleinerer E57-Variation Extrem / Kontrolle |
|---|---:|---:|---:|---:|
| 001 | 20 | 9 | 131 / 51 | 19 / 18 |
| 005 | 19 | 9 | 169 / 82 | 20 / 19 |
| 009 | 18 | 8 | 186 / 80 | 18 / 16 |
| **Summe** | **57 von 60** | **26 von 60** | **486 / 213** | **57 / 53** |

Die Zahl verschiedener angeforderter Zellen beträgt 1.480 bei den Extremfenstern und 1.495 bei den Kontrollfenstern. Fehlende Rasterpositionen sind in den Kontrollen seltener. Bei den gültigen Nachbarpaaren liegt die Zahl großer Distanzfehler bei **518 von 934 Vorkommen** in den Extremfenstern gegenüber **138 von 1.222 Vorkommen** in den Kontrollen. Die Größen sind keine Statistik des gesamten Scans.

Die Extremstellen unterscheiden sich demnach deutlich in der Häufung großer Nachbarabweichungen und fehlender E57-Zellen. Eine geringere lokale Distanzvariation im E57 ist hingegen auch bei Kontrollen häufig. Sie ist deshalb für sich allein kein spezifisches Kennzeichen der größten Fehler und kein Nachweis einer bestimmten Leica-Filtermethode.

## Zusätzliche Prüfung der Zahlenauflösung

Die E57-Nachbardistanzen wurden rein diagnostisch auf den nächstgelegenen mit 13 Mantissenbits darstellbaren Wert gerundet; bei Gleichstand wird der niedrigere gewählt. Die dokumentierten JPEG-XR-Header bestätigen diese Mantissenbreite für sämtliche verwendeten Slices. Anschließend wurde dieselbe lokale Variation über dieselben gültigen Kanten erneut berechnet. Eingangsdateien und Exportverhalten wurden nicht verändert.

| Standpunkt | Extremfenster: kleinere Variation nach Rundung | Kontrollfenster: kleinere Variation nach Rundung | Median gerundete E57-/Rohvariation Extrem / Kontrolle |
|---|---:|---:|---:|
| 001 | 19 | 14 | 0,9024 / 0,9531 |
| 005 | 20 | 19 | 0,7449 / 0,9016 |
| 009 | 18 | 15 | 0,9336 / 0,9637 |

Nach dieser Rundung besitzen weiterhin **57 von 60 Extremfenstern** und **48 von 60 Kontrollfenstern** eine kleinere E57-Variation. Die unterschiedliche Darstellungsauflösung allein beseitigt den beobachteten Unterschied somit nicht. Das Verfahren bestätigt nicht die tatsächliche Rundung oder Filterung durch Leica; es ist eine klar definierte Vergleichsoperation.

Zusätzlich wurden die Rohdistanzen mit den unmittelbar unteren und oberen 13-Bit-Nachbarn der E57-Distanz verglichen: Nur 55 von 934 gültigen Nachbarvorkommen der Extremfenster und 189 von 1.222 der Kontrollen liegen in diesem Rundungsintervall. Diese Werte gelten ausschließlich für die ausgewählten, entfernungsähnlichen Fenster und dürfen nicht mit der früheren Statistik aller verteilten Stichproben gleichgesetzt werden.

## Umsetzung und Reproduktion

`compare-grid` liefert nun `control_points`, die expliziten Zuordnungen `control_matches` und eine Beschreibung der Auswahl. `compare-control-windows` benutzt dieselbe Zuordnung und Statistik wie `compare-windows`, aber die Kontrollpunktliste. Auswahl und Berichtspfad sind im Fensterbericht enthalten.

```powershell
cargo build -p rtc360-cli --release --target-dir C:/rust-target/leica-e57-konverter
python scripts/compare_transfer.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\3D-Scann Blaubeurer Tor\E57' docs/e57-test-direction-comparison.json --setups 001 005 009 --output docs/control-analysis/transfer-comparison.json
python scripts/compare_reference_windows.py docs/control-analysis/transfer-setup-001.json docs/control-analysis/transfer-setup-005.json docs/control-analysis/transfer-setup-009.json --controls --output docs/control-windows
python scripts/summarize_control_study.py
```

[Vergleichszusammenfassung](control-windows/study-summary.json), [Kontrollfensterübersicht](control-windows/summary.json). Die zugeordneten Extrem-/Kontrollpunkte liegen in den vollständigen Berichten unter `docs/control-analysis/`, die lokalen Raster unter `docs/control-windows/`.

41 Kern-/Integrationstests bestanden. Die neuen Tests prüfen Entfernungsgrenze, Mittelpunktfehlerschwelle, Hemisphärenzuordnung, Slice-Bevorzugung und Ausschluss überlappender beziehungsweise wiederverwendeter Fenster. Release-Build, Clippy, Format- und Python-Syntaxprüfung erfolgreich. Keine Messwerte wurden gefiltert oder korrigiert.

Die konkrete Ursache der Unterschiede bleibt offen. Als nächster Schritt bietet sich der Vergleich der Zusatzwerte an vorhandenen und fehlenden E57-Rasterpositionen an. So lässt sich prüfen, ob bekannte Bitmasken-/RLE-/Nibble-Werte die Auswahl oder die Distanzabweichungen unterscheiden, bevor ihnen eine physikalische Bedeutung zugewiesen wird.
