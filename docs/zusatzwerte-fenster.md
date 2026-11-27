<!-- Zweck: Zusatzwerte mit der E57-Anwesenheit und Distanzfehlern vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Zusatzwerte in Extrem- und Kontrollfenstern

Stand: 26.11.2026. Die 60 Extremfenster und 60 distanzähnlichen Kontrollfenster wurden um die Zusatzwerte jeder angeforderten Rasterzelle ergänzt. Grundlage sind die bereits vollständig gelesenen E57-Fensterberichte; die E57-Dateien wurden für diesen Schritt nicht erneut gelesen.

## Vorgehen

`tools/probe_window_attributes.py` liest die Zeilenverzeichnisse der Originaldateien über `inspect-rows` und anschließend nur die benötigten Blöcke 0, 1, 3 und 4. Bitmaske (LSB zuerst), Sparse-Bytes, Anzahl/Wert-RLE und Nibbles (oberes zuerst) folgen denselben Strukturregeln wie der Rust-Kern. Alle 120 gespeicherten Mittelpunkttripel aus Sparse-, RLE- und Nibble-Wert stimmen mit der neuen Auswertung überein.

Überlappende Zellen werden je Standpunkt und Auswahl nur einmal gezählt; widersprüchliche Überlappungen führen zum Fehler. Mittelpunkte sind eingeschlossen. `not_requested` wird ausgeschlossen und nicht als fehlender E57-Punkt gewertet. Angeforderte, aber fehlende und vorhandene ungültige E57-Zellen bleiben getrennt. In diesen Berichten gibt es keine angeforderten ungültigen E57-Zellen.

Die Auswertung umfasst **2.975 eindeutige Zellen**, davon **699 fehlend** und **2.276 gültig vorhanden**. Genau eine fehlende Zelle hat eine nicht positive Rohdistanz. Quellberichte und gelesene Zusatzblöcke sind im [JSON-Bericht](window-attributes.json) mit SHA-256 dokumentiert; er enthält auch die Einzelzellen und Verteilungen je Standpunkt. Die Hashes identifizieren die ausgewerteten Daten, ersetzen aber keine erneute Referenzprüfung.

## Auffälliger Zusammenhang mit Block 4

| Auswahl / E57-Status | Nibble 2 | Nibble 4 | Nibble 6 | Summe |
|---|---:|---:|---:|---:|
| Extremfenster, fehlend | 196 | 147 | 143 | 486 |
| Extremfenster, vorhanden | 0 | 912 | 82 | 994 |
| Kontrollfenster, fehlend | 79 | 107 | 27 | 213 |
| Kontrollfenster, vorhanden | 0 | 1.252 | 30 | 1.282 |

**Alle 275 Zellen mit Nibble 2 fehlen in der Referenz.** Damit sind 39,3 % der fehlenden Zellen dieser Auswahl erfasst. Die übrigen 424 fehlenden Zellen haben Nibble 4 oder 6. Umgekehrt sind 2.164 Zellen mit Nibble 4 und 112 mit Nibble 6 gültig vorhanden.

Das ist ein beobachteter Zusammenhang, noch keine bestätigte Bedeutung des Nibbles und keine allgemeingültige Exportregel. Die Fenster wurden gezielt nach Distanzfehlern und passenden Kontrollen ausgewählt; benachbarte Zellen sind nicht unabhängig. Es wurden keine Punkte gelöscht oder Messwerte korrigiert.

## Bitmaske, Sparse- und RLE-Werte

Ein gesetztes Maskenbit liegt bei 366/699 fehlenden und 1.802/2.276 vorhandenen Zellen vor. Somit bedeutet weder ein gesetztes noch ein nicht gesetztes Bit allein E57-Anwesenheit. Ein fehlendes Sparse-Byte bleibt von einem Bytewert null unterscheidbar. Die beobachteten Sparse-Werte überlappen zwischen den Gruppen; die vollständigen Häufigkeiten stehen im JSON-Bericht.

RLE-Wert 0 tritt bei 690/699 fehlenden und 2.273/2.276 vorhandenen Zellen auf. Er trennt die Gruppen ebenfalls nicht. Andere RLE-Werte sind zu selten, um hier eine belastbare Semantik abzuleiten.

Bei gültigen Punkten mit mindestens 10 mm absolutem Distanzfehler haben 650 Zellen Nibble 4 und 66 Nibble 6; alle 716 besitzen RLE-Wert 0. In den Extremfenstern sind die 60 ausgewählten Mittelpunkte dabei enthalten, in den Kontrollfenstern unterschreiten die Mittelpunkte bereits durch die Auswahl 1 mm. Diese Fehlerhäufigkeiten sind deshalb keine allgemeine Qualitätsbewertung der Zusatzwerte.

## Prüfung und Reproduktion

```powershell
python tools/probe_window_attributes.py
python -m unittest discover -s tools -p 'test_probe*.py' -v
```

17 Python-Tests bestanden, davon vier neue Prüfungen für Sparse-Nullwerte und Padding, Bit-/Nibble-Reihenfolge, beschädigte Blöcke, überlappende Rasterzellen, Statusunterscheidung und die inklusive 10-mm-Schwelle. Der Rust-Kern wurde nicht geändert; seine Tests wurden in diesem Schritt nicht erneut ausgeführt.

Nächster Schritt: Den Zusammenhang zwischen Nibble 2 und fehlenden E57-Punkten an einer räumlich verteilten, nicht anhand von Distanzextremen ausgewählten Rohdatenstichprobe prüfen. Dabei auch Nibble 4/6 und Kombinationen mit Maske/RLE untersuchen. Erst danach lässt sich entscheiden, ob daraus eine belastbare Auswahlregel folgt. Block 2, Kalibrierung, RGB und Panoramen bleiben offen.
