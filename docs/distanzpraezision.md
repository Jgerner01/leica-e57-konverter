<!-- Zweck: Gespeicherte Float-Praezision von der Ursache grosser Distanzabweichungen trennen.
Hardware: RTC360 / Windows-PC. Autor: Codex fuer Johann Gerner. -->
# Gespeicherte Distanzpräzision

Stand: 11.11.2026. Untersucht wurden die Header aller 189 Scan-Dateien des Jobs 006 und aller 21 Scan-Dateien des Referenzfalls `D:\E57-Test`.

## Befund an allen 210 Dateien

Der JPEG-XR-Bildstrom wird über den IFD-Eintrag `0xBCC0` adressiert. Die Probe begrenzt alle Lesezugriffe auf den im SCV6-Header ausgewiesenen Distanzblock und kontrolliert die Übereinstimmung der Rasterdimensionen. Sie unterstützt ausdrücklich nur das beobachtete ungekachelte einkanalige Float32-Profil ohne Fenster oder Alpha; andere Varianten führen zum Fehler.

| Feld | Beobachtung in sämtlichen Dateien |
|---|---|
| Ausgabeformat | Einkanaliges Float32 |
| Gespeicherte Mantissenbreite | 13 Bits |
| Exponenten-Bias | 4 |
| Frame-Quantisierungsindizes DC / LP / HP | 0 / 0 / 0 |
| Trim-Flexbits-Flag | false |
| Scaled-Flag | false |
| Frequency-Mode | true |
| Overlap | 1 |
| Orientierung | 0 |

Die Feldinterpretation wurde mit der lokal installierten Decoderimplementierung `openreadout-jpegxr 0.4.0`, insbesondere `header.rs` und `output.rs`, abgeglichen. Deren Float-Ausgabe verschiebt die gespeicherten Mantissenbits in das 23-Bit-Mantissenfeld von IEEE Float32. Die native Float32-Ausgabe bedeutet daher nicht, dass die ursprüngliche Datei auch 23 frei belegte Mantissenbits speichert. Für normale positive Werte kommt zur gespeicherten Mantisse das implizite führende Bit hinzu.

## Entfernungsabhängige darstellbare Stufen

Bei 13 Mantissenbits beträgt der Abstand benachbarter positiver Normalzahlen innerhalb eines Exponentenbereichs `2^(Exponent − 13)` Meter. Der Exponent ist dabei der binäre Exponent des ausgegebenen Distanzwerts, nicht der gespeicherte Bias.

| Beispielentfernung | Darstellbarer Schritt [mm] |
|---|---:|
| 1 m | 0,122070 |
| 5 m | 0,488281 |
| 10 m | 0,976563 |
| 20 m | 1,953125 |
| 50 m | 3,906250 |
| 100 m | 7,812500 |

Das sind Darstellungsabstände, keine zugesicherte Messgenauigkeit und keine vollständige Fehlerschranke für die Aufnahme- oder Verarbeitungskette.

## Test der reinen Rundungshypothese

Für jeden der zuvor gespeicherten 60 Distanzextremfälle wird die E57-Referenzdistanz zwischen den unmittelbar unteren und oberen mit 13 Mantissenbits darstellbaren Distanzen eingeordnet. Wenn allein das Runden oder Abschneiden der Referenzdistanz auf diese Darstellung den Rohwert erzeugt hätte, müsste der Rohwert einem dieser beiden Nachbarn entsprechen. An Exponentengrenzen wird der Schritt aus der Referenzdistanz selbst bestimmt.

**Keiner der 60 Rohwerte liegt in diesem Rundungsintervall.** Die beobachteten Abweichungen entsprechen etwa **15,08 bis 107,68 darstellbaren Schritten**. Die Schritte betragen in diesen Fällen 0,976563 bis 7,812500 mm. Bei sämtlichen 60 Rohwerten sind die zehn unbenutzten unteren Bits des Float32-Mantissenfelds null, wie bei der angegebenen Speicherung zu erwarten.

Damit erklärt die begrenzte Mantissenbreite allein die großen Distanzabweichungen nicht. Die Untersuchung gilt für die gezielt ausgewählten Extremfälle; sie quantifiziert nicht den Rundungsanteil an allen übrigen Punkten. Ebenso unterscheidet sie nicht zwischen unbekannten Zusatzinformationen, einer Vorverarbeitung vor dem Speichern, einer Verarbeitung beim Leica-Export oder anderen noch unbestätigten Ursachen. Die Quantisierungsindizes und Flags werden dokumentiert, aber nicht als Beweis für eine insgesamt verlustfreie Messwertkette ausgegeben.

## Reproduktion

```powershell
python tools/probe_range_precision.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\E57-Test\RTC360Store\Job 001-HgKx' --neighborhoods docs/range-analysis/range-outliers-001.json docs/range-analysis/range-outliers-005.json docs/range-analysis/range-outliers-009.json
python -m unittest discover -s tools -p 'test_probe*.py' -v
```

[Vollständiger Ergebnisbericht mit allen Headern und Einzelfällen](range-precision.json). 13 Python-Tests bestanden, darunter Headerabbruch, nicht unterstützte Varianten, ungültige Mantissenbreiten und Rundung unmittelbar an einer Exponentengrenze. Der Rust-Datenkern und die Messwerte wurden nicht verändert.

Nächster zielführender Vergleich ist das lokale E57-Distanzraster an denselben Extremstellen: Bislang wurde nur der E57-Mittelpunkt gegen eine vollständige Rohdaten-Nachbarschaft geprüft. Paarweise Nachbarschaften können Veränderungen an Steigungen oder Tiefensprüngen genauer eingrenzen, ohne eine Filterung vorwegzunehmen.
