<!-- Zweck: Fehlende und vorhandene positive Nibble-4-Punkte nach Winkeln und Rohumgebung vergleichen.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Nibble 4: Winkel und lokale Rohdatenumgebung

Stand: 26.11.2026. Untersucht wurden alle **4.264 Nibble-4-Positionen** der unveränderten festen Stichprobe: 3.454 gültig im E57 vorhanden, 810 fehlend. Alle Mittelpunkte haben positive Rohdistanzen. Dies setzt die [Rohdistanzanalyse](zusatzwerte-rohdistanzen.md) fort.

## Methode

Die neue Probe `attribute_context_probe.rs` liest die 63 Slices erneut. Sie prüft jedes Mittelpunkt-Bitmuster gegen den vorherigen Bericht und ergänzt ein 5×5-Rohdistanzfenster sowie die vier Zeilenparameter. Die Winkel werden wie im bisherigen Vergleich als `az = p0 + Spalte × p2` und `el = p1 + Spalte × p3` berechnet. Aus der daraus gebildeten Einheitsrichtung folgen Richtungsazimut (von +X nach +Y, 0–360°) und Elevation (−90–90°). **Neigungs- und Kinematikkorrekturen fehlen hier bewusst; Winkel sind nur Diagnosegrößen.**

Die Auswertung vergleicht Gruppen nach 15°-Elevationsintervallen, 30°-Azimutintervallen, Slice und ursprünglicher Rasterspalte. Untergrenzen sind eingeschlossen, Obergrenzen ausgeschlossen. Die Stichprobe ist weiterhin systematisch und je Slice gleich gewichtet, keine Zufalls- oder Gesamtpunktstatistik.

Die Nachbarstatistik verwendet ausschließlich positive endliche Rohwerte und schließt den Mittelpunkt aus. Ein großer Sprung bedeutet: Mindestens ein Nachbar unterscheidet sich um mindestens 0,1 m vom Mittelpunkt. Diese Schwelle wurde für die Diagnose gesetzt; sie ist keine Leica-Filterregel und kein universeller Kantendetektor. Negative Werte bleiben in den gespeicherten Fenstern sichtbar; Grenzen/nicht endliche Werte erscheinen als `null`.

## Winkelverteilung

| Unkalibrierte Elevation | Vorhanden | Fehlend | Anteil fehlend innerhalb der Gruppe |
|---|---:|---:|---:|
| −60° bis −45° | 721 | 539 | 42,8 % |
| −45° bis −30° | 522 | 107 | 17,0 % |
| −30° bis −15° | 1.172 | 85 | 6,8 % |
| −15° bis 0° | 588 | 38 | 6,1 % |
| 0° bis 15° | 341 | 32 | 8,6 % |

Die verbleibenden höheren Winkelgruppen enthalten 110 vorhandene und neun fehlende Positionen. **539 von 810 fehlenden Punkten (66,5 %) liegen zwischen −60° und −45°.** Die Häufung tritt an allen drei Standpunkten auf: 183/274, 159/249 und 197/287 der jeweils fehlenden Punkte. Im gleichen Winkelintervall bleiben jedoch viele Punkte erhalten; es gibt keine reine pauschale Winkelabschneidung.

Fehlende Punkte treten in allen zwölf Azimutgruppen und allen 21 Slice-Gruppen auf. Sie sind somit nicht auf einen einzelnen Sektor oder einen einzigen problematischen Slice beschränkt. Der letzte, kürzere Slice wird in der Stichprobe wie die übrigen gewichtet; seine Häufigkeit ist nicht direkt als Punktdichte interpretierbar.

## Lokale Umgebung

| Merkmal | Vorhanden | Fehlend |
|---|---:|---:|
| Fenster mit ≥10 cm Nachbarsprung | 263/3.454 (7,6 %) | 104/810 (12,8 %) |
| Fenster mit weniger als 24 positiven Nachbarn | 3 | 0 |
| Median der Nachbardistanzspanne | 11,963 mm | 3,906 mm |
| Median des absoluten Abstands Mittelpunkt–Nachbarmedian | 0,488 mm | 0,366 mm |

**706 der 810 fehlenden Punkte haben keinen solchen 10-cm-Sprung.** Alle 810 haben 24 positive Nachbarn. Fehlende Roh-Nachbarwerte oder eine pauschale Auswahl aller großen Sprünge erklären den Großteil daher nicht.

Die Gesamtmediane dürfen nicht als winkelunabhängiger Qualitätsvergleich gelesen werden: Unter den fehlenden Punkten sind niedrige Elevationen stark überrepräsentiert. Im Intervall −60° bis −45° haben nur vier der 539 fehlenden Fenster einen großen Sprung, die mediane Nachbarspanne beträgt dort 3,174 mm. Bei −15° bis 0° zeigen dagegen 28/38 fehlende Fenster einen großen Sprung, bei 0° bis 15° sind es 23/32. Unterschiedliche Teilgruppen weisen damit unterschiedliche Umgebungen auf.

Eine mögliche Ausdünnung dichter, naher Flächen ist nun eine prüfbare Hypothese, **kein Befund über den Leica-Algorithmus**. Die Rohfenster allein zeigen nicht, ob die E57-Lücken regelmäßig verteilt sind oder ob andere Qualitäts-/Exportkriterien wirken.

## Reproduktion und Integrität

```powershell
cargo build --offline --release -p rtc360-core --example attribute_context_probe --target-dir target
# Für 001, 005 und 009; neue Ausgabedateien verwenden.
& target/release/examples/attribute_context_probe.exe docs/attribute-ranges-001.json docs/attribute-context-001.json
python scripts/summarize_attribute_context.py
python -m unittest discover -s scripts -p 'test_summarize_attribute*.py' -v
```

[Zusammenfassung](attribute-context-summary.json), Einzelberichte [001](attribute-context-001.json), [005](attribute-context-005.json), [009](attribute-context-009.json). Die Zusammenfassung dokumentiert Hashes der Ein-/Ausgabeberichte und alle Gruppen. Alle ursprünglichen Berichts- und Stichprobenfelder wurden unverändert bestätigt. E57 wurde nicht erneut gelesen; der vorherige Anwesenheitsstatus wird übernommen. In den Fenstern liegen ausschließlich Rohdistanzen, keine E57-Nachbardistanzen.

**46 Rust-Tests und vier Python-Tests bestanden**, einschließlich des neuen Fenster-Grenztests und zweier neuer Auswertungstests für Mittelpunkt-Ausschluss, nicht positive Nachbarn und leere Gruppen. Release-Build, Clippy mit `-D warnings` und Workspace-Formatprüfung erfolgreich. Keine Messwertkorrektur oder Exportänderung.

## Nächster Schritt

Die E57-Anwesenheit in denselben lokalen Fenstern ergänzen, zunächst an den niedrig liegenden, ruhigen Nibble-4-Fenstern und entsprechenden vorhandenen Kontrollpunkten. Regelmäßige Lückenmuster, Nachbarabstände und lokale Punktdichte vergleichen; Auswahl vor dem Lesen der E57-Nachbarschaften festlegen. Das kann die Ausdünnungshypothese von einer pauschalen Kanten- oder Winkelgrenze unterscheiden, ohne eine Filtersemantik vorwegzunehmen.
