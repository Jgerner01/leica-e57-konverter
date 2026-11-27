<!-- Zweck: Neuer RTC360/Leica-E57-Referenzfall und erste Vergleichsergebnisse. Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Referenzfall D:\E57-Test

Stand: 10.11.2026. Johann bestätigt, dass Rohdaten und E57 denselben Standpunkt enthalten. Exportsoftware laut Johann: Leica Cyclone REGISTER 360 PLUS; genaue Buildnummer unbekannt. Die Eingaben wurden nur gelesen.

- Rohdaten: `D:\E57-Test\RTC360Store\Job 001-HgKx\Setup 001-zBUd`
- E57: `D:\E57-Test\Job 001- Setup 001.e57`, 2.433.573.888 Bytes
- RTC360-Setup-ID: `ac01832d-2d77-4b14-aa0e-754c306d2d0e`
- Aufnahme laut XML: 10.11.2026 15:20:48.232000, Gerät `RTC360-2985738`, ApiVersion `5.10.228`
- 21 Rohdaten-Slices, gemessenes Raster 10.167 × 16.666, Winkelfenster 183° × 300°

## Referenzinhalt

Die E57 enthält eine Punktwolke mit 105.855.219 Datensätzen, XYZ als skalierte Ganzzahlen (Skalierung 0,00001 m), Intensität, RGB, Rasterindizes und Gültigkeitsfeld. Ihre Rastergrenzen umfassen 8.333 Zeilen und 20.334 Spalten. Die Scanpose ist identisch (keine Translation oder Rotation). Sechs perspektivische JPEG-Bilder mit 2.048 × 2.048 Pixeln sind derselben Punktwolken-GUID zugeordnet. Bildmetadaten nennen `CycloneRegister360`. Die Bilder wurden dabei nicht vollständig decodiert und die gesamte E57 nicht separat CRC-geprüft.

Metadaten und erste 16 Punkte: [e57-test-metadata.json](e57-test-metadata.json).

## Erster Geometrievergleich

Die vorhandene Arbeitshypothese für die erste Hemisphäre wurde mit den ersten 100.000 E57-Datensätzen geprüft. Alle konnten unter dieser Hypothese zugeordnet werden. Sie umfassen E57-Zeilen 6 bis 8.318 und Spalten 0 bis 21. Das ist ein schmaler Ausschnitt der Kopfrotation; keine Vollscanprüfung.

```text
raw_row = E57.column
raw_col = raw_width / 2 - E57.row
az = p0 + raw_col * p2
el = p1 + raw_col * p3
XYZ = range * [cos(el)*sin(az), cos(el)*cos(az), sin(el)]
```

Die vier Parameter stammen aus dem zugehörigen Rohdaten-Zeilenkopf. Die XML-Neigungsmatrix wird separat in Vorwärtsrichtung geprüft; keine Gerätekinematik wird hinzuerfunden und keine Parameter werden an die Referenz angepasst. Alle folgenden Zahlen sind Modellabweichungen im Ausschnitt, keine Genauigkeitsangaben des Scanners.

| Kennzahl | Ergebnis |
|---|---:|
| Distanzabweichung RMS | 0,395 mm |
| Distanzabweichung Median absolut | 0,268 mm |
| Distanzabweichung 95%-Quantil absolut | 0,756 mm |
| Distanzabweichung maximal absolut | 4,504 mm |
| XYZ-Abweichung RMS ohne Neigung | 62,951 mm |
| XYZ-Abweichung RMS mit Vorwärts-Neigungsmatrix | 4,103 mm |
| XYZ-Abweichung Median mit Neigung | 4,058 mm |
| XYZ-Abweichung 95%-Quantil mit Neigung | 5,366 mm |
| XYZ-Abweichichung maximal mit Neigung | 6,640 mm |
| XYZ-Abweichung RMS mit transponierter Neigungsmatrix | 125,838 mm |

## Kontrolle der Pixelzuordnung

Die Rohspalte wurde zusätzlich um −2 bis +2 verschoben. Alle Varianten werden auf derselben Punktmenge verglichen: Ein Punkt geht nur ein, wenn sämtliche fünf Nachbarpositionen positive endliche Distanzen enthalten. Hier bleiben alle 100.000 Punkte erhalten.

