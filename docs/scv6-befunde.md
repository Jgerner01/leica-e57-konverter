<!-- Zweck: Nachvollziehbare SCV6-Formatbefunde. Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# SCV6-Strukturprüfung

Stand: 09.11.2026. Eingang: `D:\3D-Scann Blaubeurer Tor\03.07.2026`.

Die neue CLI-Funktion `inspect-scan` prüft SCV6-Magic, positive Rasterdimensionen, die wiederholte Zeilenzahl, Dateigrenzen beider Bildblöcke, JPEG-XR-/JPEG-Signaturen und übereinstimmende Dimensionen im Intensitätsheader. Der reservierte Intensitätswert muss null sein. Sie lädt keine vollständigen Bildblöcke; der Speicherbedarf ist unabhängig von der Dateigröße.

## Beobachtungen an Originaldateien

- 189 Dateien geprüft, 189 bestanden, keine Fehler.
- Neun Standpunkte mit jeweils 21 referenzierten Slices laut bestehendem Projektinventar.
- Erstes Headerfeld nach der Magic: durchgehend 6. Deshalb bewusst `header_field_1` statt `num_slices`: Die Interpretation als Anzahl der Dateien passt hier nicht.
- Rasterbreite durchgehend 16.666, Zeilenzahl 500 oder 167.
- Nach dem JPEG-Intensitätsblock verbleiben zwischen 3.870.828 und 15.027.475 Bytes pro Datei. Diese Daten werden als Offset und Länge ausgewiesen, weder verworfen noch als Padding interpretiert.

## Grundlage und Grenzen

