<!-- Zweck: Start und Entwicklungsstand. Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner. -->
# RTC360 → E57

Native Rust-Oberfläche für den geplanten Leica-unabhängigen Konverter nach Autodesk ReCap.

## Aktueller Stand

**15.12.2026, Build 4:** Neu: Panorama (2:1) als 16-Bit-TIF exportieren und E57 mit RGB-Farben aus einem Panorama (TIF) – vorläufig, unkalibriert, kein Panorama aus IMG-Rohdaten ([Details](docs/exportbuttons.md)).

Build 3: Drei Exportbuttons: E57-Testexport echter Scandaten,
Bildexport mit HDR-Option und direkter Scandatenexport als RGB-CSV.
Standardmäßig 100.000 Punkte je Standpunkt für E57/RGB; das Limit ist abschaltbar.
RGB benötigt genau einen markierten Standpunkt und dessen ausgerichtetes
2:1-Panorama. [Bedienung und Testgrenzen](docs/exportbuttons.md).

Separater Bildexport in Oberfläche und CLI, Extraktion
von JPEG-LS-/HDR-EXR-Nutzdaten, IMG-Rasterdecoder sowie vorläufige RGB-Zuordnung
aus einem ausgerichteten 2:1-Panorama zu scannerlokalen XYZ-CSV-Punkten.
Direktes IMG-Demosaicing, hochauflösendes Panorama-Stitching und HDR-Fusion sind
noch offen. Anleitung und Bibliotheksrecherche: [Bilder, RGB und HDR](docs/bilder-rgb-panorama.md).

Projektordner öffnen, Standpunkte suchen/auswählen, referenzierte Dateien prüfen, Metadaten und vorhandene Projektpositionen anzeigen. Das Einlesen läuft im Hintergrund. Ein Prüfprotokoll zeigt fehlende Dateien und ungültige Positionen.

**Noch kein kalibrierter RTC360-Export:** Der E57-Button schreibt echte Rohpunkte
mit unkalibrierter Winkelumrechnung und XML-Tilt, Intensität und Roh-Rasterindizes.
RGB und Panoramen werden nicht in die E57 eingebettet. Die HDR-Option exportiert
vorhandene EXR-Nutzdaten und Belichtungspläne, berechnet aber keine neue HDR-Fusion.

Neu: `decode-scan` decodiert die echten JPEG-XR-Distanzraster als Float32 und die JPEG-Intensitätsraster als 8-Bit-Grauwerte. Die CLI liefert eine Statistik, der Kern erhält sämtliche Rasterpositionen einschließlich negativer und nicht endlicher Werte. Winkelumrechnung und Kalibrierung sind weiterhin offen.

## Start

Der Testbuild liegt in `dist/Build-4/rtc360-desktop.exe`.

```powershell
cargo run -p rtc360-desktop --target-dir C:/rust-target/Konverter-E57
```

Im Dialog den Ordner auswählen, der `project.rtc360` enthält. Für die bereitgestellten Testdaten ist das `D:\3D-Scann Blaubeurer Tor\03.07.2026`.

Beim Öffnen eines Projekts wird dessen Unterordner `Exporte` als Ziel vorbelegt.
Jeder Export erstellt dort einen neuen eigenen Unterordner. Der Zielpfad ist änderbar.

Projektinventar als JSON:

```powershell
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- inspect 'D:\3D-Scann Blaubeurer Tor\03.07.2026'
```

`--target-dir C:/rust-target/Konverter-E57` hält Builddateien außerhalb des synchronisierten Projektordners, unabhängig von globalen Cargo-Einstellungen.

## Prüfungen

Verteilter Referenzvergleich über beide Hemisphären:

```powershell
cargo build --release -p rtc360-cli --target-dir C:/rust-target/Konverter-E57
C:/rust-target/Konverter-E57/release/rtc360-cli.exe compare-grid '<RTC360-Standpunktordner>' '<Referenz.e57>'
```

Der Befehl liest die E57 vollständig und vergleicht jeden 1.024. Datensatz gegen die Rohdaten. Er prüft beide Hemisphären, die alternative Zeilenrichtung der zweiten Hälfte und fünf Spaltenverschiebungen. Es ist eine Forschungsprüfung ohne Kinematikkorrektur, kein Export. Ergebnisse für `D:\E57-Test`: [Vergleichsbericht](docs/e57-test-vergleich.md).