| Rohspaltenverschiebung | Distanz-RMS [mm] | XYZ-RMS nach Neigung [mm] |
|---:|---:|---:|
| −2 | 26,662 | 27,009 |
| −1 | 1,760 | 4,431 |
| 0 | 0,395 | 4,103 |
| +1 | 1,710 | 4,684 |
| +2 | 28,242 | 28,656 |

Die bisherige Zuordnung schneidet unter diesen Varianten am besten ab. Damit ist eine einfache Spaltenverschiebung als Erklärung der Restabweichung in diesem Ausschnitt nicht plausibel. Andere Rasterkonventionen und die zweite Hemisphäre sind damit nicht abschließend geprüft.

Vollständige Kennzahlen: [e57-test-first-comparison.json](e57-test-first-comparison.json). `geometry_verified` bleibt `false`.

## Reproduzieren

```powershell
cargo build -p rtc360-cli --target-dir C:/rust-target/leica-e57-konverter
C:/rust-target/leica-e57-konverter/debug/rtc360-cli.exe inspect-e57 'D:\E57-Test\Job 001- Setup 001.e57'
C:/rust-target/leica-e57-konverter/debug/rtc360-cli.exe compare-reference 'D:\E57-Test\RTC360Store\Job 001-HgKx\Setup 001-zBUd\0-13d650c1-44d2-4505-a8d4-a0dfada18209.scan' 'D:\E57-Test\Job 001- Setup 001.e57'
```

Der Vergleichsbericht wurde um Rasterabdeckung, Median/95%-Quantil, räumliche Maximalabweichung nach Neigung und die gemeinsame Pixelverschiebungsprüfung ergänzt. 25 Kern- und Integrationstests bestanden; Clippy für Kern/CLI einschließlich Tests und CLI-Build erfolgreich. Nächster Schritt: räumlich verteilte Ausschnitte einschließlich zweiter Hemisphäre untersuchen, danach die verbleibenden Abweichungen nach Entfernung und Winkel sowie gegen das Kinematikmodell aufschlüsseln. RGB- und Panoramaabnahme bleiben separat offen.

## Erweiterung: verteilte Prüfung beider Hemisphären

Der neue Befehl `compare-grid` hat alle 105.855.219 E57-Datensätze gelesen und jeden 1.024. Datensatz ausgewählt (beginnend bei Index null). Die 103.375 ausgewählten Punkte verteilen sich über alle 21 Slices und beide Hemisphären. Keiner dieser ausgewählten Datensätze wurde als ungültig gemeldet. Für die direkte Zuordnung blieben auch bei der gemeinsamen Prüfung aller fünf Nachbarspalten sämtliche Stichproben erhalten. Die übrigen Referenzpunkte wurden gelesen, aber nicht geometrisch verglichen. Das ist eine deterministische Stichprobe, keine zufällige statistische Abnahme und keine Garantie für jeden Punkt des Standpunkts.

Das E57-Raster wird unter der geprüften Hypothese wie folgt zugeordnet, mit H = 10.167 Rohzeilen und W = 16.666 Rohspalten:

```text
Erste Hemisphäre (E57.column < H):
  raw_row = E57.column
  raw_col = W/2 - E57.row
Zweite Hemisphäre (E57.column >= H):
  raw_row = E57.column - H
  raw_col = W/2 + E57.row
```

Die Rohzeile bestimmt den Slice und dessen lokalen Zeilenindex. Der Vergleich verwendet die vier Parameter genau dieser Zeile sowie die Vorwärts-Neigungsmatrix. Es wurden keine Parameter an die E57-Punkte angepasst. Für die zweite Hemisphäre wurde zusätzlich die alternative Zuordnung `raw_row = H - 1 - (E57.column - H)` geprüft und deutlich schlechter bewertet.

| Zuordnung, ohne Spaltenverschiebung | Vergleichspunkte | Distanz-RMS [mm] | XYZ-RMS nach Neigung [mm] | Größte XYZ-Abweichung [mm] |
|---|---:|---:|---:|---:|
| Erste Hemisphäre, direkte Zeilenfolge | 51.580 | 0,777 | 4,699 | 38,292 |
| Zweite Hemisphäre, direkte Zeilenfolge | 51.795 | 0,581 | 3,953 | 21,049 |
| Zweite Hemisphäre, umgekehrte Zeilenfolge | 51.795 | 712,061 | 3.878,121 | 10.443,883 |

