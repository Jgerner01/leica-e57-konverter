<!-- Zweck: Lokale Distanzraster von RTC360 und Leica-E57 direkt vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Paarweiser Vergleich lokaler Distanzfenster

Ergänzung: Der anschließende [Vergleich mit entfernungsähnlichen Kontrollfenstern](kontrollfenster.md) zeigt geringere E57-Variation auch bei vielen Kontrollpunkten. Die Variation allein ist daher kein spezifischer Nachweis einer Verarbeitung der Extremstellen.

Stand: 16.11.2026. Der neue Befehl `compare-windows` ergänzt zu den 20 größten Distanzabweichungen je Standpunkt die vollständigen E57-Nachbarschaften. Die Rohdatenfenster werden dabei erneut aus den Original-Slices gelesen. Die bisherige Untersuchung besaß nur den Referenzmittelpunkt und konnte deshalb Veränderungen mehrerer benachbarter Messungen nicht direkt zeigen.

## Zuordnung und Kontrollen

Die 5×5-Fenster bleiben in Rohdatenorientierung. Aus globaler Rohzeile und Rohspalte wird der E57-Rasterindex mit derselben direkten Hemisphärenhypothese wie beim verteilten Referenzvergleich berechnet. In der ersten Hälfte wird die Spaltenrichtung gespiegelt, in der zweiten nicht. Die Zuordnung überschreitet weder die jeweilige Hemisphäre noch die Grenzen des bereits eingelesenen Rohdatenfensters. Am Zenit können beide Hemisphären dieselbe Rohspalte verwenden; der angegebene Hemisphärenindex bleibt deshalb Bestandteil der Zuordnung.

Die Referenz muss genau eine Punktwolke mit passenden Rastergrenzen enthalten. Sie wird vollständig durchlaufen. Angeforderte Referenzzellen werden anhand ihrer Rasterindizes gesammelt; doppelte Indizes führen zum Fehler. Nicht angeforderte, fehlende, ungültige und gültige Zellen werden getrennt gekennzeichnet. Die Norm der lokalen Referenz-XYZ wird ohne Anwendung der E57-Pose berechnet. Die Distanz jedes erneut gelesenen Mittelpunktes muss bis auf `1e-8 m` zum gespeicherten Referenzmittelpunkt passen, andernfalls bricht die Prüfung ab.

## Kennzahlen

- **Nachbarfehler:** Rohdistanz minus E57-Distanz an derselben Rasterposition. Die Statistik verwendet nur positive endliche Paare und schließt den bereits nach großem Fehler ausgewählten Mittelpunkt aus.
- **Große Nachbarabweichungen:** Betrag mindestens 10 mm. Zusätzlich wird gezählt, wie viele davon dasselbe Vorzeichen wie der Mittelpunkt besitzen.
- **Lokale Distanzvariation:** Summe der absoluten Distanzunterschiede über alle horizontal und vertikal angrenzenden gültigen Paare innerhalb des Fensters. Jede Kante wird einmal gezählt, und beide Raster verwenden dieselben Kanten. Ein vollständig gültiges 5×5-Fenster hat 40 solche Kanten. Kleinere Variation ist eine lokale Eigenschaft und kein Beweis für eine bestimmte Glättungsmethode.

Fenster können sich überlappen. Summierte Nachbarzahlen bezeichnen daher Vorkommen innerhalb der Fenster, nicht zwangsläufig verschiedene Messpunkte. Die Anzahl verschiedener angeforderter E57-Rasterzellen wird separat berichtet. Die gezielte Auswahl der größten Distanzfehler erlaubt keine Aussage über die Häufigkeit dieses Verhaltens im gesamten Scan.

## Ergebnis an drei Standpunkten

Alle drei E57-Dateien wurden vollständig gelesen: zusammen 172.294.382 Datensätze. Sämtliche 60 erneut gelesenen Mittelpunkte stimmen mit den bisherigen Referenzberichten überein. Es wurden keine doppelten angeforderten E57-Rasterindizes gefunden.

| Standpunkt | Verschiedene angeforderte Zellen | Davon im E57 nicht vorhanden | Fenster mit mindestens einem Nachbarfehler ≥ 10 mm | Fenster mit geringerer E57-Distanzvariation | Median E57-/Rohdatenvariation |
|---|---:|---:|---:|---:|---:|
| 001 | 490 | 131 | 20 von 20 | 19 von 20 | 0,9030 |
| 005 | 500 | 169 | 19 von 20 | 20 von 20 | 0,7448 |
| 009 | 490 | 186 | 18 von 20 | 18 von 20 | 0,9326 |