`residual_diagnostics` zerlegt die Restabweichungen in radiale und seitliche Komponenten, gruppiert nach Entfernung/Höhenwinkel/Azimut und speichert die 20 größten Einzelfehler mit Rasterpositionen. Diese Diagnose nutzt nur die direkte Zuordnung ohne Pixelverschiebung und verändert keine Punkte.

`direction_diagnostics` vergleicht eine kleine feste Rotation mit einem spiegelwinkelabhängigen Tangentenmodell. Nur gerade Slice-Indizes dienen zur Anpassung, ungerade zur Prüfung. Koeffizienten und Fehler beider Gruppen bleiben sichtbar; die Anpassung wird nicht in den Export übernommen. Die Prüfslices stammen weiterhin aus demselben Standpunkt und ersetzen keine unabhängige Kalibrierprüfung.

Ein optionales drittes Argument bei `compare-grid` übernimmt das Profilmodell aus einem vollständigen Vergleichsbericht eines **anderen** Standpunkts. `frozen_external_profile` wird auf dem Zielstandpunkt unverändert geprüft; `fitted_on_current_setup: false` kennzeichnet die fehlende Neuanpassung. Die übrigen Modelle werden weiterhin separat am Zielstandpunkt angepasst. Der Berichtspfad und die tatsächlich verwendeten Koeffizienten werden protokolliert.

```powershell
python scripts/compare_transfer.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\3D-Scann Blaubeurer Tor\E57' docs/e57-test-direction-comparison.json --setups 001 005 009
```

Das Skript speichert Einzelvergleiche und eine Zusammenfassung mit Temperatur, Aufwärmzustand und den vollständigen XML-Kinematikparametern. Ein SHA-256-Wert über deren kanonische JSON-Darstellung prüft die Gleichheit der gespeicherten Parameter. Er bestätigt keine Gleichheit der temperaturabhängigen, wirksamen Kalibrierung. Befunde: [Übertragungsprüfung](docs/profil-uebertragung.md).

```powershell
C:/rust-target/Konverter-E57/release/rtc360-cli.exe inspect-outliers '<RTC360-Standpunktordner>' '<compare-grid-Bericht.json>'
```

Dieser Befehl untersucht für die gespeicherten größten Fehler ein 5×5-Rohdatenfenster sowie die zentralen Sparse-/RLE-/Nibble-Werte. Er lädt nur betroffene Slices. Fenster enden an Slice-Grenzen; fehlende oder nicht endliche Werte erscheinen als `null`. Die Ergebnisse ersetzen keine Punktzuordnung und lösen keine Filterung aus.

`compare-grid` speichert außerdem `largest_range_errors` (die 20 größten absoluten Distanzfehler unabhängig vom Richtungsfehler) und `range_error_distribution` mit Fehlerklassen und Anteilen an der Summe der quadrierten Distanzfehler. `inspect-range-outliers` untersucht diese separate Rangliste. Beide Umgebungsprüfungen liefern zusätzlich Median und mediane absolute Abweichung der positiven endlichen Nachbardistanzen ohne den Mittelpunkt. Es erfolgt keine Glättung. Ergebnisse: [Distanzfehleranalyse](docs/distanzfehler.md).

`compare-windows <Standpunktordner> <Vergleich.json>` ergänzt die E57-Nachbarschaften zu diesen 20 Distanzextremen. Die E57 wird vollständig durchlaufen; die Fenster werden in Rohdatenorientierung ohne Interpolation ausgegeben. Fehlende und ungültige Referenzpunkte bleiben unterscheidbar. Jeder Mittelpunkt wird gegen den gespeicherten Vergleich geprüft. Details: [Paarweiser Fenstervergleich](docs/fenstervergleich.md).

Neue `compare-grid`-Berichte enthalten zusätzlich distanzähnliche Kontrollpunkte mit Mittelpunktfehler unter 1 mm, ohne überlappende Fenster. `compare-control-windows` prüft diese mit derselben Auswertung; das Python-Skript unterstützt dafür `--controls`. Auswahlregeln, Reproduktion und Ergebnisse stehen im [Kontrollfenstervergleich](docs/kontrollfenster.md).

