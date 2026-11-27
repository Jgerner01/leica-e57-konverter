<!--
Zweck: Befunde des Vergleichs von RTC360-Rohdaten mit Leica-E57-Referenzen.
Hardware: Leica RTC360 und Windows-PC.
Autor: Codex im Auftrag von Johann Gerner.
-->

# Referenzvergleich vom 10.11.2026

Im Ordner `D:\3D-Scann Blaubeurer Tor\E57` liegen inzwischen neun passende Referenzdateien für `Job 006-akPg`. Die Eingabedateien wurden ausschließlich gelesen. Maschinenlesbare Ergebnisse: [Metadaten Setup 001](reference-setup001.json) und [Vergleich aller neun Standpunkte](reference-comparison.json).

## Referenzstruktur

Setup 001 enthält 53.632.254 Punkte mit XYZ (skalierte Ganzzahlen, Skalierung 0,00001 m), Intensität, RGB, Rasterindizes und Gültigkeitsfeld. Das Referenzraster hat 8.333 Zeilen und 20.334 Spalten; das Rohdatenraster 10.167 × 16.666 Positionen. Die Anzahl möglicher Rasterpositionen ist gleich, ihre Anordnung unterschiedlich.

Die Referenz enthält sechs perspektivische JPEG-Bilder mit jeweils 2.048 × 2.048 Pixeln und zugeordneter Punktwolken-GUID. Das sind Würfelseiten mit Kameramodellen, kein einzelnes sphärisches Panorama. Die vorhandene E57-Pose wird beim Vergleich der Rohkoordinaten nicht angewendet. `inspect-e57` liest Metadaten und die ersten 16 Datensätze je Punktwolke; es ist keine vollständige CRC-Prüfung.

## Vorläufiges Geometriemodell

`compare-reference` untersucht höchstens die ersten 100.000 Referenzdatensätze gegen den ersten Rohdaten-Slice. Die Hypothese für die erste Hemisphäre lautet:

```text
raw_row = E57.column
raw_col = raw_width / 2 - E57.row
az = p0 + raw_col * p2
el = p1 + raw_col * p3
XYZ = range * [cos(el)*sin(az), cos(el)*cos(az), sin(el)]
```

Die vier Parameter stammen aus dem jeweiligen Rohdaten-Zeilenkopf. Anschließend wird versuchsweise die XML-Neigungsmatrix in Vorwärtsrichtung beziehungsweise transponiert angewendet. Die Vorwärtsrichtung verbessert bei allen neun Standpunkten den Vergleich. Die Gerätekinematik ist noch nicht berücksichtigt.

| Setup | Distanz-RMS [mm] | XYZ-RMS ohne Neigung [mm] | XYZ-RMS mit Neigung [mm] |
|---|---:|---:|---:|
| 001 | 3,256 | 87,530 | 30,807 |
| 002 | 0,573 | 46,523 | 4,468 |
| 003 | 4,723 | 198,531 | 35,458 |
| 004 | 3,543 | 218,422 | 24,277 |
| 005 | 5,727 | 132,462 | 24,467 |
| 006 | 1,107 | 35,526 | 4,321 |
| 007 | 1,959 | 59,970 | 16,962 |
| 008 | 4,435 | 441,298 | 17,824 |
| 009 | 0,366 | 106,982 | 10,835 |

Pro Standpunkt wurden 100.000 Datensätze zugeordnet. Diese Werte beschreiben ausschließlich die Abweichungen der Hypothese im untersuchten Ausschnitt, nicht die Messgenauigkeit des Scanners oder eine bestätigte Punktkorrespondenz. Maximalabweichungen sind deutlich größer; beispielsweise beträgt die maximale Distanzabweichung für Setup 001 rund 224 mm. Zweite Hemisphäre, weitere Slices und vollständige Scans sind damit nicht validiert. `geometry_verified` bleibt `false`.

## Bilddaten

Die untersuchte Format-17-Cubemap enthält sechs EXR-Bildteile mit DWAB-Kompression. Im ersten Teil sind die acht Chunk-Offsets null. Der Standarddecoder scheitert an ungültigen Blockpositionen. Eine experimentell rekonstruierte Offsettabelle in einer separaten Arbeitskopie führt anschließend zu einem Kompressionsfehler. Das ist noch kein funktionierender Bilddecoder; die Quelldatei blieb unverändert.

## Wiederholen

Im Projektverzeichnis:

```powershell
cargo build --release -p rtc360-cli --offline --target-dir C:/rust-target/leica-e57-konverter
python scripts/compare_references.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\3D-Scann Blaubeurer Tor\E57'
```

Die CLI bietet außerdem `inspect-e57 <Datei>` und `compare-reference <erster Slice> <Referenzdatei>`. Die Ausgabedatei des Python-Skripts liegt standardmäßig im Projekt unter `docs/reference-comparison.json`.

## Nächste Arbeitsschritte

1. Physikalische Kinematik aus den XML-Parametern nachvollziehen; Restabweichungen nach Winkel und Entfernung untersuchen. Keine empirisch angepassten Parameter als Herstellerkalibrierung ausgeben.
2. Zuordnung beider Hemisphären und aller Slices prüfen, anschließend geometrische Abnahme an unabhängigen Ausschnitten.
3. EXR-Container und DWAB-Daten weiter untersuchen; danach Bildorientierung und Farbprojektion gegen Referenz prüfen.
4. Erst nach diesen Prüfungen den echten E57-Export integrieren und in ReCap abnehmen.

Die installierten Leica-Verzeichnisse enthalten Bibliotheken, aber bei der gezielten Suche keine passenden API-Header. Proprietäre DLLs wurden nicht eingebunden. Aktueller Prüfstand: 24 Tests sowie Clippy erfolgreich; der Exportknopf bleibt gesperrt.