Die Werte sind nach Punktanzahl gewichtete RMS-Zusammenfassungen über die Slices. Die Maxima beziehen sich nur auf die Stichprobe. Die größere räumliche Ausdehnung des Vergleichs zeigt höhere Ausreißer als die anfänglichen 100.000 Datensätze am Scanbeginn; diese früheren Maxima waren daher keine Schranke für den ganzen Standpunkt.

| Rohspaltenverschiebung | XYZ-RMS erste Hemisphäre [mm] | XYZ-RMS zweite Hemisphäre [mm] |
|---:|---:|---:|
| −2 | 114,610 | 19,849 |
| −1 | 91,024 | 4,516 |
| 0 | 4,699 | 3,953 |
| +1 | 86,355 | 4,211 |
| +2 | 152,324 | 24,861 |

Die direkte Zuordnung ohne Verschiebung ist in diesen Varianten über beide Hemisphären am besten. Das stützt Rasteraufteilung und Drehrichtung, bestätigt aber noch nicht das vollständige Kinematikmodell. Es bleiben winkel-/entfernungsabhängige Abweichungen und Ausreißer zu untersuchen. `geometry_verified` bleibt `false`.

Ergebnisse: [alle Slice-Kennzahlen](e57-test-grid-comparison.json), [gewichtete Zusammenfassung](e57-test-grid-summary.json). Die Slice-Datei enthält auch Median und 95%-Quantil je Gruppe; diese Quantile wurden nicht zu einem scheinbaren Gesamtquantil gemittelt.

```powershell
cargo build --release -p rtc360-cli --target-dir C:/rust-target/leica-e57-konverter
C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe compare-grid 'D:\E57-Test\RTC360Store\Job 001-HgKx\Setup 001-zBUd' 'D:\E57-Test\Job 001- Setup 001.e57'
```

Der Vergleich lädt Rohdaten Slice für Slice und begrenzt die Zahl der ausgewählten Referenzpunkte. Tests prüfen Hemisphärengrenzen, umgekehrte Reihenfolge, unzulässige Rasterindizes und leere Statistikgruppen. Insgesamt 27 Kern-/Integrationstests sowie Clippy für Kern/CLI bestanden. Release-Build und Formatprüfung erfolgreich. Der nächste Schritt ist jetzt die Auswertung der Restabweichungen nach Distanz und Scanwinkel; RGB und Bilder bleiben separate Prüfungen.

## Erweiterung: radiale und seitliche Restabweichungen

`compare-grid` enthält jetzt `residual_diagnostics`. Ausgewertet wird ausschließlich die direkte Zuordnung ohne Pixelverschiebung, auf derselben gemeinsamen positiven Nachbarpunktmenge wie die Variantenprüfung. Im Referenzfall bleiben alle 103.375 Stichproben erhalten; keine Richtungen mussten wegen Nullentfernung oder nicht endlicher Werte verworfen werden. Die E57 wird erneut vollständig durchlaufen, die Stichprobe und das Geometriemodell bleiben unverändert.

Für den räumlichen Differenzvektor `d = vorhergesagte XYZ − Referenz-XYZ` wird die Projektion auf den Einheitsvektor der Referenzrichtung als radiale Komponente berechnet. Der orthogonale Rest ist die seitliche (tangentiale) Komponente. Die Normdifferenz der beiden Ortsvektoren wird zusätzlich als vorzeichenbehafteter Distanzfehler erfasst; sie ist nicht exakt identisch mit der radialen Projektion.

| Kennzahl über die Stichprobe | Ergebnis |
|---|---:|
| Räumlicher RMS | 4,341 mm |
| Radialer RMS | 0,686 mm |
| Seitlicher RMS | 4,287 mm |
| RMS der Distanzdifferenz | 0,686 mm |
| RMS der Richtungsdifferenz | 0,07531° |

Der seitliche Anteil dominiert. Die folgenden Entfernungsgruppen werden anhand der Norm der scannerlokalen Referenz-XYZ gebildet; Grenzen sind unten inklusive und oben exklusiv. Leere Gruppen erscheinen nicht im Bericht.