```powershell
python scripts/compare_reference_windows.py docs/range-analysis/transfer-setup-001.json docs/range-analysis/transfer-setup-005.json docs/range-analysis/transfer-setup-009.json
```

```powershell
python scripts/compare_transfer.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\3D-Scann Blaubeurer Tor\E57' docs/e57-test-direction-comparison.json --setups 001 005 009 --range-outliers --output docs/range-analysis/transfer-comparison.json
python scripts/summarize_range_errors.py
```

Die neuen Befehle `inspect-e57 <Datei>` und `compare-reference <erster Slice> <Referenzdatei>` untersuchen vorhandene Referenzexporte. Der Vergleich ist auf die ersten 100.000 Datensätze und eine vorläufige Hypothese für die erste Hemisphäre beschränkt. Ergebnisse für neun Standpunkte, Grenzen und Wiederholungsbefehl stehen im [Referenzvergleich](docs/referenzvergleich.md). Ein vollständiger kalibrierter Export ist damit noch nicht nachgewiesen.

SCV6-Container einer einzelnen Rohdatendatei prüfen:

```powershell
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- inspect-scan '<Pfad zur Datei.scan>'
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- decode-scan '<Pfad zur Datei.scan>'
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- inspect-raster '<Standpunktordner>'
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- inspect-rows '<Pfad zur Datei.scan>'
cargo run -p rtc360-cli --target-dir C:/rust-target/Konverter-E57 -- analyze-scan '<Pfad zur Datei.scan>'
```

Die Prüfung liest nur Header und Signaturen mit Datei-Seeks. Sie kontrolliert Rasterdimensionen und Blockgrenzen und meldet die noch uninterpretierten Restdaten. Sie bestätigt keine erfolgreiche Codec-Decodierung. Alle 189 Scan-Dateien des bereitgestellten Projekts bestehen diese Strukturprüfung. Befunde: [SCV6-Prüfbericht](docs/scv6-befunde.md).

`inspect-raster` prüft zusätzlich das gemessene XML-Raster, Winkelfenster, Drehsinn und die numerische Slice-Reihenfolge. Fehlende Dateien, Indexlücken, doppelte Indizes sowie abweichende Breiten oder Zeilensummen führen zum Fehler. Die gemeldeten Winkelschritte sind nominal; `geometry_verified` bleibt ausdrücklich `false`.

Der Bericht enthält außerdem das beobachtete Restblockpräfix: Kennung 40, zwei Ganzzahlfelder und vier rohe Float64-Werte. `trailing_raster_matches` zeigt den Vergleich der Ganzzahlfelder mit Zeilenoffset und Spaltenzahl; unbekannte Varianten ergeben `null`. Diese Metadaten sind noch keine bestätigte Winkel- oder Kalibrierungsformel.

`inspect-rows` liest sämtliche Zeilenköpfe im Restblock und liefert je Zeile die vier Float64-Rohwerte sowie Offset und Länge der fünf Nutzdatenblöcke. Der Parser prüft fortlaufende Zeilenindizes, Spaltenzahl, Blockgrenzen und den exakten Abschluss am Dateiende. Die Nutzdaten werden dabei nicht geladen. Bestätigt an 91.503 Zeilen aller 189 Originaldateien.

`analyze-scan` decodiert einen Slice und vergleicht Block 0 und 4 zeilenweise mit positiven, negativen, nullwertigen und nicht endlichen Distanzen. Der JSON-Bericht enthält Häufigkeitstabellen für beide Bit-/Nibble-Reihenfolgen. Er dient der Formatanalyse; es werden keine Punkte entfernt und keine Qualitätsklassen behauptet.

Zusätzlich expandiert der Kern Block 1 anhand der Bitmaske und Block 3 als Anzahl/Wert-Paare. Rasterpositionen und fehlende Sparse-Werte bleiben erhalten. `analyze-scan` prüft deren Struktur, zählt die RLE-Werte und vergleicht die Sparse-Bytes mit den JPEG-Intensitäten. Der verbleibende Block 2 ist noch nicht decodiert.

