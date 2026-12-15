<!-- Zweck: Reproduzierbare Konsistenzprüfung vorhandener Fensterberichte.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner. -->
# Konsistenz der gespeicherten Fensterberichte

Stand: 03.12.2026. Kleine Anschlussprüfung ohne erneute Rohdaten-/E57-Lesung.
Die abgeschlossenen Nachbarschafts- und Anwesenheitsanalysen bleiben erhalten.

## Aktueller Ergebnisüberblick am 03.12.2026

Der vorhandene Prüfer bestätigt folgenden Stand; die späteren Abschnitte
dokumentieren die einzelnen Ausbauschritte historisch. Deren damalige offene
Prüfungen und nächste Schritte sind durch diesen Überblick ersetzt.

| Standpunkt | Gruppe | Fenster | Gültige Nachbarn | Fehlend | Nicht angefordert |
| --- | --- | ---: | ---: | ---: | ---: |
| 001 | Extrem | 20 | 339 | 131 | 10 |
| 001 | Kontrolle | 20 | 429 | 51 | 0 |
| 005 | Extrem | 20 | 311 | 169 | 0 |
| 005 | Kontrolle | 20 | 393 | 82 | 5 |
| 009 | Extrem | 20 | 284 | 186 | 10 |
| 009 | Kontrolle | 20 | 400 | 80 | 0 |
| Gesamt | | 120 | 2.156 | 699 | 25 |

Gezählt werden Nachbarvorkommen ohne Mittelpunkt, keine eindeutigen Positionen.
Mittelpunktwerte, Nachbarfehler, Statistikzähler, RMS, Kantenzähler und beide
Variationssummen sind geprüft. Größte Mittelpunktrestabweichung:
2,1316282072803006e-14 m; Nachbar-, RMS- und Variationsrestabweichung jeweils
0 m. Die Prüferausgabe nennt für alle zwölf Eingangsdateien Pfad und SHA-256.

Reproduktion: `python scripts/check_window_reports.py` und
`python -m unittest discover -s scripts -p test_check_window_reports.py`.
Die Eingabeprüfung von Mittelpunktmesswerten und XYZ sowie die Zuordnung
unabhängig von der Listenreihenfolge gehören inzwischen ebenfalls zum Prüfer.

Genau ein nächster kleiner Schritt: den konkreten E57-Leser an `run_probe`
anbinden und an einer synthetischen E57-Datei einschließlich Typmetadaten testen
(Vertrag in Plan.md, Abschnitt 9). Vorabauswahl und Diagnosewinkel sind bereits
vorbereitet. Eine vollständige Lesung der drei Referenzen folgt erst später.
Dieser Vergleich prüft ausschließlich gespeicherte Berichte: keine neue
Rohdaten-/E57-Lesung, keine unabhängige Quantisierungsprüfung, kein Nachweis
kalibrierter Geometrie und keine Exportfreigabe (`geometry_verified=false`).

## Historie der Prüfungen

Reproduktion im Projektverzeichnis: `python scripts/check_window_reports.py`.
Das Skript liest ausschließlich vorhandene JSON-Dateien und gibt Ergebnisse,
Dateipfade und SHA-256-Prüfsummen aus; es schreibt keine Berichte um.

Geprüft wurden jeweils `transfer-setup-001`, `transfer-setup-005` und
`transfer-setup-009`: `docs/paired-windows/*-windows.json` gegen
`docs/range-analysis/*.json` sowie `docs/control-windows/*-controls.json`
gegen `docs/control-analysis/*.json`. Damit sind sechs Fensterberichte und
sechs Auswahlberichte erfasst, insgesamt 60 Extrem- und 60 Kontrollfenster.