| Hemisphäre | Entfernung [m] | Anzahl | Räumlicher RMS [mm] | Seitlicher RMS [mm] |
|---|---|---:|---:|---:|
| Erste | 0–1 | 15 | 1,724 | 1,659 |
| Erste | 1–2 | 7.226 | 2,793 | 2,524 |
| Erste | 2–5 | 38.004 | 3,938 | 3,883 |
| Erste | 5–10 | 5.802 | 7,649 | 7,608 |
| Erste | 10–20 | 533 | 16,977 | 16,937 |
| Zweite | 1–2 | 3.953 | 2,831 | 2,788 |
| Zweite | 2–5 | 47.475 | 4,005 | 3,961 |
| Zweite | 5–10 | 367 | 6,621 | 6,612 |

Die seitliche Abweichung wächst in diesen Gruppen mit der Entfernung. Das stützt ein noch unvollständiges Richtungs-/Kinematikmodell als wesentliche Ursache; es beweist keine einzelne Kalibrierformel. Entfernung, Oberflächen und Winkel sind in der Stichprobe nicht unabhängig verteilt. Der Bereich unter einem Meter enthält nur 15 Punkte und ist entsprechend schwach belegt.

Zusätzliche Gruppen trennen Höhenwinkel in 30°-Abschnitte und Azimut in 45°-Abschnitte, jeweils separat nach Hemisphäre. Diese Winkel beziehen sich auf die scannerlokalen E57-XYZ (Azimut `atan2(x,y)` ab +Y, Höhenwinkel ab Horizontalebene), nicht unmittelbar auf den drehenden Spiegel. Pro Gruppe werden auch mittlere XYZ-Restvektoren und vorzeichenbehaftete mittlere Distanzfehler ausgewiesen. Die offene Obergrenze der jeweils letzten Gruppe wird als `null` gespeichert; Winkel bleiben physikalisch durch ihre Berechnung begrenzt.

### Einzelfehler

Die 20 größten räumlichen Abweichungen werden mit Slice, globaler Rohzeile, Rohspalte, Referenz-XYZ und vorhergesagten XYZ gespeichert. Der größte Stichprobenfehler liegt in Slice 9, Rohzeile 4.830, Rohspalte 3.229: 38,292 mm räumliche Abweichung und −36,672 mm Distanzdifferenz. Dieser Fehler ist vorwiegend radial und hat daher möglicherweise eine andere Ursache als die dominierende seitliche Abweichung. Auch diese Stelle bleibt ungefiltert im Bericht. Eine Kante, Mischmessung oder Verarbeitung durch Leica ist ohne weitere Prüfung nicht nachgewiesen.

Ergebnisse: [vollständige Diagnose](e57-test-residual-comparison.json), [Entfernungsgruppen und größte Fehler](e57-test-residual-summary.json). Die bisherigen Vergleichsdateien wurden zur Nachvollziehbarkeit erhalten. Die gewichteten Gesamtkennzahlen werden ausschließlich aus den Entfernungsgruppen berechnet; Höhen-/Azimutgruppen zählen dieselben Punkte nochmals und dürfen nicht hinzusummiert werden.

29 Kern-/Integrationstests, Clippy für Kern/CLI, Release-Build und Formatprüfung erfolgreich. Die neuen Tests prüfen die orthogonale Zerlegung, Gruppengrenzen, begrenzte Ausreißerlisten und undefinierte Richtungen. Nächster Schritt: das physikalische Winkel-/Kinematikmodell anhand der XML-Parameter nachvollziehen und die größten radialen Abweichungen lokal untersuchen. Es wurde keine empirische Korrektur an den E57-Daten angepasst oder in den Export übernommen.

## Erweiterung: lokale Umgebungen der größten Fehler

Mit `inspect-outliers` wurden die 20 gespeicherten größten Fehler aus der verteilten Stichprobe in einem 5×5-Fenster der Rohdistanzdaten untersucht. Der Befehl prüft die Übereinstimmung des Standpunktpfads im Vergleichsbericht und die Slice-/Rastergrenzen, lädt jeden benötigten Slice nur einmal und erhält negative Werte sichtbar. Minima, Maxima und Spannweiten werden nur aus positiven endlichen Werten gebildet. Das Fenster greift nicht über Slice-Grenzen; solche Positionen bleiben `null`. Im vorliegenden Fall enthalten alle 20 Fenster jeweils 25 positive Werte.