```powershell
cargo fmt --all -- --check
cargo test --workspace --target-dir C:/rust-target/Konverter-E57
cargo clippy --workspace --all-targets --target-dir C:/rust-target/Konverter-E57 -- -D warnings
```

Die synthetischen Tests decken fehlende Slices, XML-Fehler, Dateiverweise außerhalb eines Standpunkts sowie Posenvalidierung/-zuordnung ab. Sie bestätigen keine Messgenauigkeit.

## Quellen und nächste Schritte

Der [Anwesenheitsvergleich](docs/e57-anwesenheitsmuster.md) wertet 60 Fehlstellen-/Kontrollpaare aus. Die Vorabauswahl wird aus den Kontextberichten reproduziert. Die Kontrollen haben in 25 Paaren mehr, in 26 weniger und in neun gleich viele Nachbarn. Keine der geprüften alternierenden Masken passt exakt. Die vorhandenen Referenzkoordinaten zeigen ein relatives 1-mm-Raster; als Nächstes wird dieses an unabhängigen Positionen geprüft. Das ist noch kein Nachweis einer bestimmten Ausdünnung und keine Exportfreigabe.

Der [Winkel-/Umgebungsvergleich](docs/zusatzwerte-winkel-umgebung.md) umfasst alle 4.264 positiven Nibble-4-Positionen: 539 von 810 fehlenden Punkten liegen bei unkalibrierter Elevation −60° bis −45°, aber 721 Punkte dieses Bereichs bleiben erhalten. Nur 104 fehlende Fenster zeigen ≥10 cm Nachbarsprung. Als Nächstes werden lokale E57-Anwesenheitsmuster auf mögliche Ausdünnung geprüft; eine solche Verarbeitung ist noch nicht nachgewiesen.

Die [Rohdistanzprüfung der festen Stichprobe](docs/zusatzwerte-rohdistanzen.md) zeigt: 6.498 von 6.624 fehlenden E57-Positionen haben positive Rohdistanzen. Darunter sind alle 810 fehlenden Positionen mit Nibble 4. Das Ausschließen negativer Rohwerte allein erklärt die Referenzauswahl nicht; als Nächstes werden Winkel und lokale Umgebung untersucht.

Der [Zusatzwertvergleich](docs/zusatzwerte-fenster.md) ergänzt 2.975 eindeutige Zellen der Extrem- und Kontrollfenster. Die anschließende [räumliche Stichprobe](docs/zusatzwerte-stichprobe.md) prüft 10.080 vorab ausgewählte Positionen: Alle 5.680 Positionen mit Nibble 2 fehlen im E57, daneben fehlen 944 Positionen mit anderen Nibbles. Rohdistanzen wurden dabei noch nicht geprüft; fehlende Echos sind daher noch nicht von einer späteren Punktentfernung getrennt. Der [Quellenabgleich](docs/parser-quellenabgleich.md) zum genannten SDK-Header ergab keine neue bestätigte Kalibrierung.

Die [unabhängige Decoder-Gegenprüfung](docs/decoder-gegenpruefung.md) bestätigt bitgleiche Rohdistanzen zwischen Rust und Windows WIC für 27.782.222 Werte aus vier Slices. Die zusätzliche Block-2-Strukturprobe verwirft 730 konkrete Hypothesen an 18 ausgewählten Zeilen; der Inhalt von Block 2 bleibt ungeklärt.

Die [Präzisionsprüfung](docs/distanzpraezision.md) liest die JPEG-XR-Header aller 210 Dateien: durchgehend 13 gespeicherte Mantissenbits. Die 60 geprüften Distanzextreme weichen um 15–108 darstellbare Schritte ab und sind daher nicht durch einfache Rundung auf diese Mantissenbreite erklärbar.

Formatrecherche: [RTC360-Formatbeschreibung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/RTC360_FORMAT.md). Der Inventarlader wurde eigenständig anhand der Beschreibung und der bereitgestellten XML-Dateien erstellt. Die vollständige Planung steht in [Plan.md](Plan.md).

Nächste Schritte: Rohdaten- und Bilddecoder untersuchen, Geometriekorrekturen nachweisen, RGB/echte Panoramen integrieren und E57 in ReCap abnehmen. VIS-/Projektpositionen bleiben ein optionaler Modus, ohne Neuregistrierung.