Alle 120 Rasteridentitäten (Hemisphäre, Slice, globale Rohzeile, Rohspalte)
sind eindeutig und in der jeweiligen Auswahl vorhanden. Quelle, Referenz und
gespeicherte Anzahl gelesener Referenzdatensätze stimmen überein. Alle Raster
haben 5×5 Zellen und gültige Referenzmittelpunkte. Die Kontrollfenster sind
anders sortiert als die Auswahlpunkte; Zuordnung nach Listenposition wäre falsch.

Die Norm der gespeicherten lokalen Referenz-XYZ stimmt mit den Mittelpunkt-
distanzen überein. Rohmittelpunkte werden nach Float32 zurückgewandelt, weil
die Raster kurze Float32-Dezimaldarstellungen enthalten. Differenzen Rohdistanz
minus Referenznorm stimmen mit den gespeicherten Mittelpunktfehlern überein.
Maximale Abweichung dieser Distanz-/Fehlerprüfungen: 2,1316282072803006e-14 m,
festgelegte absolute Toleranz: 1e-8 m. Kleine Unterschiede letzter Dezimalstellen
zwischen Auswahl- und Fenster-XYZ werden mit derselben Toleranz geprüft.

Prüfung erfolgreich (Exitcode 0). Zwei Gegenproben an reinen Speicherkopien
wurden erwartungsgemäß abgewiesen: verfälschte Rasterspalte und um 1 mm
veränderte E57-Mittelpunktsdistanz. Vorhandene Dateien wurden dabei nicht verändert.

Dies belegt Berichtskonsistenz, keine unabhängige Bestätigung der physischen
Rasterzuordnung oder Kalibrierung. Im ersten Schritt wurden Nachbarzellen nur
hinsichtlich Rastergröße geprüft; die Anschlussprüfung folgt unten.
Keine neue Filterregel und keine Exportfreigabe.

## Anschlussprüfung der Nachbarwerte am 03.12.2026

Das gleiche Leseskript prüft nun zusätzlich alle 2.880 Nachbarvorkommen
(120 Fenster mit jeweils 24 Nachbarn): 2.156 gültige, 699 fehlende und
25 nicht angeforderte Zellen. Diese Zahlen zählen Fenstervorkommen, nicht
zwingend eindeutige Rasterpositionen. Bei allen gültigen Nachbarn entspricht
der gespeicherte Fehler exakt Float32-Rohdistanz minus gespeicherter
E57-Distanz (maximale numerische Abweichung 0 m, Toleranz weiterhin 1e-8 m).
Fehlende und nicht angeforderte Zellen enthalten keine Referenzdistanz oder
Fehlerwerte; nur nicht angeforderte Zellen besitzen keinen Rohwert.

Reproduktion: `python scripts/check_window_reports.py` und
`python -m unittest discover -s scripts -p test_check_window_reports.py`.
Alle sechs Berichte bestanden; zwei Tests bestanden, darunter vier
Gegenproben mit Fehler +1 mm, Referenzwert an Fehlstelle, verfälschtem
Anforderungsstatus und NaN an gültiger Nachbarposition. Nur Speicherkopien
wurden verfälscht. Originalberichte und bestehende Analysen bleiben erhalten.
Geprüft ist die interne Rechnung, keine unabhängige E57-Nachbarzuordnung,
keine Koordinatenquantisierung und keine kalibrierte Geometrie.

Nächster kleiner Schritt: unabhängige Positionen für die Quantisierungsprüfung
über Entfernung und Elevation vorab festlegen, bevor weitere E57-Werte gelesen werden.

## Statistikzähler am 03.12.2026

Ergänzende Prüfung derselben sechs Berichte: alle 360 Zähler in 120 Fenstern
stimmen mit den Einzelwerten überein. `paired_neighbors` zählt gültige Nachbarn,
`neighbors_at_least_10mm` deren absolute Fehler >= 0,01 m und
`large_neighbors_same_sign_as_center` darunter Fehler mit positivem Produkt
aus Mittelpunkt- und Nachbarfehler. Der Mittelpunkt selbst wird nicht gezählt.
Die bestehende Rust-Definition in `reference_windows.rs` dient als Datenvertrag.

