<!-- Zweck: Vorab ausgewählte E57-Fehlstellenfenster mit Kontrollen vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# E57-Anwesenheitsmuster in ruhigen niedrigen Fenstern

Stand: 27.11.2026. Die bereits gespeicherten 120 Fenster aus Standpunkten 001, 005 und 009 wurden erneut ausgewertet. Die Original-E57-Dateien wurden in diesem Arbeitsschritt nicht erneut gelesen. Grundlage sind die vorhandenen vollständigen Referenzdurchläufe mit zusammen 172.294.382 Datensätzen und 3.000 eindeutigen angeforderten Rasterzellen. Die gespeicherten Durchläufe melden keine ungültigen Fensterpunkte und bestätigen sämtliche Mittelpunktstatus.

## Auswahl und Nachvollziehbarkeit

Je Standpunkt wurden 20 fehlende Mittelpunkte aus der festen Nibble-4-Stichprobe über die sortierten Rasterpositionen verteilt ausgewählt. Zulässig waren unkalibrierte Elevationen von −60° einschließlich bis −45° ausschließlich, 24 positive Rohdaten-Nachbarn und kein Nachbarsprung von mindestens 0,1 m zum Mittelpunkt. Zu jeder Fehlstelle wurde eine vorhandene Kontrolle mit gleicher Rohspalte und höchstens 20 % relativer Rohdistanzabweichung gesucht, ohne Wiederverwendung. Gleicher Slice wurde bevorzugt, anschließend geringste relative Distanzabweichung und Zeilenabstand. Die E57-Nachbaranwesenheit ging nicht in die Auswahl ein.

Alle 60 Kontrollen sind vorhanden; 57 liegen im selben Slice wie die zugehörige Fehlstelle. Die größte tatsächliche Distanzabweichung beträgt 4,87 %. Die Auswertung prüft jetzt zusätzlich die SHA-256-Prüfsumme des Kontextberichts, reproduziert die Auswahl und kontrolliert die Zuordnung jedes Fensters zum gespeicherten Paar. Die ursprünglichen Auswahl- und Fensterdateien bleiben unverändert.

## Ergebnisse

Alle folgenden Häufigkeiten, Periodenprüfungen und Abstände schließen den Mittelpunkt aus, weil dessen Status bereits durch die Auswahl festgelegt ist. Ein Fenster enthält damit 24 Nachbarpositionen.

| Größe | Fehlstellenfenster | Kontrollfenster |
|---|---:|---:|
| Fenster | 60 | 60 |
| Vorhandene Nachbarpositionen | 792 | 815 |
| Fehlende Nachbarpositionen | 648 | 625 |
| Median vorhandener Nachbarn je Fenster | 13,5 | 14 |
| Perfekte alternierende Muster | 0 | 0 |
| Median der besten Musterabweichung | 9 | 9 |
| Median der fensterweisen nächsten Nachbarabstände | ca. 1 mm | ca. 1 mm |

Geprüft wurden ausschließlich jede zweite Zeile, jede zweite Spalte und Schachbrettmuster, jeweils in beiden Phasen. Kein Fenster entspricht einer dieser sechs Varianten exakt. Das schließt andere Perioden oder räumliche Auswahlverfahren nicht aus.

Der neue direkte Paarvergleich zählt **25 Kontrollen mit mehr, 26 mit weniger und neun mit gleich vielen vorhandenen Nachbarn**. Die mediane Differenz „Kontrolle minus Fehlstelle“ ist null, auch in jedem einzelnen Standpunkt. Die Summendifferenzen betragen +30 / −19 / +12 Nachbarn für 001 / 005 / 009. Eine einheitlich geringere lokale Besetzung um fehlende Mittelpunkte ist in dieser Auswahl nicht erkennbar. Dies ist ein deskriptiver Vergleich und kein statistischer Gleichheitsnachweis.

## Koordinatenraster

Die separate Rasterprobe schließt Mittelpunkte ein. Alle **1.667 vorhandenen Koordinatentripel** liegen innerhalb von 0,011 mm auf einem achsenparallelen 1-mm-Raster relativ zu einem Ankerpunkt des jeweiligen Standpunkts. Bei 001 und 009 liegen die maximalen Abweichungen im Bereich numerischer Rundung, bei 005 bei 0,01 mm. Innerhalb keines der 120 Fenster kommen identische gültige XYZ-Tripel mehrfach vor.

Das ist ein Hinweis auf quantisierte Referenzkoordinaten. Es beweist weder ein bestimmtes Leica-Verfahren noch, dass fehlende Rasterpositionen durch Zusammenlegen gleicher Raumzellen entstehen. Der nächste Nachbar wird nur innerhalb des kleinen Fensters gesucht; die Abstände sind keine globale Punktdichtemessung. Die Auswahl umfasst ruhige niedrige Bereiche und lässt keine Aussage über den gesamten Scan zu.

## Reproduktion und Prüfungen

```powershell
python scripts/summarize_occupancy_windows.py
python -m unittest discover -s scripts -p 'test_*.py'
python -m unittest discover -s tools -p 'test_*.py'
```

Die Auswertung erzeugt [occupancy-summary.json](occupancy-summary.json) aus den gespeicherten Auswahl-, Kontext- und Fensterberichten. 29 Python-Tests bestanden, davon acht zur Fensterauswahl und -auswertung. Neue Tests prüfen insbesondere Mittelpunkt-Ausschluss, unvollständige Paare, doppelte Kontrollen, widersprüchliche Koordinaten, Auswahlherkunft und Punkte außerhalb des Koordinatenrasters. Rust-Code wurde in diesem Arbeitsschritt nicht geändert.

Nächster Schritt: Das beobachtete 1-mm-Raster an unabhängigen, vorab festgelegten Referenzpositionen über Entfernung und Elevation prüfen und von der im E57-Attributschema gespeicherten Auflösung unterscheiden. Erst anschließend lässt sich eine konkrete Hypothese zum Zusammenlegen von Raumzellen prüfen. Es wird keine Filterung oder empirische Geometriekorrektur für den Export abgeleitet.