Ergebnisse: [e57-test-outlier-neighborhoods.json](e57-test-outlier-neighborhoods.json).

| Slice / Rohzeile / Rohspalte | XYZ-Fehler [mm] | Distanzfehler [mm] | 5×5-Spannweite [mm] |
|---|---:|---:|---:|
| 9 / 4830 / 3229 | 38,292 | −36,672 | 71,289 |
| 10 / 5092 / 2673 | 26,358 | −26,126 | 63,232 |
| 10 / 5189 / 3441 | 26,315 | +22,705 | 1.712,891 |
| 9 / 4524 / 3630 | 20,320 | +0,310 | 9,766 |
| 9 / 4652 / 3590 | 20,197 | −0,201 | 5,859 |

Zwölf der 20 Fälle haben mehr als 20 mm absolute Distanzabweichung. Die übrigen acht haben weniger als 2 mm Distanzabweichung, aber rund 20 mm räumliche Abweichung. Die Spanne der lokalen Distanzspannweiten reicht von etwa 5,9 mm bis 1,713 m. Bei allen 20 Fällen liegt die Referenzdistanz innerhalb des Min-/Max-Intervalls des Fensters. Das allein beweist keine korrekte Nachbarzuordnung; ein beliebiger Nachbarpunkt wird ausdrücklich nicht anstelle des ursprünglichen Punkts verwendet.

Der größte Fehler liegt nicht an einem klaren Meter-Sprung: Seine Nachbarschaft schwankt um etwa 71 mm, der Mittelpunkt ist lokal auffällig kurz. Eine Reihe anderer hoher räumlicher Fehler liegt in deutlich gleichmäßigeren Umgebungen. Daher ist weder eine allgemeine Kantenhypothese noch eine reine Distanzkorrektur durch diese Befunde gedeckt. Rauschen, Leica-Nachverarbeitung, noch unbekannte Zusatzdaten und das unvollständige Winkelmodell sind weiterhin getrennt zu untersuchen.

Alle 20 Mittelpunkte besitzen einen Sparse-Bytewert, RLE-Wert 0 und Nibble-Wert 4. Die Sparse-Bytewerte selbst unterscheiden sich (75 bis 115). Diese Struktur gibt ohne weitere Semantik keine Grundlage für einen Qualitätsfilter. Im Bericht werden außerdem die JPEG-Intensität am Mittelpunkt und die vollständigen Fenster gespeichert.

```powershell
C:/rust-target/leica-e57-konverter/release/rtc360-cli.exe inspect-outliers 'D:\E57-Test\RTC360Store\Job 001-HgKx\Setup 001-zBUd' 'docs/e57-test-residual-comparison.json'
```

30 Kern-/Integrationstests, Clippy für Kern/CLI, Release-Build und Formatprüfung erfolgreich. Der Fenstertest prüft Randbehandlung ohne Zeilenumbruch, Erhaltung negativer Werte und nicht endliche Einträge. Keine Daten wurden entfernt, verschoben oder korrigiert. Das Winkel-/Kinematikmodell bleibt der nächste wesentliche Entwicklungsschritt.

## Erweiterung: feste Rotation gegen spiegelwinkelabhängige Fehler

`compare-grid` enthält nun zusätzlich `direction_diagnostics`. Der erneute Durchlauf liest alle 105.855.219 E57-Datensätze und verwendet dieselben 103.375 Stichproben wie zuvor. Davon dienen 52.386 Punkte in geraden Slice-Indizes zur Anpassung und 50.989 Punkte in ungeraden Slice-Indizes ausschließlich zur Prüfung (Indizes ab 0). Beide Hemisphären werden gemeinsam angepasst und getrennt ausgewertet. Es gibt keine Ausreißerentfernung und keine Distanzanpassung.

