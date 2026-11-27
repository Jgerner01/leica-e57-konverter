<!-- Zweck: Unbekannte Blockcodierung und unabhaengige JPEG-XR-Gegenpruefung dokumentieren.
Hardware: RTC360 / Windows-PC. Autor: Codex fuer Johann Gerner. -->
# Decoder-Gegenprüfung und Stand der Block-2-Analyse

Stand: 11.11.2026.

## Unabhängige Gegenprüfung des Distanzdecoders

Der bestehende Rust-Decoder `openreadout-jpegxr 0.4.0` wurde mit dem Windows-Decoder über WPF `WmpBitmapDecoder` verglichen. Der Windows-Decoder erhält ausschließlich den durch den SCV6-Header begrenzten JPEG-XR-Block. Es findet keine Farb- oder Pixelformatkonvertierung statt: Erwartet wird ausdrücklich `Gray32Float` mit identischen Rasterdimensionen. Der Rust-Vergleichsexport schreibt sämtliche Rohdistanzen als little-endian Float32, einschließlich negativer Werte und Nullwerte.

| Standpunkt | Slice-Index | Raster | Verglichene Float32-Werte | Unterschiedliche Bitmuster |
|---|---:|---:|---:|---:|
| Job 006 / 001 | 0 | 500 × 16.666 | 8.333.000 | 0 |
| Job 006 / 005 | 1 | 500 × 16.666 | 8.333.000 | 0 |
| Job 006 / 009 | 1 | 500 × 16.666 | 8.333.000 | 0 |
| E57-Test / 001 | 20 | 167 × 16.666 | 2.783.222 | 0 |
| **Summe** | | | **27.782.222** | **0** |

Die ersten drei Slices enthalten jeweils den größten zuvor gefundenen Distanzfehler des betreffenden Standpunkts. Zusätzlich wurde der kürzere letzte Slice des neuen Referenzdatensatzes geprüft. Nicht nur numerische Werte, sondern sämtliche 32-Bit-Muster und die SHA-256-Hashes der vollständigen Rohdatenraster stimmen überein. In diesen vier Rastern wurden keine nicht endlichen Werte gefunden. Verwendetes Windows-Build: `10.0.22631.0`.

Damit lassen sich die beobachteten großen Distanzabweichungen in diesen Slices nicht durch eine unterschiedliche JPEG-XR-Decodierung zwischen den beiden Implementierungen erklären. Das beweist weder, dass der JPEG-XR-Block allein alle endgültigen Messinformationen enthält, noch dass die nachfolgende Geometrie-/Kalibrierverarbeitung vollständig ist. Eine allgemeine Bestätigung aller möglichen JPEG-XR-Varianten folgt ebenfalls nicht daraus.

Berichte mit Dateipfaden und Hashes: [001](wic-decoder-001.json), [005](wic-decoder-005.json), [009](wic-decoder-009.json), [kurzer letzter Slice](wic-decoder-e57-last.json).

```powershell
cargo build -p rtc360-core --example range_decoder_probe --release --target-dir C:/rust-target/leica-e57-konverter
& tools/compare_wic_decoder.ps1 -Scan '<vollständiger Pfad zur .scan-Datei>'
```

Der Vergleich erzeugt eine eindeutig benannte temporäre Rohdatei innerhalb `C:/rust-target/leica-e57-konverter/decoder-probe`, überschreibt keine bestehende Datei und entfernt seine temporäre Datei anschließend. Der Vergleichscode prüft vorab, dass eine absichtlich unterschiedliche Float32-Probe erkannt wird. Windows WIC wird nur für diese Forschungsprüfung benötigt und nicht als neue Abhängigkeit in den Konverter eingebaut.

## Erweiterte Strukturprüfung von Block 2

`tools/probe_block2_families.py` prüft 730 konkret definierte Hypothesen je Zeile:

- Rice-Codes mit festen Restbreiten 0–8 sowie mehreren aus Block-4-Nibbles abgeleiteten Breiten; Rest vor oder nach dem unären Präfix.
- Exp-Golomb- und Elias-Delta-Längenschemata.
- Gruppen von 4 bis 256 Werten mit 4-, 5-, 6- oder 8-Bit-Breitenkopf, mit oder ohne Byteausrichtung beziehungsweise vollständig aufgefüllter letzter Gruppe.
- PackBits-Längenstruktur.

Die Bitvarianten prüfen MSB-/LSB-Reihenfolgen und beide unären Stopbits. Als Wertanzahl werden das vollständige Zeilenraster sowie die gesetzten Bits der bekannten Block-0-Maske untersucht. Die Probe beginnt jeweils am Blockanfang und begrenzt die untersuchten Präfix-/Wertbreiten auf 31 Bits. Am Ende werden höchstens sieben beliebige Paddingbits zugelassen, keine ganzen Restbytes.

Aus jedem der drei Standpunkte wurden die Zeilen der drei größten Distanzfehler und ihre jeweils angrenzende Kontrollzeile ausgewählt. Die 18 untersuchten Zeilen sind unterschiedlich. **Keine Hypothese passt zu einer dieser Zeilen vollständig** (13.140 Zeilen-/Hypothesenkombinationen). Dateipfad, globale Zeile, Blocklänge und SHA-256 des untersuchten Blocks stehen im [Ergebnisbericht](block2-family-probe.json).

Das Ergebnis widerlegt ausschließlich diese konkreten Layouts und Parameterbereiche. Es schließt Varianten mit einem zusätzlichen Header, anderem Prädiktor, anderer Wertanzahl, größerer Wortbreite oder anderer Codierung nicht aus. Angrenzende Kontrollzeilen sind keine zufällig ausgewählten oder unabhängigen Referenzen. Eine Beziehung zwischen Block 2 und den Distanzextremen ist damit weiterhin nicht nachgewiesen.

```powershell
python tools/probe_block2_families.py docs/range-analysis/range-outliers-001.json docs/range-analysis/range-outliers-005.json docs/range-analysis/range-outliers-009.json
python -m unittest discover -s tools -p 'test_probe*.py' -v
```

Neun Python-Tests bestanden. Sie prüfen bekannte synthetische Codewörter, Bitreihenfolge, Gruppenenden, Padding, Präfixgrenzen und abgeschnittene Daten. Der neue Rust-Vergleichsexport besteht Release-Build, Clippy und Formatprüfung. Der produktive Datenkern wurde durch diese Werkzeuge nicht verändert; der bisherige Stand von 36 Kern-/Integrationstests bleibt bestehen. Keine Korrektur oder Exportfreigabe wurde vorgenommen.
