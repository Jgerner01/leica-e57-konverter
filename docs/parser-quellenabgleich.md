<!-- Zweck: Zugesandte Formatbeschreibung gegen öffentliche Quellen und eigenen Code prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Quellenabgleich zum Parser und SDK-Hinweis

Stand: 26.11.2026. Ausgangspunkt ist der von Johann bereitgestellte Text zum RTC360-Format. Öffentlich geprüfter Parserstand: **9501601433417b2099bef8d0c60e46e9cbf6f44f** im Repository `siyka-au/leica-rtc360-parser`. Commit-ID und vollständige Dateiliste wurden über die GitHub-API abgefragt; Inhalte wurden über die öffentlichen Quelldateien gelesen. Ein Vergleich mit einem früher festgehaltenen Commit liegt nicht vor; eine Änderung seit unserer ersten Recherche wird deshalb nicht behauptet.

## ScanImageProcessing.h

Der [Assembly-Code](https://github.com/siyka-au/leica-rtc360-parser/blob/9501601433417b2099bef8d0c60e46e9cbf6f44f/rtc360/assembly/scan.py) nennt diesen Header als Herkunft der sphärischen XYZ-Formel. Der Header ist in der vollständigen Dateiliste dieses Commits nicht enthalten. Die Suche nach dem exakten Dateinamen und nach `ScanImageProcessing` in Verbindung mit Leica lieferte keine zugängliche Originalquelle. Das ist kein Nachweis, dass eine solche Quelle nicht existiert.

Die Formel `x = R cos(el) sin(az)`, `y = R cos(el) cos(az)`, `z = R sin(el)` entspricht bereits unserem Vergleichscode. Der externe Parser berechnet Winkel aus XML-Rastergröße und Pixelzahl. Unser `reference_grid.rs` verwendet dagegen vier rohe Zeilenparameter: `az = p[0] + Spalte × p[2]`, `el = p[1] + Spalte × p[3]`, anschließend die geprüfte Neigungsmatrix. Diese Zuordnung wurde mit Referenzen untersucht, bleibt aber ohne vollständigen Kalibrierungsnachweis. Ein Wechsel zum nominalen Modell ist durch den zugesandten Text nicht begründet.

## Was weiterhin offen ist

Die [Aufgabenliste](https://github.com/siyka-au/leica-rtc360-parser/blob/9501601433417b2099bef8d0c60e46e9cbf6f44f/TODO.md) führt die Untersuchung der Kinematikparameter und Farbprojektion weiterhin als offen. Die widersprüchlichen Angaben zur Panorama-Decodierung stehen weiterhin nebeneinander. Daraus folgt keine neue bestätigte Lösung für unsere Kalibrierungs- oder Bildprobleme.

Der [Distanzdecoder](https://github.com/siyka-au/leica-rtc360-parser/blob/9501601433417b2099bef8d0c60e46e9cbf6f44f/rtc360/decoders/scan.py) liest Distanz- und Intensitätsbild, aber nicht unsere inzwischen erkannten fünf Zusatzblöcke je Zeile. Er liefert somit keine Erklärung für die beobachtete Nibble-/E57-Zuordnung. Seine Behandlung negativer Distanzen darf nicht mit einer bestätigten Auswertung der Zusatzdaten gleichgesetzt werden.

Die [Formatbeschreibung](https://github.com/siyka-au/leica-rtc360-parser/blob/9501601433417b2099bef8d0c60e46e9cbf6f44f/RTC360_FORMAT.md) ist eine Reverse-Engineering-Quelle, keine Leica-Spezifikation. Nominale Winkelangaben und die Bezeichnung von gespeicherten Posen werden weiterhin anhand unserer Referenzen geprüft. Vorhandene Projektposen werden nicht als Genauigkeitsnachweis einer Registrierung gewertet.

## Konsequenz für die Umsetzung

Der nächste umgesetzte Schritt bleibt eine von Fehlerfenstern unabhängige, fest räumlich verteilte Prüfung der Zusatzwerte gegen die E57-Anwesenheit. Sie verwendet weder das externe Winkelmodell noch eine empirische Korrektur zum Export. Siehe [Stichprobenprüfung](zusatzwerte-stichprobe.md).