Die E57-Referenz wird mit der transponierten geprüften XML-Tilt-Matrix in den Rahmen vor der Neigungstransformation zurückgerechnet. Für die Rohwinkel `a` und `e` werden die Richtung `u = [cos(e) sin(a), cos(e) cos(a), sin(e)]` und zwei orthonormale Tangenten benutzt: quer `t = [cos(a), -sin(a), 0]`, längs `v = [-sin(e) sin(a), -sin(e) cos(a), cos(e)]`. Dadurch bleiben die Gleichungen auch nahe dem Zenit ohne Division durch `cos(e)` auswertbar.

Verglichen werden zwei diagnostische Hypothesen:

- Kleine feste Rotation: drei Koeffizienten für `omega × u`, auf die beiden Tangenten projiziert.
- Profilmodell: je drei Koeffizienten für `1, sin(e), cos(e)` quer und längs zum Profil. Diese sechs Zahlen sind empirische Diagnoseparameter, keine zugeordneten Leica-XML-Parameter.

Die Referenzeinheitsrichtung wird auf die Tangenten projiziert und mit gleichen Punktgewichten durch kleinste Quadrate angepasst. Anschließend wird `u + quer*t + längs*v` normiert und mit der unveränderten Rohdistanz multipliziert. Singularität wird geprüft; ein nicht bestimmbares Modell erhält `null` statt erfundener Koeffizienten. Die gemeldeten räumlichen Fehler enthalten daher weiterhin sämtliche Distanzabweichungen. Eine Winkelanpassung minimiert nicht unmittelbar den entfernungsgewichteten XYZ-Fehler.

### Ergebnis auf den nicht zur Anpassung verwendeten Slices

| Modell | XYZ-RMS erste Hemisphäre [mm] | XYZ-RMS zweite Hemisphäre [mm] | Gewichteter XYZ-RMS [mm] |
|---|---:|---:|---:|
| Bisherige Rohwinkel plus XML-Tilt | 4,667 | 3,906 | 4,304 |
| Diagnostische feste Rotation | 4,913 | 3,728 | 4,362 |
| Diagnostisches Profilmodell | 0,883 | 0,711 | 0,801 |

Der Richtungs-RMS sinkt beim Profilmodell auf den Prüfslices von 257,991 auf 32,871 Bogensekunden in der ersten und von 284,165 auf 32,173 Bogensekunden in der zweiten Hemisphäre. Anpassungs- und Prüfgruppen zeigen ähnliche Fehler. Die größten räumlichen Prüfabweichungen bleiben 36,677 beziehungsweise 20,539 mm; ein kleiner RMS beseitigt diese Einzelfälle nicht.

Damit erklärt eine einfache feste Verdrehung den dominierenden Fehler nicht. Die gute Wirkung des Profilmodells stützt einen Zusammenhang mit der Spiegelstellung. Sie beweist weder die physikalische Bedeutung der Koeffizienten noch ihre Gültigkeit für andere Standpunkte, Temperaturen oder Geräte. Gerade und ungerade Slices desselben Scans sind räumlich benachbart; dieser Test ist keine unabhängige Kalibrierabnahme. `geometry_verified` und `production_correction` bleiben `false`.

Die untersuchte Fachliteratur beschreibt mechanische Scannerfehler wie Strahl-, Spiegel- und Achsneigungen, liefert aber keine hier bestätigte Zuordnung zu den RTC360-XML-Namen `Lambda1`, `Lambda2`, `Mu` und `Epsilon`. Das Diagnosemodell oben ist deshalb ausdrücklich keine Implementierung dieser Herstellerparameter. Fachlicher Hintergrund: [Medić, Holst und Kuhlmann (2017), Towards System Calibration of Panoramic Laser Scanners from a Single Station](https://pmc.ncbi.nlm.nih.gov/articles/PMC5470821/).

Ergebnisse: [vollständiger Vergleich](e57-test-direction-comparison.json), [Modellkoeffizienten und Prüfergebnisse](e57-test-direction-summary.json). Frühere Berichte bleiben erhalten. 33 Kern-/Integrationstests, Clippy für Kern/CLI, Release-Build und Formatprüfung erfolgreich. Die neuen Tests prüfen getrennte Anpassungs-/Prüfdaten, Rotationsachsen und Vorzeichen sowie singuläre und ungültige Eingaben. Nächster Schritt ist die Zuordnung zum physikalischen XML-Modell und die Prüfung seiner Übertragbarkeit auf weitere Referenzstandpunkte.