Von 1.480 angeforderten verschiedenen Rasterzellen fehlen 486 im jeweiligen E57. Die übrigen 994 wurden mit gültigen Koordinaten gefunden; kein gefundener angeforderter Datensatz war als ungültig markiert. Fehlende Zellen werden nicht interpoliert oder mit Nullen aufgefüllt. „Nicht vorhanden“ beschreibt hier einen nicht gefundenen Rasterindex, nicht die Ursache seiner Abwesenheit. Angefordert werden auch vorhandene negative Rohwerte; für die Fehlerstatistik werden ausschließlich positive Paare verwendet.

In **57 der 60 ausgewählten Fenster** besitzt mindestens ein Nachbarpunkt ebenfalls eine Distanzabweichung von mindestens 10 mm. Insgesamt liegen 518 von 934 gültigen Nachbarvorkommen über dieser Schwelle. Davon besitzen 287 dasselbe Vorzeichen wie der Mittelpunkt. Die Abweichungen sind somit meist nicht auf den einzelnen ausgewählten Mittelpunkt beschränkt und können innerhalb eines Fensters unterschiedliche Vorzeichen besitzen.

Ebenfalls in **57 von 60 Fenstern** ist die Variation der E57-Distanzen über dieselben gültigen Nachbarkanten geringer als in den Rohdaten. Dieser Befund ist mit einer lokalen Glättungswirkung vereinbar. Er weist aber weder einen konkreten Filter noch dessen Ort in der Messwertkette nach: Zusatzinformationen, unterschiedliche Rekonstruktionsschritte und eine Verarbeitung beim Export sind weiterhin mögliche Erklärungen. Das gezielt ausgewählte Extremkollektiv erlaubt keine Aussage darüber, ob dieses Verhalten für gewöhnliche Messpunkte ebenso gilt.

Beispiel Standpunkt 001, Rohzeile 253 / Rohspalte 12.754: Der Mittelpunkt weicht um +210,3 mm ab; neun der 14 gültigen Nachbarpaare weichen ebenfalls um mindestens 10 mm ab. Im anderen Beispiel Rohzeile 7.940 / Rohspalte 13.735 liegen mehrere benachbarte Differenzen über 50 mm, während eine benachbarte Zeile nur ungefähr −0,9 bis +0,5 mm abweicht. Solche lokalen Muster werden durch einen allgemeinen Distanzoffset nicht erklärt.

Die lokale E57-Distanzlandschaft und die vorhandenen Rasterpositionen unterscheiden sich damit nachweisbar vom decodierten Rohdistanzraster. Eine Rekonstruktion der tatsächlichen Verarbeitung ist weiterhin offen. Als nächster Vergleich sind unauffällige Kontrollfenster sinnvoll, bevor aus diesen Extremstellen ein allgemeines Modell abgeleitet wird.

[Zusammenfassung](paired-windows/summary.json), vollständige Raster für [001](paired-windows/transfer-setup-001-windows.json), [005](paired-windows/transfer-setup-005-windows.json) und [009](paired-windows/transfer-setup-009-windows.json).

38 Kern-/Integrationstests bestanden. Clippy für Kern/CLI, Release-Build, Formatprüfung und Python-Syntaxprüfung erfolgreich. Die neuen Tests prüfen Hemisphärengrenzen und die Nachbar-/Kantenstatistik ohne künstliche Aufblähung durch den Mittelpunkt.

## Reproduktion

```powershell
cargo build -p rtc360-cli --release --target-dir C:/rust-target/leica-e57-konverter
python scripts/compare_reference_windows.py docs/range-analysis/transfer-setup-001.json docs/range-analysis/transfer-setup-005.json docs/range-analysis/transfer-setup-009.json
```

Ergebnisse liegen unter `docs/paired-windows/`. Die Einzelberichte enthalten beide Raster, die vorzeichenbehafteten Differenzen und den Status jeder E57-Zelle. `summary.json` fasst die Kennzahlen je Standpunkt zusammen. Es erfolgt keine Filterung, Punktverschiebung oder Änderung des Exportstatus.