Reproduktion mit den beiden oben genannten Befehlen. Drei Tests bestanden,
darunter neun Statistik-Verfälschungen (je Zähler +1, boolescher Wert, Text)
und die vier bisherigen Nachbar-Verfälschungen. Nur Speicherkopien verändert.
RMS, Kantenzähler und Variationssummen werden durch diese Ergänzung nicht geprüft.
Keine unabhängige Geometrieprüfung oder Exportfreigabe.

Aktueller nächster kleiner Schritt gemäß Arbeitsstand: Probe-Reader an die
fixierte Stichprobeneingabe anbinden und XYZ sowie Attributtypen separat übernehmen.

## Nachbar-RMS am 03.12.2026

Alle 120 gespeicherten Werte `neighbor_error_rms_m` aus den sechs Berichten
entsprechen exakt der Quadratwurzel des Mittelwerts der quadrierten gültigen
Nachbarfehler. Mittelpunkt und Fehlstellen gehen nicht ein. Maximale Abweichung:
0 m, Prüftoleranz weiterhin 1e-8 m. Ohne gültige Nachbarn muss der Wert null sein.

Reproduktion mit den beiden oben genannten Befehlen. Fünf Tests bestanden,
einschließlich sieben RMS-Verfälschungen (+1 mm, negativ, null, boolescher Wert,
Text, NaN, Unendlich). Ein synthetisch isolierter Mittelpunkt bestätigt den
Nullfall und weist einen numerischen Nullwert ohne Nachbarn ab. Ausschließlich
Speicherkopien verändert. Kantenzähler und Variationssummen bleiben ungeprüft;
keine unabhängige Geometrieprüfung oder Exportfreigabe.

Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Eingabe.

## Kantenzähler am 03.12.2026

Alle 120 Werte `paired_edges` in den sechs vorhandenen Berichten reproduziert.
Gezählt werden horizontale und vertikale Kanten zwischen positiven endlichen
Roh-/Referenzpaaren, jeweils einmal. Anders als beim Nachbar-RMS ist der
Mittelpunkt enthalten. Definition mit `reference_windows.rs` abgeglichen.

Reproduktion mit den beiden oben genannten Befehlen: sechs Berichte und sieben
Tests bestanden. Vier Zähler-Verfälschungen abgewiesen; vollständiges Raster
(40 Kanten), innere Fehlstelle (36), Eckfehlstelle (38) und leeres Referenzraster
(0) geprüft. Null, nichtpositive/nichtendliche Werte und boolesche Werte werden
als Kantenendpunkte ausgeschlossen. Originalberichte unverändert.
Variationssummen bleiben ungeprüft; keine unabhängige Geometrieprüfung oder
Exportfreigabe. Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.

## Variationssummen am 03.12.2026

Alle 240 Werte `raw_total_variation_m` und `reference_total_variation_m` in
120 Fenstern der sechs Berichte exakt reproduziert: maximale Abweichung 0 m,
Prüftoleranz weiterhin 1e-8 m. Summiert werden absolute Distanzdifferenzen
über dieselben positiven endlichen horizontalen/vertikalen Kanten, jeweils
einmal und einschließlich Mittelpunkt. Kurze Rohdezimalwerte werden vorher
als Float32 rekonstruiert. Definition mit `reference_windows.rs` abgeglichen.

Reproduktion: `python scripts/check_window_reports.py` und
`python -m unittest discover -s scripts -p test_check_window_reports.py`.
Sechs Berichte und neun Tests bestanden. 14 Verfälschungen der beiden Summen
abgewiesen; zentrale Stufen mit vier Kanten, zentrale Fehlstelle und leeres
Referenzraster synthetisch geprüft. Ohne Kanten ist die Variation numerisch null.
Nur Speicherkopien verändert; Originalberichte unverändert. Keine neue
Rohdaten-/E57-Lesung, unabhängige Geometrieprüfung oder Exportfreigabe.
Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Eingabe.

