<!-- Zweck: Positionsmenge für die unabhängige E57-Quantisierungsprüfung festlegen.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner. -->
# Vorabauswahl für die Quantisierungsprüfung

Stand: 03.12.2026. Nur Auswahlprotokoll, noch keine Quantisierungsprüfung.

Die Ausgangskontrolle mit `python scripts/check_window_reports.py` bestätigt
weiterhin sechs Fensterberichte mit 120 Mittelpunkten und 2.880 Nachbarvorkommen.
Diese Extrem-/Kontrollfenster werden nicht als unabhängige Stichprobe verwendet.

## Festgelegte Positionsmenge

Verwendet werden **alle 10.080 ursprünglichen festen Rasterpositionen** aus
`attribute-presence-{001,005,009}.json`: je Standpunkt 3.360 Positionen,
fünf Zeilen je Slice und 32 Spalten über beide Hemisphären. Diese Auswahl wurde
laut gespeichertem Verfahren ohne E57, Distanz, Zusatzwerte oder Fehlerfenster
gebildet. Die Identität lautet `(Standpunkt, slice, raw_row, raw_column)`.

Keine Auswahl nach `status`, Nibble, Rohdistanzvorzeichen, Fehler oder vorhandenen
Kontextwinkeln. Keine Ersatzposition für fehlende E57-Punkte. Eine spätere
Überschneidung mit bisherigen Fenstern ist möglich; unabhängig bezeichnet hier
das Auswahlverfahren, nicht statistisch unabhängige Messungen oder neue Aufnahmen.
E57-Anwesenheit ist bereits bekannt, wird aber nicht zur Auswahl verwendet.

Die gleichnamigen `attribute-ranges`-Berichte liefern die Rohdistanzen für spätere
Gruppierungen. Die Positionslisten stimmen einschließlich Reihenfolge mit
`attribute-presence` und `attribute-context` überein; alle Identitäten sind je
Standpunkt eindeutig. Quelle und Referenz stimmen ebenfalls überein.

Verbindliche SHA-256 der Distanzberichte (enthalten die vollständige Positionsmenge):

| Standpunkt | SHA-256 |
|---|---|
| 001 | `3d8e11e65324d701ecc2275dcae4f2b466203e9b3e09c301ab69d9cc52696181` |
| 005 | `595c5d37742779982608fd493cede94bb750ed1735217894ba9ddd818829ca61` |
| 009 | `22c5ddd0b762fd7b2955946f02c115c7f5c650adb0d283aef7482edd8e95f0db` |

## Vorab festgelegte Auswertung

Alle Positionen bleiben im Nenner der Anwesenheitszählung. Koordinatenraster nur
an gültigen endlichen E57-XYZ untersuchen; fehlende/ungültige Positionen gesondert
zählen. Rohdistanzgruppen in Metern: `(0,5)`, `[5,15)`, `[15,30)`, `[30,+∞)`;
nicht positive oder nicht endliche Werte als eigene Restgruppe.
Unkalibrierte Roh-Elevation in Grad: `[-90,-45)`, `[-45,0)`, `[0,45)`, `[45,90]`;
fehlende oder außerhalb liegende Winkel gesondert melden. Leere Gruppen nicht
nachträglich auffüllen. Grenzen sind Diagnoseklassen, keine Genauigkeitstoleranzen.

Das zuvor beobachtete relative 1-mm-Koordinatenraster mit 0,011-mm-Toleranz bleibt
die zu prüfende Hypothese. Je Standpunkt den lexikografisch ersten gültigen
Positionsschlüssel als XYZ-Anker verwenden, ohne den Anker zur Restfehlerminimierung
zu verschieben. Restabstände zur nächsten 1-mm-Stufe je Achse und gemeinsam
ausweisen, zusätzlich nach Distanz/Elevation zählen. E57-Attributtyp und gespeicherte
Auflösung getrennt dokumentieren; ein passendes relatives Raster beweist keine
absolute Rasterphase, Leica-Kalibrierung oder Messgenauigkeit.

## Prüfung und verbleibende Lücke

Lesende Prüfung der neun JSON-Berichte: je 3.360 eindeutige und unverändert
zugeordnete Positionen bestätigt. Reproduktion: für jeden Standpunkt die Listen
`[(s['slice'], s['raw_row'], s['raw_column']) for s in report['samples']]`
der drei Berichtstypen auf Gleichheit prüfen, Listenlänge mit Mengenlänge vergleichen;
Dateihashes beispielsweise mit `Get-FileHash docs/attribute-ranges-*.json -Algorithm SHA256`.

| Standpunkt | Positionen | Roh-Elevation vorhanden | Roh-Elevation fehlt |
|---|---:|---:|---:|
| 001 | 3.360 | 1.347 | 2.013 |
| 005 | 3.360 | 1.432 | 1.928 |
| 009 | 3.360 | 1.485 | 1.875 |
| Gesamt | 10.080 | 4.264 | 5.816 |

Die Kontextanreicherung war auf positive Nibble-4-Fälle beschränkt. Nur diese
4.264 Positionen zu verwenden würde eine zusätzliche Auswahlverzerrung einführen.
Die vollständige Schichtung nach Elevation ist daher noch nicht möglich.
Keine neuen E57-Werte gelesen, keine Geometrie- oder Exportfreigabe.

Genau ein nächster kleiner Schritt: fehlende unkalibrierte Rohwinkel für die
festgelegte Positionsmenge ergänzen, ohne Positionen oder Auswahlkriterien zu ändern.