Die eigenständige Implementierung orientiert sich am öffentlich beschriebenen Headerlayout: [Formatbeschreibung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/RTC360_FORMAT.md), [Python-Decoder](https://github.com/siyka-au/leica-rtc360-parser/blob/master/rtc360/decoders/scan.py), abgerufen am 09.11.2026. Kein Python-Code wurde übernommen. Die Quellen sind nicht auf einen Commit fixiert; maßgeblich für diese Prüfung sind die oben festgehaltenen lokalen Beobachtungen.

Signaturen und plausible Blockgrenzen beweisen noch keine decodierbaren Bilddaten. Die Winkelmetadaten, Restblöcke, Distanzwerte, Einheiten, Kinematikkorrekturen und Rasterorientierung sind weiter offen. Der produktive Export bleibt gesperrt.

## Verifikation und nächster Schritt

Zehn Workspace-Tests bestanden; darunter Tests für abgeschnittene Pflichtbereiche, beschädigte Signaturen, widersprüchliche Dimensionen und ungültige Blocklängen. Workspace-Clippy mit `-D warnings` bestanden.

Als Nächstes Distanz- und Intensitätsblöcke getrennt unter Speicherlimits decodieren, Codec-Dimensionen gegen Containerdimensionen prüfen und Restblockstruktur untersuchen. Keine XYZ-Freigabe vor Prüfung der Winkel-/Kalibrierungsdaten und Vergleich mit einem unabhängigen Referenzexport.

## Ergänzung: Rasterdecoder

`decode-scan` nutzt die bereits fest eingebundenen Bibliotheken `openreadout-jpegxr 0.4.0` und `image 0.25.10`. Die API wurde anhand der lokal installierten Quelltexte geprüft. JPEG-XR muss ein einkanaliges Float32-Raster liefern, JPEG ein 8-Bit-Grauraster. Beide Codec-Dimensionen müssen dem SCV6-Header entsprechen; ansonsten bricht die Verarbeitung ab. Mehrbyte-Distanzwerte werden explizit als Little Endian gelesen. Die Einheit ist im Bericht bewusst noch nicht als Meter bezeichnet.

Begrenzungen: maximal 128 MiB komprimierte Daten pro Block und 32 Millionen Rasterstellen (genau 33.554.432). Die Codec-Ausgabelimits betragen 128 MiB; das ist kein garantiertes Gesamtprozess-RAM-Limit. Distanz-Ausgabebytes und Float32-Vektor bestehen während der Umwandlung kurzzeitig nebeneinander. JPEG-XR benötigt zusätzliche Arbeitsdaten, das JPEG-Allokationslimit ist bibliotheksseitig best effort. Komprimierte Blöcke werden nacheinander gelesen; Restdaten bleiben unangetastet.

Der erste Original-Slice liefert 8.333.000 Rasterstellen: 8.232.678 positive endliche Werte, 100.321 negative Werte und einen Nullwert. Keine NaN-/Inf-Werte. Positive Rohwerte reichen von 0,0012664794921875 bis 67,125; Intensität 0 bis 255. Das bestätigt die Decodierbarkeit, noch nicht die Genauigkeit oder Kalibrierung.

Zusätzliche Tests prüfen Statistik mit NaN/Inf/negativen Werten sowie JPEG-Rastergröße, Farbraum, beschädigte Daten und Pixellimit. Insgesamt zwölf Tests bestanden; Clippy ohne Warnungen.

Alle 21 Slices von `Job 006-akPg/Setup 001-1Vnv` wurden anschließend erfolgreich decodiert: 169.443.222 Rasterstellen, davon 167.117.625 positive endliche Werte, 2.325.595 negative Werte und zwei Nullwerte. Keine NaN-/Inf-Werte. Die dateiweisen Ergebnisse stehen in [scan-decode-report.json](scan-decode-report.json). Die übrigen acht Standpunkte wurden bislang nur auf Containerstruktur geprüft.

## Ergänzung: Aufnahmeparameter und Rasterzuordnung

`inspect-raster` bestätigt bei allen neun Standpunkten ein gemessenes Raster von 10.167 × 16.666 Stellen, jeweils 21 numerisch aufeinanderfolgende Slices, 183° horizontales und 300° vertikales Winkelfenster sowie `AzRotationIsClockwise="0"`. Die nominalen Quotienten sind etwa 0,01799941° pro Zeile und 0,01800072° pro Spalte. Der Bericht erhält die XML-Winkelmitte und den Drehsinn ohne Koordinatenumdeutung. Alle Einzelberichte: [raster-report.json](raster-report.json).

Im ersten Setup steht `ApiVersion="5.10.228"`. Im JPEG-XR-IFD des ersten Slices haben die Float32-Einträge 0xBC82 und 0xBC83 jeweils den Wert 96. Dieser stimmt nicht mit den aus dem XML abgeleiteten nominalen Winkelschritten überein und wird nicht als Messwinkel verwendet. Auch die untersuchte [Referenzimplementierung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/rtc360/assembly/scan.py) verwendet hierfür XML-Parameter (Abruf 09.11.2026). Ihre Achseninterpretation wurde nicht übernommen oder als bestätigt behandelt.

Die ersten Bytes des Restblocks beim ersten Slice lauten `28 00 00 00 00 00 00 00 1A 41 00 00 00 00 00 40`. Damit sind die ersten drei Little-Endian-Wörter 40, 0 und 16.666; das vierte Wort ist jedoch nicht null. Die weitere Struktur bleibt ungeklärt. Aus dieser Stichprobe wird keine Korrekturformel abgeleitet.

Die Rasterprüfung verlangt `MeasuredRaster`, unterstützt keine stille Ausweichlösung mit `RequestedRaster` und bricht bei Lücken, doppelten Indizes, fehlenden Dateien, unbekannten Slice-Formaten, ungültigen Parametertypen und Rasterabweichungen ab. Zeilenoffsets entstehen nur für eine vollständige, numerisch geordnete Folge ab Index null. Diese Dateinamenkonvention ist am vorliegenden Projekt bestätigt, noch nicht für alle Firmwarevarianten.

15 Workspace-Tests und Clippy bestanden. Nächster fachlicher Schritt: Startwinkel, Pixelzentrum, Drehrichtung und Achsenkonvention unabhängig prüfen sowie Restblöcke und Kinematikparameter untersuchen. Der Export bleibt bis zur Geometrieprüfung gesperrt.

## Ergänzung: Restblockpräfix und Kinematik

Das Restblockpräfix lässt sich bei allen 189 Dateien konsistent als drei Little-Endian-UInt32 ab Offset 0 und vier Little-Endian-Float64 ab Offset 12 lesen (insgesamt 44 Bytes). Das erste Wort ist durchgehend 40; ob es eine Längenangabe ist, bleibt offen. Das zweite Wort stimmt mit dem kumulierten Zeilenoffset überein, das dritte mit der Spaltenzahl 16.666. `inspect-raster` speichert diese Felder und alle vier Float64-Werte ohne Umrechnung in [raster-report.json](raster-report.json). Es meldet deren Rasterübereinstimmung separat, ohne sie als bekannte Formatsemantik zu behandeln. Unbekannte Präfixvarianten bleiben ohne Interpretation; abgeschnittene Präfixe mit Kennung 40 und nicht endliche Float64-Werte führen zum Fehler.

**Arbeitshypothese, keine geometrische Freigabe:** Bei Interpretation der Float64-Werte als Radiant ergibt der erste Wert des ersten Slices von Setup 001 etwa 271,219326°, der zweite 300,004257°, der dritte −0,000001084° und der vierte 0,017999904°. Der erste Wert liegt nahe `AzimuthCenter + HorizontalSize/2` (271,22°). Er fällt im selben Standpunkt bis Slice 20 auf 91,216835°. Über alle neun Standpunkte zeigt er dieselbe fallende Folge modulo 360°. Somit wäre ein unbesehen aufsteigendes Raster aus `Center − Size/2` mit diesen Befunden unvereinbar. Ob die vier Werte Startwinkel, Schrittweiten, gekoppelte Achsen oder Korrekturterme darstellen, ist noch nicht bewiesen.

Die vorherige Interpretation einzelner 32-Bit-Wörter nach Byte 12 ist damit nicht sinnvoll: Die Bytefolge passt hier zu 64-Bit-Werten. Der übrige Restblock nach Byte 44 bleibt ungeklärt; das Präfix erklärt nicht dessen mehrere Megabyte Nutzdaten.

Im XML von Setup 001 enthalten die Kinematikparameter unter anderem `Lambda1`, `Lambda2`, `Mu`, `Epsilon`, `Soy`, `DeltaElevation`, `ParaboloidRadius`, `RangeScale`, `RangeOffset`, `Vertex`, `Laser`, `IntensityNormalization`, `CalibrationTemperature` sowie Aufwärm-/Abkühlparameter. Viele Werte haben Basis-, Temperaturgradient- und Aufwärmanteile. Beispiele: `Mu.Base=89.9291deg`, `ParaboloidRadius.Base=90mm`, `CalibrationTemperature=37.5C`; Aufnahmetemperatur 32,75 °C und `WarmUpState=0.22715`. Diese Werte werden bislang nicht als Korrekturen angewandt.

Die gezielte Websuche nach `ScanImageProcessing.h` und dem konkreten Kinematikmodell lieferte keine unabhängig prüfbare Implementierung. Leicas [Beschreibung von Check & Adjust](https://leica-geosystems.com/fr-fr/page-archive/products/wireless-sensors/leica-rtc360/introducing_check_and_adjust_feature_for_the_rtc360) bestätigt ein instrumentelles Winkelkalibrierungsmodell, veröffentlicht dort aber keine Zuordnung zu diesen Binärfeldern oder vollständige Umrechnungsformel (Abruf 09.11.2026).

16 Workspace-Tests, Formatprüfung, CLI-Build und Clippy erfolgreich. Noch erforderlich: restliche Blockstruktur verstehen, Winkelmodell anhand unabhängiger Daten prüfen und klären, welche Korrekturen schon in den Distanzen bzw. Winkeldaten enthalten sind.

## Ergänzung: vollständige Zeilenblockstruktur

Die Restdaten bestehen im vorliegenden Projekt aus einer Folge von Zeilensätzen. Jeder Satz beginnt mit dem beschriebenen 44-Byte-Präfix. Danach folgen genau fünf Blöcke, jeweils mit einer UInt32-Längenangabe (Little Endian) und unmittelbar anschließenden Nutzdaten. Der nächste Zeilenkopf folgt ohne Padding. Der zweite UInt32-Wert des Kopfes zählt pro Zeile hoch, nicht nur pro Slice.

Diese Struktur wurde zunächst durch eine Python-Leseprobe und anschließend durch den neuen Rust-Befehl `inspect-rows` an allen 189 Dateien bestätigt. Insgesamt 91.503 Zeilen wurden erfasst; jeder Restblock endet exakt nach dem fünften Nutzdatenblock der letzten Rasterzeile. Die dateiweisen Rust-Ergebnisse stehen in [row-block-report.json](row-block-report.json).

| Blockindex | Kleinste Länge | Größte Länge | Befund |
|---|---:|---:|---|
| 0 | 2.084 | 2.084 | Passt rechnerisch zu aufgerundeten 16.666/8 Bytes |
| 1 | 3.075 | 10.131 | Variable Länge |
| 2 | 6.730 | 12.287 | Variable Länge |
| 3 | 228 | 1.772 | Variable Länge |
| 4 | 8.333 | 8.333 | Passt rechnerisch zu 16.666/2 Bytes |

Ein Bit pro Spalte in Block 0 und vier Bit pro Spalte in Block 4 sind damit plausible Packungshypothesen, keine bestätigte Bedeutung oder Bitreihenfolge. Zufällige JPEG-Signaturtreffer innerhalb dieser Daten sind kein Beleg für eingebettete Bilder.

`inspect-rows` stellt die vier Float64-Rohwerte für jede Rasterzeile bereit und erhält für alle fünf Nutzdatenblöcke Offset und Länge. Es prüft fortlaufende Indizes, passende Spaltenzahl, endliche Rohwerte, Dateigrenzen und exakten Abschluss. Die erste globale Zeilennummer wird aus dem Präfix erhalten; sie wird in diesem Einzeldateibefehl nicht unabhängig gegen die XML-Slice-Reihenfolge geprüft. Unbekannte Varianten werden abgewiesen. Eine Obergrenze von 65.536 Metadatenzeilen je Slice begrenzt den Speicher; Nutzdaten werden durch Seeks übersprungen.

18 Workspace-Tests einschließlich beschädigter Längen, Indexlücken, abgeschnittener Zeilen und überschüssiger Restbytes bestanden. Clippy, Formatprüfung und CLI-Build erfolgreich. Als Nächstes die Bit-/Nibble-Blöcke mit den decodierten Distanzmasken vergleichen und die zeilenweisen Float64-Werte auf eine nachvollziehbare Winkelgleichung untersuchen. Die bloße Strukturübereinstimmung ist weiterhin keine Kalibrierungsfreigabe.

## Ergänzung: Bit-/Nibble-Korrelation und Winkelkontinuität

`analyze-scan` vergleicht die Blöcke 0 und 4 an unveränderten Rasterpositionen mit vier Distanzklassen (positiv endlich, negativ endlich, null, nicht endlich). Beide Bit- und Nibble-Reihenfolgen werden unabhängig gezählt, Padding jenseits der Spaltenzahl wird ignoriert. Unpassende Blockgrößen führen zum Fehler. Für jeden Rohparameter werden außerdem Minimum und Maximum über die Zeilen berichtet. Die Zuordnung bleibt ausdrücklich experimentell (`semantics_verified=false`).

Untersucht wurden Setup 001/Slice 0 und 20 sowie Setup 002/Slice 0. Die vollständigen Tabellen stehen in [packed-comparison-report.json](packed-comparison-report.json). Bei Block 0 mit niedrigstwertigem Bit zuerst liegen alle gesetzten Bits auf positiven Distanzen; zahlreiche positive Distanzen haben trotzdem Bit 0. Somit ist das keine vollständige Positiv-/Gültigkeitsmaske. Die umgekehrte Bitreihenfolge liefert auch gesetzte Bits auf negativen Distanzen. Bei Block 4 sind in der Reihenfolge hohes Nibble zuerst die Werte 4 bis 7 und 12 bis 15 in diesen Stichproben ausschließlich mit positiven Distanzen besetzt; die vertauschte Reihenfolge mischt negative Distanzen hinein. Das stützt Packungsreihenfolgen, belegt aber keine Bedeutung wie Qualität, Echozahl oder Messmodus. Keine dieser Beobachtungen wird zum Filtern eingesetzt.

Für 499 benachbarte Zeilen von Setup 001/Slice 0 wurden zwei Winkelhypothesen gerechnet. Bezeichne die vier Float64-Werte mit a, b, c, d. Unter der unbestätigten Radiant-Annahme wurde die gewrappte Differenz des nächsten a zum aktuellen a mit (1) c × Spaltenzahl und (2) c × (2π/d) verglichen. Hypothese 1 ergibt eine RMS-Differenz von etwa 0,00294404°, Hypothese 2 etwa 0,000267264°. Die zweite passt besser zu einer vollen Spiegelumdrehung, beweist aber keine exakte Gleichung. Ihre Einzelabweichungen liegen etwa zwischen −0,000528144° und +0,000996785°. Ergebnisse: [angle-continuity-probe.json](angle-continuity-probe.json).

Diese Differenzen sind interne Modellresiduen, keine Messgenauigkeitsangaben. Noch offen sind insbesondere weitere Korrekturdaten in den variablen Blöcken, die genaue Zeit-/Winkelkopplung, Spiegelorientierung und das Kinematikmodell. 20 Tests, Clippy, Formatprüfung und CLI-Build bestanden.

## Ergänzung: Sparse-Bytes und Lauflängencodierung

Eine vollständige Python-Leseprüfung über 189 Dateien und 91.503 Zeilen bestätigte zwei weitere Strukturregeln:

- Block 1 enthält genau so viele Bytes wie gesetzte Bits in Block 0 vorhanden sind, wenn nur die tatsächlichen Rasterspalten berücksichtigt werden (niedrigstwertiges Bit zuerst). Padding-Bits hinter Spalte 16.665 dürfen nicht mitgezählt werden.
- Block 3 besteht aus Bytepaaren `(Anzahl, Wert)`. Alle Anzahlen sind positiv; ihre Summe beträgt pro Zeile exakt 16.666. In diesem Projekt treten Werte von 0 bis 15 auf. Das beschreibt eine Lauflängencodierung, noch keine physikalische Bedeutung.

Der neue Rust-Kern `packed_rows::decode_packed_row` ordnet die Sparse-Bytes den gesetzten Rasterpositionen zu, erhält die übrigen Positionen als `None`, expandiert die RLE-Paare und liest die Nibbles mit hohem Nibble zuerst. Ein gespeicherter Bytewert null bleibt von `None` unterscheidbar. Der Decoder verwirft ungültige Längen, unvollständige/Null-Läufe, Überlauf oder Unterdeckung des Rasters. Eine Spaltenobergrenze begrenzt den Speicher. Block 2 bleibt uninterpretiert.

`analyze-scan` wurde mit diesem Decoder erneut an den bisherigen drei Slices ausgeführt. Sparse-Anzahl und exakte Übereinstimmung mit dem JPEG-Intensitätswert am gleichen Rasterindex:

| Slice | Sparse-Bytes | Identisch mit Intensität |
|---|---:|---:|
| Setup 001 / 0 | 2.957.672 | 1.526 |
| Setup 001 / 20 | 1.010.737 | 466 |
| Setup 002 / 0 | 3.280.336 | 1.156 |

Damit sind die Sparse-Daten keine identische Kopie der JPEG-Intensitäten. Eine andere Skalierung, Korrekturgröße oder völlig andere Bedeutung ist dadurch weder bestätigt noch ausgeschlossen. Aktualisierte Tabellen und expandierte RLE-Häufigkeiten stehen in [packed-comparison-report.json](packed-comparison-report.json).

22 Workspace-Tests, Clippy und CLI-Build bestanden. Während der Wiederholungsprüfung kollidierten zwei nur zeitbasiert benannte Testordner unter Windows; ein zusätzlicher atomarer Zähler trennt nun parallele Rastertests zuverlässig. Nächster Untersuchungspunkt bleibt die Codierung von Block 2 und ihr Zusammenhang mit den bereits expandierten Daten; keine geometrische Freigabe.