## Anschlussprüfung des vorhandenen Readers am 04.12.2026

Der Ausgangsvergleich wurde reproduziert: sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m; Nachbar-, RMS-
und Variationsrestabweichung jeweils 0 m. Die folgende Prüfung betrifft den
vorhandenen Quellcode, keine neue E57-Lesung.

`crates/rtc360-core/examples/occupancy_window_probe.rs` ist ein Ausgangspunkt,
aber noch kein passender Callback für `scripts/sample_probe_results.py`:

| Gegenstand | Vorhandener Fensterleser | Erforderlicher Einzelpositionsleser |
| --- | --- | --- |
| Eingabe | `windows[].sample`, Quelle wird für `inspect_setup_raster` geöffnet | Geprüfte `samples[]` mit vorhandenen `e57_row`/`e57_column`; keine 5×5-Erweiterung |
| Auswahl | `keys` bildet 25 Nachbarn ab und lehnt Raster-/Hemisphärenränder ab | Jede festgelegte Einzelposition einschließlich Randpositionen erhalten |
| Ausgabe | Ergänzter Fensterbericht mit zwei 5×5-Matrizen | `cells` mit Rasterindizes, `status`, `reference_xyz_m` sowie separate `xyz_attribute_types` |
| Fehlende Zellen | Vorbelegung mit `missing` im Fensterbericht | Nicht gelesene Zellen aus `cells` auslassen; `merge_probe_results` ergänzt `missing` |
| Metadaten | `cloud.prototype` dient Attributsuche und numerischer Decodierung | XYZ-Typ, Grenzen und gegebenenfalls Skalierung separat aus dem Prototyp übernehmen |
| Statusprüfung | Nur Fenstermittelpunkte gegen Auswahl geprüft | `merge_probe_results` prüft den Status jeder ursprünglichen Stichprobe |

Bereits wiederverwendbar sind der rohe E57-Lesepfad ohne Posenanwendung,
Attributsuche, Rasterindexprüfung, Erkennung doppelter angeforderter Zellen und
Prüfung der gelesenen Datensatzanzahl gegen `cloud.records`. Diese Eigenschaften
sind hier durch Quellcodesichtung festgestellt; ein synthetischer Datei-Roundtrip
für den neuen Einzelpositionsleser fehlt weiterhin. Die vorhandenen zwei Tests
im Fensterbeispiel prüfen Float64-JSON-Erhalt und Fensterabbildung, keine E57-Datei.

Die Python-Seite prüft die Übergabe vor dem Callback und ordnet Resultate wieder
in ursprünglicher Stichprobenreihenfolge zu. Sie ist mit synthetischen Zellen und
Typmetadaten getestet. Ein bloßer Aufruf des bisherigen Fensterprogramms würde
diesen Vertrag nicht erfüllen. Eingabe-Hashes belegen weiterhin ausschließlich
die fixierten Berichte, nicht die Herkunft gelesener E57-Zellen.

Genau ein nächster kleiner Schritt: einen Rust-Einzelpositionsleser mit separaten
XYZ-Typmetadaten an einer synthetischen E57-Datei testen. Die kleine Datei soll
angeforderte gültige und ungültige Zellen, eine fehlende Position sowie eine
nicht angeforderte Zelle enthalten; Anfrage- und Dateireihenfolge sollen abweichen.
Zu prüfen sind unveränderte scannerlokale XYZ trotz nichttrivialer Scanpose,
exakte Auswahl und Typmetadaten einschließlich skalierter Integergrenzen.
Der Python-Prozessadapter und vollständige Lesungen der drei realen Referenzen
bleiben anschließend offen. Weder Quantisierung noch kalibrierte Geometrie oder
Exportfähigkeit sind mit dieser Anschlussprüfung nachgewiesen.
