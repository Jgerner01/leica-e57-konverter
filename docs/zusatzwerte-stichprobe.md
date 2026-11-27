<!-- Zweck: Nibble-/E57-Zusammenhang ohne Auswahl nach Distanzextremen prüfen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Räumlich verteilte Zusatzwertstichprobe

Stand: 26.11.2026. Nach dem [Fenstervergleich](zusatzwerte-fenster.md) wurde eine neue Auswahl untersucht: **10.080 Rohdatenpositionen** aus den Standpunkten 001, 005 und 009, jeweils über alle 21 Slices und beide Hemisphären verteilt.

## Auswahl und Grenzen

Je Slice werden die Mittelpunkte von fünf gleich großen Zeilenintervallen gewählt, je Zeile die Mittelpunkte von 32 Spaltenintervallen. Das ergibt 3.360 Positionen je Standpunkt. Die Auswahl steht vor dem E57-Lesen fest und verwendet weder Distanzfehler, Nibbles, Masken noch Referenzanwesenheit. Sie ist nicht zufällig. Der kürzere letzte Slice erhält dieselbe Anzahl wie jeder volle Slice; die Ergebnisse sind deshalb keine flächengewichtete Gesamtstatistik.

Der Rust-Probe liest die vorhandenen Zusatzblockdecoder und kontrolliert die Zeilenmetadaten. Er verwendet die bisher geprüfte direkte Hemisphärenzuordnung, kontrolliert die E57-Rastergrenzen und liest alle **172.294.382 Referenzdatensätze**. Doppelte Referenzindizes an angeforderten Positionen führen zum Fehler. Vorhandene ungültige und vollständig fehlende Zellen bleiben getrennt. Es gab hier keine vorhandenen ungültigen Stichprobenzellen.

Die Rohdistanzbilder werden in dieser Probe **nicht decodiert**. Fehlende Echos und eine spätere Punktentfernung lassen sich damit noch nicht unterscheiden. Auch die Distanzgenauigkeit wird hier nicht erneut bewertet. Es handelt sich um eine andere Auswahl aus denselben drei Standpunkten, nicht um eine Prüfung an neuen Geräten oder unabhängigen Aufnahmen.

## Ergebnis

| Nibble | Gültig im E57 | Fehlend im E57 | Vorhanden, ungültig |
|---|---:|---:|---:|
| 2 | 0 | 5.680 | 0 |
| 4 | 3.454 | 810 | 0 |
| 6 | 2 | 130 | 0 |
| 12 | 0 | 3 | 0 |
| 13 | 0 | 1 | 0 |
| **Summe** | **3.456** | **6.624** | **0** |

**Nibble 2 kommt auch in dieser Auswahl ausschließlich bei fehlenden E57-Positionen vor.** Es erfasst 85,7 % der fehlenden Positionen dieser Stichprobe. Weitere 944 Positionen fehlen trotz anderer Nibble-Werte. Die vier Fälle mit Nibble 12/13 reichen für eine allgemeine Aussage nicht aus.

Alle 5.680 Positionen mit Nibble 2 haben hier ein nicht gesetztes Maskenbit, also kein Sparse-Byte. Das unterscheidet sich von den zuvor ausgewählten Fehlerfenstern, in denen auch gesetzte Maskenbits bei Nibble 2 vorkommen. Daraus folgt insbesondere nicht, dass Nibble 2 allgemein identisch mit einem nicht gesetzten Maskenbit wäre.

Auch kombinierte Zusatzwerte trennen die Anwesenheit nicht vollständig: Bei Nibble 4, gesetzter Maske und RLE 0 sind 2.762 Zellen gültig vorhanden und 627 fehlen. Bei Nibble 4, nicht gesetzter Maske und RLE 0 sind es 691 vorhandene und 162 fehlende Zellen. Eine einfache Regel aus diesen drei Werten erklärt die Referenzauswahl somit nicht vollständig.

Die [Zusammenfassung](attribute-presence-summary.json) enthält Verteilungen je Standpunkt und Hemisphäre sowie Kombinationen aus Nibble, Maske und RLE. Die Einzelberichte [001](attribute-presence-001.json), [005](attribute-presence-005.json) und [009](attribute-presence-009.json) enthalten sämtliche ausgewählten Rasterpositionen und Sparse-Werte; ihre SHA-256-Hashes stehen in der Zusammenfassung.

## Umsetzung und Prüfung

Neue eigenständige Rust-Probe: `crates/rtc360-core/examples/attribute_presence_probe.rs`. Der produktive Konverter wurde nicht verändert. Bestehende Ausgabedateien werden durch die Probe nicht überschrieben.

```powershell
cargo build --offline --release -p rtc360-core --example attribute_presence_probe --target-dir target
$probeInput = Get-Content docs/control-analysis/transfer-setup-001.json -Raw | ConvertFrom-Json
& target/release/examples/attribute_presence_probe.exe $probeInput.source $probeInput.reference docs/attribute-presence-001-neu.json
python scripts/summarize_attribute_presence.py
```

Die Zusammenfassung liest die drei ursprünglichen Dateien `attribute-presence-001/005/009.json`. Für einen neuen vollständigen Vergleich alle drei Standpunkte in einem gesonderten Arbeitsstand erzeugen und die Eingabepfade entsprechend anpassen.

Validierung: 37 Rust-Kerntests, vier Integrationstests und zwei neue Probe-Tests bestanden (**43 insgesamt**). Die neuen Tests prüfen die feste Rasterauswahl einschließlich des kurzen letzten Slices, Hemisphärenzuordnung und ungültige Rasterindizes. Release-Build, Clippy für die Probe mit `-D warnings`, Workspace-Formatprüfung und Python-Syntaxprüfung erfolgreich.

## Nächster Schritt

**Nachtrag 26.11.2026:** Die Rohdistanzen wurden inzwischen ergänzt. 6.498 fehlende Positionen sind positiv, 126 negativ. Ergebnisse und Prüfung: [Rohdistanzbericht](zusatzwerte-rohdistanzen.md).

An denselben festgelegten Positionen die Rohdistanzen ergänzen und die Anwesenheitsstatistik getrennt für positive, nicht positive und nicht endliche Werte berechnen. Insbesondere die 810 fehlenden Positionen mit Nibble 4 sind zu untersuchen. Erst danach lässt sich die Zusatzwertwirkung von fehlenden Echos besser trennen. Keine Filterregel, keine empirische Messwertkorrektur und keine Exportfreigabe wurden eingeführt.

Der parallel ausgeführte [Quellenabgleich](parser-quellenabgleich.md) zum zugesandten Text ergab keine zugängliche originale SDK-Kalibrierungsformel, die diesen Schritt ersetzen würde.
