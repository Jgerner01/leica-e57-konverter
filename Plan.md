<!--
Zweck: Umsetzungsplan für einen RTC360-zu-E57-Konverter in Rust.
Hardware: Leica RTC360 als Datenquelle; Zielrechner Windows-PC.
Autor: Codex im Auftrag von Johann Gerner.
-->

# Plan: Leica RTC360 → E57 in Rust

Stand: 03.12.2026. Status: Rust-Desktopoberfläche, Rohdatenraster und Referenzvergleich implementiert; kalibrierte Konvertierung noch offen.

## Umsetzungsstand

- [x] 15.12.2026, Build 3: Drei GUI-Exportbuttons angebunden: unkalibrierter E57-Testexport echter Scandaten (XYZ/Intensität/Rohindizes), Bildexport mit optionalen vorhandenen HDR-EXR/Belichtungsplänen sowie direkter Scandaten-RGB-CSV-Export mit externem 2:1-Panorama. Punktlimit für Versuche, Hintergrundverarbeitung, neue Ausgabeordner und Abschlussberichte. Keine kalibrierte Geometrie, neue HDR-Fusion oder E57-Panoramaintegration. Bedienung und Grenzen: `docs/exportbuttons.md`.

- [x] 15.12.2026: HDR-Gruppenplanung in `crates/rtc360-core/src/hdr.rs` ergänzt; neue Bildexporte enthalten automatisch `hdr-plan.json`, bestehende Manifeste sind mit CLI `plan-hdr` auswertbar. Tatsächliche Belichtungszeiten und individuelle Posen bleiben erhalten; ungültige Angaben, Duplikate und unvollständige Reihen werden gemeldet. Neun Exportmanifeste unabhängig abgeglichen: 324 Gruppen, 1.620 IMG-Dateien, jeweils fünf unterschiedliche Belichtungen, keine Gruppenwarnungen. 45 Core-Tests und Clippy für Core/CLI bestanden. Keine HDR-Fusion oder Kalibrierungsfreigabe. Nächster Bildschritt: IMG-Pixelanordnung nachweisen, danach Demosaicing/HDR. Details: `docs/bilder-rgb-panorama.md`.

- [x] 15.12.2026: Separater Bildexport (Originale, JPEG-LS, TIFF-Metadaten, HDR-EXR) und vorläufige RGB-Zuordnung aus explizitem 2:1-Panorama zu XYZ-CSV in GUI/CLI implementiert. IMG-Rasterdecoder an Originaldatei erfolgreich. Recherche zu OpenCV, Hugin/Enblend/Enfuse und HDR dokumentiert in `docs/bilder-rgb-panorama.md`. IMG-Umordnung/Demosaicing, kalibriertes Stitching, HDR-Fusion und echter E57-Export bleiben offen. Frühere nächste Schritte beziehen sich auf die Geometrieforschung.

- [x] 04.12.2026: Standpunkt 009 mit demselben instrumentierten Release-Reader in 55,172 s geprüft: alle 3.360 fixierten Positionen statusgleich (1.198 valid, 2.162 missing). Ergebnis: `target/real-probe-009-1796380492427245500/result.json`. Referenz, Eingangs-/Programmhash, Statuszahlen und XYZ-Typmetadaten lesend bestätigt; XYZ jeweils ScaledInteger, scale=0,00001 m, offset=0 m. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Gespeicherte Attributauflösung belegt kein tatsächliches Koordinatenraster; frühere Timeouts bleiben ungeklärt. Keine Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: anhand der gespeicherten Ergebnisse 001/005/009 den reproduzierbaren Prüfvertrag für Quantisierung nach Entfernung und Elevation festlegen, ohne weitere E57-Lesung. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Standpunkt 005 mit dem instrumentierten Release-Reader in 56,390 s erfolgreich geprüft: alle 3.360 fixierten Positionen statusgleich (1.183 valid, 2.177 missing). XYZ jeweils ScaledInteger, scale=0,00001 m, offset=0 m; gespeicherte Auflösung belegt kein tatsächliches Koordinatenraster. Ergebnis unter `target/real-probe-005-1796380194097445700/result.json`; Reader-/Eingangs-Hash, Referenz, Statuszahlen und Typmetadaten lesend bestätigt. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Frühere Timeouts bleiben ungeklärt; der bestehende Prüflauf erhält bei Erfolg keine stderr-Phasenzeiten. Keine Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 009 mit derselben fixierten Auswahl und demselben instrumentierten Release-Reader zeitlich begrenzt prüfen. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Instrumentierten Einzelpositionsleser offline im Release-Profil gebaut (`cargo build -p rtc360-core --example sample_attribute_probe --release --offline --locked`, `CARGO_TARGET_DIR` auf Workspace/target); sieben vorhandene Release-Tests bestanden. Synthetischer Prozessaufruf bestätigt JSON/stdout, Status/XYZ/Typmetadaten sowie Start/Ende und getrennte monotone Phasenzeiten auf stderr. Programm-SHA-256: `b0c4ef806ccdc9781d7fb5e6abebacadca485d92802c0421bb44f1936f63a561`. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Keine Quelländerung, reale Scanlesung, belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem instrumentierten Release-Reader zeitlich begrenzt prüfen. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Getrennte kumulierte Diagnosezeiten für Iterator-Lieferung (`next()`, einschließlich I/O/Decodierung) und Datensatzverarbeitung im Einzelpositionsleser ergänzt. stderr zeigt beide Zeiten an den bisherigen Fortschrittsmeilensteinen; stdout bleibt unverändert. Sieben synthetische Offline-Tests bestanden, einschließlich getrennter Summierung sowie Auswahl/Status/XYZ/Scanpose. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Zeitabfragen pro Datensatz erzeugen Messaufwand; Vorbereitung, Fortschrittsausgabe und abschließender JSON-Aufbau sind nicht enthalten. Kein realer Scanlauf, kein Release-Neubau, keine belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: instrumentierten Reader offline im Release-Profil bauen und synthetisch auf Prozessebene prüfen. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Erhaltene Timeout-Diagnose 005 mit Reader-Kontrollfluss verglichen, ohne neuen Scanlauf. 33 Meldungen sowie Programmhash und Übergabezuordnung bestätigt; erstes Millionenintervall 5,941 s, folgende 31 Intervalle 0,781–0,934 s (Median 0,794 s). Letzter Meilenstein folgt auf Datensatzverarbeitung; die anschließende Meldelücke unterscheidet I/O/Decodierung, Verarbeitung und Ausgabe/Erfassung nicht. Keine konkrete Timeout-Ursache nachgewiesen. Sechs Fensterberichte / 120 Fenster bestanden. [Befund und Reproduktion](docs/reader-laufzeitvergleich.md). Keine Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: getrennte Zeitmessung für Iterator-Lieferung und Datensatzverarbeitung im Reader vorbereiten und synthetisch prüfen, ohne realen Scanlauf. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Begrenzter Prüflauf 005 mit aktualisiertem Release-Reader nach 90 s beendet; Diagnose unter `target/real-probe-005-1796379002120086500/timeout.json` erhalten (Laufzeit 90,282 s). 33 Fortschrittsmeldungen, zuletzt 32.000.000/60.222.008 Datensätze bei 31,225 s, danach keine weitere gespeicherte Meldung. Reader-Hash, Eingangs-Hash und Referenz geprüft; keine result.json und kein vollständiger Status-/Typnachweis. Eingabeprüfung vor/nach Übergabe (10.080 Positionen) und Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Keine belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: erhaltene Fortschrittsdiagnose anhand des Reader-Codes auf den zeitbestimmenden Verarbeitungsschritt eingrenzen, ohne weiteren realen Scanlauf. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Release-Reader mit Fortschrittsnachweis offline neu gebaut (`cargo build -p rtc360-core --example sample_attribute_probe --release --offline --locked`, `CARGO_TARGET_DIR` auf Workspace/target). Sechs vorhandene Tests mit entsprechendem `cargo test` bestanden; separater synthetischer Release-Prozessaufruf bestätigt JSON auf stdout und Start/Ende auf stderr. Programm-SHA-256: `f0519edd3fd7a67809971c352653390590d7c275f9534e050f6a8d00f4040364`. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Keine Reader-Quelländerung, reale Scanlesung oder Geometrie-/Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem aktualisierten Release-Reader und erhaltener Timeout-Diagnose zeitlich begrenzt prüfen. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Separater Einzelreferenz-Prüflauf erhält bei Timeout `timeout.json` mit Referenz, Reader-Profil/-Hash, Eingangs-Hash, Zeitlimit, Laufzeit und stderr; partielle Leserantwort wird nicht zugeordnet. Ein neuer Test mit fünf Timeout-Fällen und zwölf bestehende Adaptertests bestanden; Ausgangsvergleich sechs Berichte / 120 Fenster bestätigt. Keine reale Lesung, belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: Release-Reader mit dem bereits synthetisch geprüften Fortschrittsnachweis offline neu bauen und prüfen. Frühere Folgeschritte unten sind historisch.

- [x] 04.12.2026: Python-Prozessadapter erhält stderr-Fortschritt bei Timeout in einer deutschen Fehlermeldung mit Referenz und Zeitlimit. Bytes werden mit UTF-8-Ersatzzeichen angezeigt; Originalausgabe bleibt über die Exception-Ursache erhalten. Zwölf Adaptertests einschließlich fünf Timeout-Fällen bestanden; partielle Leserantwort wird nicht zugeordnet. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Kein realer Scanlauf, keine belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: Timeout-Diagnose im separaten realen Einzelreferenz-Prüflauf als Artefakt erhalten und synthetisch prüfen. Die nachfolgenden Einträge beschreiben frühere Stände.

- [x] 04.12.2026: Begrenzten Fortschrittsnachweis im Einzelpositionsleser ergänzt: stderr meldet Start, jeweils eine Million gelesene Datensätze und bestätigtes Ende samt verstrichener Sekunden; stdout bleibt JSON. Sechs synthetische Tests mit `cargo test -p rtc360-core --example sample_attribute_probe --offline --locked` bestanden (CARGO_TARGET_DIR auf Workspace/target); separater Debug-Prozessaufruf bestätigt JSON-/stderr-Trennung. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Kein realer Vollscanlauf; Release-Programm noch unverändert. Keine belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: Fortschrittsmeldungen im Python-Adapter bei Timeout erhalten und synthetisch prüfen.

- [x] 04.12.2026: Reader und Dateimetadaten 001/005 ohne Vollscanlauf verglichen. Datensatzzähler zweier vorhandener Berichte je Standpunkt stimmen überein; 005 enthält 12,287 % mehr Datensätze. Reines lineares Laufzeitmodell ergibt 57,775 s, erklärt den 90-s-Timeout nicht. Reader durchläuft alle Datensätze; Fortschrittsnachweis fehlt. Release-Hash gegen Ergebnis 001 bestätigt, sechs Fensterberichte / 120 Fenster bestanden. [Diagnose und Reproduktion](docs/reader-laufzeitvergleich.md). Keine belegte Timeout-Ursache oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: begrenzten Fortschrittsnachweis im Einzelpositionsleser vorbereiten und synthetisch prüfen, ohne realen Vollscanlauf.

- [x] 04.12.2026: Begrenzten Release-Prüflauf für Standpunkt 005 durchgeführt; nach 90 Sekunden Timeout, keine vollständige Leserantwort und kein realer Status-/Typnachweis. Alle 10.080 Eingabepositionen vor und nach Übergabe geprüft, sechs Fensterberichte / 120 Fenster bestätigt. Reader-Hash identisch zum erfolgreichen Lauf 001. Übergabe erhalten: `target/real-probe-005-1796361292974900300/input.json`; keine Ergebnisdatei. Keine Geometrie-/Exportfreigabe. Nächster kleiner Schritt: vorhandenen Reader und Dateimetadaten von 001/005 auf mögliche Laufzeitunterschiede prüfen, ohne erneuten Vollscanlauf.

- [x] 04.12.2026: Explizite Reader-Auswahl `--reader-profile debug/release` ergänzt (Standard debug). Standpunkt 001 mit vorhandenem Release-Reader in 51,453 s gelesen: alle 3.360 fixierten Positionen statusgleich, 1.075 gültige XYZ und 2.285 fehlende Zellen. XYZ jeweils ScaledInteger mit scale=0,00001 m, offset=0 m; gespeicherte Auflösung ist kein Nachweis des tatsächlichen Koordinatenrasters. Elf Adaptertests und Ausgangsvergleich sechs Berichte / 120 Fenster bestanden. Ergebnis: `target/real-probe-001-1796360999599490300/result.json`. Keine Geometrie-/Exportfreigabe. Nächster kleiner Schritt: Standpunkt 005 mit derselben fixierten Auswahl und demselben Release-Reader zeitlich begrenzt prüfen.

- [x] 04.12.2026: Bestehenden Einzelpositionsleser offline im Release-Profil gebaut; f?nf vorhandene synthetische Tests im Release-Profil bestanden. Build-Artefakte ausschlie?lich unter `target`; Reader unver?ndert. Ausgangsvergleich sechs Berichte / 120 Fenster best?tigt. Keine reale Lesung, Laufzeitzusage oder Geometrie-/Exportfreigabe. N?chster kleiner Schritt: explizite Reader-Auswahl im Einzelreferenz-Pr?flauf erg?nzen und damit Standpunkt 001 zeitlich begrenzt pr?fen.

- [x] 04.12.2026: Reproduzierbaren Einzelreferenz-Prüflauf `scripts/check_real_sample_probe.py --setup 001` ergänzt. Fixierte Eingaben vor und nach Übergabe bestätigt (10.080 Positionen); sechs Fensterberichte / 120 Fenster und elf Ergebniszuordnungstests bestanden. Reale Lesung von 001 mit 3.360 Positionen nach 90 Sekunden am Debug-Reader-Zeitlimit beendet, kein vollständiges Ergebnis und kein realer Status-/Typnachweis. Übergabe unter `target/real-probe-001-1796360417218843300/input.json` erhalten. Keine Geometrie-/Exportfreigabe. Nächster kleiner Schritt: optimierten Einzelpositionsleser offline im Workspace bauen und vorhandene synthetische Tests prüfen.

- [x] 04.12.2026: Python-Prozessadapter `run_process_probe` an erneute Übergabeprüfung und bestehende Status-/XYZ-Zuordnung angebunden. Elf Ergebnistests, elf Übergabetests und 15 Fensterprüfertests bestanden; vorhandene synthetische E57-Datei über das gebaute Rust-Programm gelesen, Statusabweichung erkannt. Sechs Berichte / 120 Fenster als Ausgangskontrolle bestätigt. Keine reale Referenzlesung oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: einen realen Referenzstandpunkt mit fixierter Positionsliste auf Status und Typmetadaten prüfen.

- [x] 04.12.2026: Begrenzte JSON-CLI f?r den Einzelpositionsleser erg?nzt (`--positions-stdin`): maximal 1 MiB / 10.080 Positionen, strikte Integerpaare, Reihenfolge erhalten. F?nf Offline-Tests und synthetische Prozesspr?fung einschlie?lich f?nf Fehlerf?llen bestanden; bestehender Metadatenmodus best?tigt. Sechs Fensterberichte / 120 Fenster als Ausgangskontrolle best?tigt. Keine reale Referenzlesung oder Geometrie-/Exportfreigabe. N?chster kleiner Schritt: Python-Prozessadapter an die gepr?fte ?bergabe anbinden und synthetisch einschlie?lich Statusabweichung testen.

- [x] 04.12.2026: Scannerlokale XYZ im Einzelpositionsleser bei nichttrivialer synthetischer Scanpose bestätigt: 180-Grad-Rotation um Z und Translation (10, 20, 30) m nach erneutem Öffnen nachgewiesen; lokale XYZ, Status, Auswahl und Metadaten bleiben erhalten. Vier gezielte Offline-Tests bestanden, sechs vorhandene Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Reader unverändert; synthetischer Bibliotheks-Roundtrip ist kein unabhängiger Geometrie- oder Exportnachweis. Nächster kleiner Schritt: Auswahlkern über begrenzte JSON-CLI für den Python-Prozessadapter zugänglich machen und synthetisch testen.

- [x] 04.12.2026: Feste Einzelpositionsauswahl als separaten Rust-Reader-Kern ergänzt. Drei Offline-Beispieltests bestanden; synthetische E57-Datei bestätigt Anforderungsreihenfolge, gültige/ungültige/fehlende Zellen, XYZ und separate Typmetadaten. Doppelte/negative Anforderungen abgewiesen, nicht angeforderte Zellen ausgelassen. Ausgangsvergleich sechs Berichte / 120 Fenster bestätigt. Noch kein CLI-/Python-Anschluss, keine reale Referenzlesung oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: scannerlokale XYZ bei nichttrivialer synthetischer Scanpose prüfen.

- [x] 04.12.2026: Python-Metadatenvertrag erhält optionale Single-/Double-Grenzen unabhängig als `null`; Integergrenzen bleiben verpflichtend, ungültige Werte werden abgewiesen. Neun Ergebniszuordnungs-, elf Übergabe- und 15 Fensterprüfertests bestanden; Ausgangsvergleich sechs Berichte / 120 Fenster bestätigt. Keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt: feste Rust-Einzelpositionsauswahl an einer synthetischen E57-Datei einschließlich Status und XYZ prüfen.

- [x] 04.12.2026: Separaten XYZ-Metadatenleser als begrenzten Reader-Teil ergänzt (`crates/rtc360-core/examples/sample_attribute_probe.rs`). Zwei Offline-Tests bestanden, einschließlich synthetischer E57-Datei mit ScaledInteger, Single und Double; gespeicherte Integergrenzen und Skalierung separat erhalten. Fehlende Float-Grenzen bleiben `null`, was der Python-Vertrag bisher ablehnt. Sechs vorhandene Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Keine Punktlesung, reale Typmetadatenprüfung oder Geometrie-/Exportfreigabe.

- [x] 04.12.2026: Fenstervergleich reproduziert (sechs Berichte / 120 Fenster) und konkreten Reader-Ausgangspunkt gegen den Python-Vertrag gepr?ft. Fenstererweiterung, Ausgabeform und fehlende Typmetadaten verhindern einen direkten Anschluss; [Anschlusspr?fung](docs/fensterbericht-pruefung.md) dokumentiert Unterschiede und synthetischen Dateitest. 33 gezielte Python-Tests bestanden. Nur Dokumentation ge?ndert, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Der bisherige n?chste Schritt wird begrenzt auf einen Rust-Einzelpositionsleser mit separaten XYZ-Typmetadaten und synthetischer E57-Datei; Prozessadapter und reale Vollscanlesungen folgen sp?ter.

- [x] 03.12.2026: Vorhandene Herkunftsprüfung des Fenstervergleichs als Regression abgesichert: sechs einzelne Änderungen an Rohquelle, E57-Referenz und Datensatzanzahl in beiden Berichtsquellen sowie vertauschte Standpunktauswahl werden abgewiesen. 15 Fensterprüfer-Tests bestanden; Ausgangsvergleich aller sechs Berichte / 120 Fenster bestätigt. Nur Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Konkrete Reader-Anbindung bleibt offen.

- [x] 03.12.2026: Aktuellen Stand des abgeschlossenen Fenstervergleichs im [Prüfbericht](docs/fensterbericht-pruefung.md) zusammengeführt und von historischen offenen Prüfungen abgegrenzt. Sechs Tabellenzeilen und Gesamtsummen gegen die strukturierte Prüferausgabe abgeglichen; sechs Berichte / 120 Fenster und 13 Regressionstests bestanden. Ausschließlich Dokumentation geändert; konkrete Reader-Anbindung bleibt offen, keine neue E57-Lesung oder Geometrie-/Exportfreigabe.

- [x] 03.12.2026: XYZ-Tripel in Fenster- und Auswahlberichten vor dem Koordinatenvergleich auf Listenform, Länge, numerischen Typ ohne bool und Endlichkeit geprüft. 13 Fensterprüfer-Tests einschließlich 36 neuer Gegenproben bestanden; sechs Originalberichte / 120 Fenster weiterhin erfolgreich verglichen. Nur Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Konkreter Probe-Reader bleibt der nächste kleine Schritt.

- [x] 03.12.2026: Fensterprüfer weist ungültige Typen und nichtendliche Werte in sieben Mittelpunktmessfeldern vor der Berechnung ausdrücklich ab. Zwölf Tests einschließlich 35 neuer Gegenproben bestanden; sechs Originalberichte / 120 Fenster weiterhin erfolgreich geprüft. Nur Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Konkreter Probe-Reader bleibt der nächste kleine Schritt.

- [x] 03.12.2026: Identitätszuordnung vorhandener Kontrollfenster als Regression abgesichert: unabhängig umsortierte Fenster-/Auswahllisten liefern dasselbe Prüfergebnis; doppelte Fenster, doppelte Auswahlpunkte und fremde Rasteridentitäten werden abgewiesen. Elf Fensterprüfer-Tests bestanden; Ausgangsvergleich aller sechs Berichte / 120 Fenster erfolgreich. Nur Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Konkreter Probe-Reader bleibt der nächste kleine Schritt.

- [x] 03.12.2026: `run_probe` übernimmt optional eine strukturierte Leserantwort mit Zellen und separaten XYZ-Attributtypen. Typname, Grenzen und Skalierungsparameter werden strukturell geprüft und kopiert; Zellwerte bleiben unverändert, ohne Metadaten steht ausdrücklich `null`. Sieben Ergebnis- und elf Eingangsprüfungen bestanden; sechs Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Nur synthetische Typmetadaten geprüft, konkrete E57-Lesung und tatsächliches Koordinatenraster bleiben offen. Keine Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: `run_probe` in `scripts/sample_probe_results.py` verbindet die erneut geprüfte Übergabe mit einem injizierten Leser und der Ergebniszuordnung. Alle 10.080 Positionen mit synthetischen Zellen in unveränderter Reihenfolge zugeordnet; Leseränderungen an Eingabekopien isoliert, bei Übergabe-/Quellenfehler kein Leseraufruf. Fünf Ergebnis- und elf Eingangsprüfungen bestanden; sechs Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Konkrete E57-Lesung und Attributtypen bleiben offen, keine Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Ergebniszuordnung als begrenzten Teil der Probe-Reader-Anbindung ergänzt (`scripts/sample_probe_results.py`). Synthetische gelesene Zellen werden ohne Sortierung oder Änderung der Originalstichprobe zugeordnet; Statuswechsel, doppelte/unbekannte Positionen und ungültige XYZ werden abgewiesen. Drei neue Tests und elf Eingangsprüfungen bestanden; sechs Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Noch keine E57-Lesung oder Attributtypenübernahme, keine Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Erneute Übergabeprüfung mit `python scripts/check_sample_probe_input.py --input <Datei.json>` ergänzt. Vollständiger Inhalt, Reihenfolge, Herkunft und Freigabestatus werden gegen frisch hash- und rastergeprüfte Quellen verglichen. Elf Tests bestanden, einschließlich acht Übergabeverfälschungen und erneuter Quellenprüfung. Sechs Fensterberichte / 120 Fenster als Ausgangskontrolle bestätigt. Nur Reader-Eingang vorbereitet; keine E57-Lesung, Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Geprüfte Übergabe für den künftigen Probe-Reader ergänzt: `python scripts/check_sample_probe_input.py --output <neue-Datei.json>` prüft zunächst alle fixierten Hashes und Rasterzuordnungen und schreibt dann die drei Berichte unverändert mit Herkunfts-Hashes. Acht Tests bestanden; 10.080 Positionen, Reihenfolge und Status erhalten, Überschreiben abgewiesen, bei Prüfungsfehler keine Ausgabe. Sechs Fensterberichte als Ausgangskontrolle bestätigt. Nur Vorbereitung der Reader-Anbindung; keine neue E57-Lesung, Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Beide Variationssummen aller 120 gespeicherten Extrem-/Kontrollfenster exakt reproduziert (240 Werte, maximale Abweichung 0 m). Identische horizontale/vertikale Kanten für Rohdaten und E57, Rohwerte als Float32 rekonstruiert. Sechs Berichte und neun Python-Tests bestanden, einschließlich 14 Verfälschungen und synthetischer Fehlstellen. Nur Berichtskonsistenz, keine Geometrie- oder Exportfreigabe. Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Stichprobeneingabe.

- [x] 03.12.2026: Kantenzähler aller 120 gespeicherten Extrem-/Kontrollfenster reproduziert: horizontale/vertikale Kanten zwischen positiven endlichen Roh-/E57-Paaren jeweils einmal, einschließlich Mittelpunkt. Sechs Berichte und sieben Python-Tests bestanden; Gegenproben für falsche Zähler, innere/äußere Fehlstellen und leeres Raster. Nur Berichtskonsistenz, keine Geometrie- oder Exportfreigabe. Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Stichprobeneingabe.

- [x] 03.12.2026: Nachbar-RMS aller 120 gespeicherten Extrem-/Kontrollfenster aus geprüften Einzelwerten exakt reproduziert (maximale Abweichung 0 m). Sechs Berichte und fünf Python-Tests bestanden, einschließlich sieben RMS-Verfälschungen und Nullfall ohne gültige Nachbarn. Nur Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. Nächster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Stichprobeneingabe.

- [x] 03.12.2026: Drei gespeicherte Statistikz?hler je Rasterfenster aus gepr?ften Einzelwerten reproduziert: g?ltige Nachbarn, Fehler ab 10 mm und gleichgerichtete gro?e Fehler. Alle sechs Berichte / 120 Fenster bestanden; drei Python-Tests einschlie?lich neun Statistik-Verf?lschungen bestanden. Nur interne Berichtskonsistenz, keine neue E57-Lesung oder Geometrie-/Exportfreigabe. N?chster kleiner Schritt bleibt die Probe-Reader-Anbindung an die fixierte Stichprobeneingabe.

- [x] 03.12.2026: Probe-Eingangsprüfung um gespeicherte Rastermetadaten erweitert: alle 10.080 Positionen stimmen mit Slice-Zeilenbereichen und bisheriger Hemisphärenabbildung überein. Sechs gezielte Python-Tests bestanden, einschließlich Randfällen und vier Mapping-Verfälschungen. Sechs vorhandene Fensterberichte als Ausgangskontrolle bestätigt. Nur interne Konsistenz gegen `docs/raster-report.json`, keine neue Rohdaten-/E57-Lesung oder unabhängige physische Zuordnung. Nächster kleiner Schritt: Probe-Reader an die geprüfte Eingabe anbinden und XYZ sowie Attributtypen separat übernehmen; keine Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Eingangsprüfung als begrenzten Teil des Probe-Readers ergänzt (`scripts/check_sample_probe_input.py`): fixierte SHA-256, Anzahl und eindeutige Roh-/E57-Identitäten aller 10.080 Positionen bestätigt, Status und Reihenfolge unverändert. Vier gezielte Tests bestanden. Ausgangskontrolle der sechs Fensterberichte ebenfalls bestanden. Noch keine neue E57-Lesung oder Prüfung der physischen Rasterzuordnung. Nächster kleiner Schritt: Probe-Reader an die geprüfte Eingabe anbinden und XYZ sowie Attributtypen separat übernehmen; keine Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Datenverfügbarkeit für die unabhängige Quantisierungsprüfung geprüft: zwölf Stichprobenberichte stimmen über alle 10.080 Positionen überein, fixierte Distanzbericht-Hashes bestätigt. 3.456 Positionen sind als gültig gemeldet, aber ohne gespeicherte E57-XYZ; 6.624 fehlen. Alle drei E57-Referenzpfade vorhanden. [Datenlücke und Abhilfe](docs/quantisierung-datenverfuegbarkeit.md). Nächster kleiner Schritt: separaten Probe-Reader für die fixierte Stichprobenliste ergänzen und testen. Keine neue Quantisierungsprüfung oder Exportfreigabe.

- [x] 03.12.2026: Unkalibrierte Diagnosewinkel für alle 10.080 vorab festgelegten Positionen in `docs/attribute-angles-{001,005,009}.json` ergänzt. Alle 315 benötigten Slice-/Zeilenparameter bereits in Kontextberichten vorhanden und innerhalb jeder Zeile widerspruchsfrei; 4.264 vorhandene Winkel exakt reproduziert, 5.816 ergänzt. `scripts/complete_sample_angles.py` prüft fixierte Eingangshashes und unveränderte Stichproben; drei Verfälschungen erkannt, Ausgabeidentitäten und Elevationsgrenzen geprüft. Keine neue Rohdatenlesung und keine unabhängige Winkelvalidierung. Nächster Schritt: E57-Quantisierung an dieser Positionsmenge prüfen; keine Kalibrierungs- oder Exportfreigabe.

- [x] 03.12.2026: Positionsmenge für die unabhängige Quantisierungsprüfung festgelegt: alle 10.080 ursprünglichen festen Rasterstichproben, ohne E57-Status-/Nibble-Auswahl. Identitäten und Reihenfolge über neun vorhandene Berichte bestätigt, Distanzberichte per SHA-256 fixiert. Roh-Elevation fehlt noch an 5.816 Positionen; zunächst ergänzen. [Auswahlprotokoll](docs/quantisierung-vorabauswahl.md). Noch keine neue Quantisierungsprüfung oder Exportfreigabe.

- [x] 03.12.2026: Fensterbericht-Prüfung um 2.880 Nachbarvorkommen erweitert: 2.156 gültige Distanzfehler exakt aus Float32-Rohdistanz minus E57-Distanz reproduziert; 699 fehlende und 25 nicht angeforderte Zellen statuskonsistent. Sechs Berichte und zwei Tests einschließlich vier Verfälschungsfällen bestanden. [Prüfbericht](docs/fensterbericht-pruefung.md). Nur interne Konsistenz, keine unabhängige Geometrie- oder Exportfreigabe.

- [x] 03.12.2026: Sechs vorhandene Extrem-/Kontrollfensterberichte gegen ihre Auswahlberichte geprüft: 120 eindeutige Rasteridentitäten und reproduzierbare Mittelpunktwerte, maximale Distanz-/Fehlerabweichung 2,14e-14 m. Zwei absichtliche Verfälschungen erkannt. Kontrollfenster über Identität statt Listenposition zuordnen; Float32-Darstellung beachten. [Prüfbericht](docs/fensterbericht-pruefung.md). Nur Berichtskonsistenz, keine Kalibrierungs- oder Exportfreigabe; unabhängige Quantisierungsprüfung bleibt offen.

- [x] 03.12.2026: Lokale Windows-Kontingentautomatik nach Probelauf installiert und Registrierung geprüft. Alle fünf Minuten frische Fünf-Stunden-/Wochenabfrage; ab 80 % oder bei fehlenden Daten Pause. Fortsetzung nur nach regulärem Reset und erneuter Freigabe beider Fenster. 13 Automatiktests bestanden. Erster geplanter Schritt: Rohdaten-/E57-Rasterfenstervergleich unter Berücksichtigung vorhandener Ergebnisse. [Bedienung](automation/README.md), [Arbeitsstand](automation/Arbeitsstand.md). Noch kein automatischer Entwicklungslauf im Einrichtungsprobelauf ausgeführt.

- [x] 27.11.2026: Vorhandene 120 E57-Anwesenheitsfenster ausgewertet und Vorabauswahl aus Kontextberichten reproduziert. Direkter Paarvergleich: Kontrollen haben in 25/60 Fällen mehr, in 26 weniger und in neun gleich viele Nachbarn; keine der geprüften alternierenden Masken passt exakt. Alle 1.667 vorhandenen XYZ-Tripel liegen innerhalb 0,011 mm auf einem relativen 1-mm-Raster. 29 Python-Tests bestanden. [Anwesenheitsbericht](docs/e57-anwesenheitsmuster.md). Nächster Schritt: Koordinatenquantisierung an unabhängig vorab ausgewählten Positionen über Entfernung und Elevation prüfen; noch keine Filter- oder Exportfreigabe.

- [x] 26.11.2026: Alle 4.264 positiven Nibble-4-Stichproben um unkalibrierte Winkel und 5×5-Rohfenster ergänzt. 539/810 fehlende Punkte liegen bei −60° bis −45°; dort bleiben zugleich 721 Punkte erhalten. Nur 104/810 fehlende Fenster zeigen ≥10 cm Nachbarsprung, alle besitzen 24 positive Nachbarn. Keine pauschale Kanten-/Winkelregel. 46 Rust- und vier Python-Tests bestanden. [Winkel-/Umgebungsbericht](docs/zusatzwerte-winkel-umgebung.md). Nächster Schritt: E57-Anwesenheitsmuster in ruhigen niedrigen Fenstern und vorher festgelegten Kontrollen prüfen.

- [x] 26.11.2026: Rohdistanzen derselben 10.080 festen Positionen ergänzt; 63 Slices / 508.329.666 Rasterwerte decodiert. Von 6.624 fehlenden E57-Positionen sind 6.498 positiv und 126 negativ; alle 810 fehlenden Nibble-4-Positionen positiv. Nibble 2 ist nicht gleichbedeutend mit negativer Distanz. Originalfelder unverändert, Bitmuster geprüft; 45 Rust- und zwei neue Python-Tests bestanden. [Rohdistanzbericht](docs/zusatzwerte-rohdistanzen.md). Nächster Schritt: positive Nibble-4-Fälle nach Winkel und Nachbarschaft vergleichen.

- [x] 26.11.2026: Zugesandte Parserinformationen am Commit `9501601433417b2099bef8d0c60e46e9cbf6f44f` geprüft; genannter SDK-Header nicht im Repository enthalten, keine neue bestätigte Kalibrierung. Neue feste Rohdatenstichprobe mit 10.080 Positionen über 63 Slices: alle 5.680 Nibble-2-Positionen fehlen im E57; weitere 944 Positionen mit anderen Nibbles ebenfalls. 172.294.382 E57-Datensätze vollständig gelesen; 43 Rust-Tests bestanden. [Stichprobenbericht](docs/zusatzwerte-stichprobe.md), [Quellenabgleich](docs/parser-quellenabgleich.md). Nächster Schritt: Rohdistanzklassen derselben Positionen ergänzen, um fehlende Echos getrennt auszuwerten.

- [x] 26.11.2026: Zusatzwerte an 2.975 eindeutigen Extrem-/Kontrollfensterzellen mit E57-Anwesenheit verglichen. Alle 275 Zellen mit Nibble 2 fehlen, erklären aber nur 39,3 % der 699 fehlenden Zellen. Maske und RLE trennen die Gruppen nicht eindeutig. Alle 120 Mittelpunkttripel bestätigt; 17 Python-Tests bestanden. [Zusatzwertvergleich](docs/zusatzwerte-fenster.md). Nächster Schritt: unabhängige räumliche Rohdatenstichprobe zur Prüfung dieses Zusammenhangs; keine Filter- oder Exportfreigabe.

- [x] 16.11.2026: 60 distanzähnliche Kontrollfenster zugeordnet und geprüft, alle im selben Slice wie ihr Extrempunkt. Große Nachbarfehler in 26/60 Kontrollen gegenüber 57/60 Extremfenstern; kleinere E57-Variation auch bei 53/60 Kontrollen, nach diagnostischer 13-Bit-Rundung noch bei 48/60. 41 Tests bestanden. [Kontrollvergleich](docs/kontrollfenster.md). Nächster Schritt: Zusatzwerte an vorhandenen/fehlenden E57-Rasterpositionen vergleichen; noch keine bestätigte Filtersemantik.

- [x] 16.11.2026: Paarweise 5×5-Rohdaten-/E57-Fenster an 60 Distanzextremen verglichen. Alle Mittelpunkte bestätigt; 486 von 1.480 angeforderten Rasterpositionen fehlen im E57. 57 Fenster haben ebenfalls große Nachbarfehler, 57 geringere E57-Distanzvariation. Noch kein Nachweis einer bestimmten Filtermethode. 38 Kern-/Integrationstests bestanden. [Fenstervergleich](docs/fenstervergleich.md). Nächster Schritt: unauffällige Kontrollfenster zum Vergleich heranziehen.

- [x] 11.11.2026: JPEG-XR-Präzision aller 210 Dateien geprüft: 13 gespeicherte Mantissenbits, identische untersuchte Headerparameter. Keiner der 60 großen Distanzfehler ist reine Rundung auf dieses Zahlenraster; Abweichungen entsprechen 15–108 Schritten. 13 Python-Tests bestanden. [Präzisionsbericht](docs/distanzpraezision.md). Nächster Schritt: E57- und Rohdaten-Nachbarschaften an denselben Extremstellen paarweise vergleichen.

- [x] 11.11.2026: JPEG-XR-Decoder unabhängig gegen Windows WIC geprüft: 27.782.222 Float32-Werte aus vier Slices einschließlich der drei größten Distanzfehler bitgleich. Block-2-Probe: keine der 730 untersuchten Strukturvarianten passt zu einer der 18 Extrem-/Kontrollzeilen. Neun Python-Tests bestanden; Rust-Beispiel gebaut und mit Clippy geprüft. [Befunde](docs/decoder-gegenpruefung.md). Weiter offen: Bedeutung der Zusatzdaten und Leica-Nachverarbeitung; keine abweichende JPEG-XR-Decodierung in den geprüften Slices.

- [x] Distanzrestfehler an 168.232 Stichproben eingegrenzt: 90–93 % liegen unter 1 mm; rund 1 % mit mindestens 10 mm verursachen 92–94 % der quadrierten Distanzfehler. 60 Distanzextreme lokal geprüft; pauschaler Median wäre nur in 18 Fällen besser. Konstanter Offset erklärt praktisch nichts. Separate Distanzrangliste und Fehlerverteilung ergänzt, 36 Tests bestanden. Details: [Distanzfehleranalyse](docs/distanzfehler.md). Nächster Schritt: unbekannte Zusatzdaten und Distanzrekonstruktion untersuchen, keine pauschale Filterung.

- [x] Unverändertes Diagnoseprofil an drei weiteren Standpunkten geprüft: 172.294.382 Referenzdatensätze gelesen, 168.232 Punkte über 63 Slices verglichen. XYZ-RMS sinkt von 22,89 / 18,14 / 16,74 mm auf 4,14 / 3,54 / 4,06 mm; Einzelfehler bis 21 cm bleiben. Alle neun ursprünglichen Standpunkte enthalten identische gespeicherte Kinematikparameter, aber unterschiedliche Temperatur-/Aufwärmwerte. 34 Tests bestanden. Details: [Übertragungsprüfung](docs/profil-uebertragung.md). Keine Exportfreigabe.

- [x] Richtungsdiagnose mit getrennten Anpassungs-/Prüfslices: feste Rotation erklärt den Fehler kaum, spiegelwinkelabhängiges Tangentenmodell reduziert den Prüf-XYZ-RMS auf rund 0,80 mm. Diagnoseparameter sind nicht als Leica-Kalibrierung bestätigt und werden nicht exportiert. 33 Kern-/Integrationstests bestanden. Nächster Schritt: physikalische Zuordnung zu den XML-Parametern und Übertragbarkeit auf weitere Standpunkte prüfen.

- [x] `inspect-outliers`: 5×5-Umgebung und zentrale Zusatzwerte der 20 größten Referenzfehler geprüft. Zwölf Fälle haben mehr als 20 mm Distanzfehler; acht Fälle weniger als 2 mm bei rund 20 mm räumlichem Fehler. Keine pauschale Kanten-/Filtererklärung. 30 Kern-/Integrationstests bestanden.

- [x] Restabweichungen über 103.375 Stichproben zerlegt: radialer RMS 0,686 mm, seitlicher RMS 4,287 mm. Entfernungs-/Richtungsgruppen und 20 größte Fehler mit Rasterpositionen ergänzt. Seitlicher Fehler wächst mit Entfernung; größte Einzelfehler teilweise radial. 29 Kern-/Integrationstests bestanden. Kinematik bleibt ungeklärt, keine empirische Exportkorrektur.

- [x] `compare-grid`: 105.855.219 Referenzdatensätze gelesen, 103.375 Punkte aus allen 21 Slices und beiden Hemisphären geprüft. Direkte Reihenfolge ohne Spaltenverschiebung passt am besten; XYZ-RMS nach Neigung 4,699 / 3,953 mm, Stichprobenmaxima 38,292 / 21,049 mm. Noch keine Kinematik-/Vollpunktfreigabe. 27 Kern-/Integrationstests bestanden.

- [x] Neuer Referenzfall `D:\E57-Test` eingelesen: 105.855.219 E57-Punkte, 21 RTC360-Slices. Erste 100.000 Punkte verglichen: Distanz-RMS 0,395 mm, XYZ-RMS nach Neigung 4,103 mm. Pixelverschiebungen geprüft, Rasterabdeckung und Quantile ergänzt. Noch keine Vollscanfreigabe. Siehe [Referenzbericht](docs/e57-test-vergleich.md).

- [x] E57-Referenzen eingelesen und je 100.000 Punkte aus neun Standpunkten mit einer Rohdaten-Geometriehypothese verglichen. Neigungskorrektur reduziert die XYZ-Abweichungen deutlich; verbleibende RMS-Abweichungen rund 4–35 mm, keine Genauigkeitsfreigabe. 24 Tests und Clippy bestanden. Siehe [Referenzvergleich](docs/referenzvergleich.md).
- [x] Format-17-Cubemap als sechs EXR-Bildteile untersucht. Standarddecoder scheitert an Offset-/Kompressionsdaten; echte Panoramen weiterhin offen.

- [x] Sparse-Byte-Zuordnung (Blöcke 0/1), RLE-Expansion (Block 3) und Nibble-Expansion (Block 4) implementiert. Strukturregeln an allen 91.503 Zeilen per Python bestätigt; Rust-Analyse an drei Slices. 22 Tests bestanden; kollidierende Testordnernamen unter Windows behoben. Block 2 und physikalische Bedeutungen bleiben offen.

- [x] `analyze-scan`: Bit-/Nibble-Hypothesen gegen Distanzklassen vergleichen; drei Original-Slices untersucht. Zeilenwinkel-Kontinuität mit zwei Hypothesen geprüft, noch keine ausreichend bestätigte Umrechnungsformel. 20 Tests und Clippy bestanden.

- [x] Zeilenstruktur der Restdaten erkannt: 44-Byte-Kopf plus fünf längenpräfixierte Nutzdatenblöcke. `inspect-rows` verfolgt alle 91.503 Zeilen in 189 Originaldateien exakt bis Dateiende; vier Rohparameter pro Zeile verfügbar. Nutzdatencodierung und Winkelmodell bleiben offen.

- [x] Restblockpräfix analysiert und in `inspect-raster` aufgenommen: bei allen 189 Dateien stimmen Zeilenoffset-/Spaltenkandidaten. Vier Float64-Rohwerte gesichert; absteigende winkelähnliche Folge gefunden. 16 Tests und Clippy bestanden. Bedeutung und Korrekturmodell bleiben ungeprüft.

- [x] `inspect-raster`: XML-Aufnahmeparameter, Drehsinn, numerische Slice-Reihenfolge und vollständiges Raster für alle neun Standpunkte geprüft. 15 Tests und Clippy bestanden. Nominale Winkelschritte werden von geometrisch bestätigten Koordinaten getrennt.

- [x] Rohe Float32-Distanz- und 8-Bit-Intensitätsraster mit CLI `decode-scan` decodieren: alle 21 Slices des ersten Standpunkts (169.443.222 Rasterstellen) erfolgreich gelesen. Zwölf Tests und Clippy bestanden. Noch keine Winkelumrechnung oder Kalibrierungsfreigabe.

- [x] SCV6-Strukturprüfung mit CLI `inspect-scan` ergänzt: 189 Originaldateien erfolgreich geprüft, unbekannte Headerfelder und Restblöcke explizit erfasst. Zehn Tests und Clippy bestanden; siehe [Befunde](docs/scv6-befunde.md).

- [x] Cargo-Workspace mit Datenkern, CLI und egui-Desktopoberfläche erstellt.
- [x] Projektordnerauswahl, Standpunktliste, Suche, Mehrfachauswahl, Detailansichten und Exportvorbereitung umgesetzt.
- [x] XML-Inventar, referenzierte Dateien und vorhandene Positionsmatrizen prüfen; Import im Hintergrund ausführen.
- [x] Bereitgestelltes Projekt `D:\3D-Scann Blaubeurer Tor\03.07.2026` per CLI eingelesen: neun Standpunkte, jeweils 21 Scan-Slices und 180 Kameradateien; keine fehlenden referenzierten Dateien gemeldet.
- [x] Fünf Tests für Importfehler und Posen bestanden; Workspace-Build und Clippy erfolgreich.
- [x] Bildvalidierung für JPEG/PNG/JPEG-XR und ein valider E57-Writer-Prototyp für Platzhalterdateien ergänzt; echte RTC360-Messdaten fehlen noch.
- [ ] Rohdatengeometrie, RGB und echte Panoramen decodieren und gegen Referenz prüfen.
- [ ] E57-Writer integrieren und ReCap-Abnahme durchführen. Export bleibt bis dahin sichtbar gesperrt.

Bei diesem Testprojekt ist `SetupPositions` leer. Im bereitgestellten Ordner `D:\3D-Scann Blaubeurer Tor\E57` liegen inzwischen neun passende E57-Referenzexporte für Job 006; diese wurden am 10.11.2026 gelesen. Nach manueller Ordnerauswahl durch Johann wurde auch der Import in der laufenden Oberfläche bestätigt: neun Standpunkte. Standpunktwechsel, Scandaten, Anzeige fehlender Positionen, Alle-/Keine-Auswahl und Prüfprotokoll wurden erfolgreich per UI getestet. Der produktive Export bleibt gesperrt. Die automatische Bedienung des nativen Ordnerdialogs selbst bleibt wegen einer Fenstergeometriemeldung des Computer-Use-Werkzeugs ungeprüft.

## 1. Ziel und vorläufige Empfehlung

Ein lokal arbeitendes Programm soll RTC360-Projekte einlesen, enthaltene Scanstandpunkte anzeigen und ausgewählte Scans nachvollziehbar nach E57 exportieren. Rust bildet den Verarbeitungskern, die Kommandozeile und möglichst auch die Desktop-Oberfläche.

**Empfehlung:** Zuerst den nativen Datenzugriff an echten Referenzdaten nachweisen; anschließend einen Rust-CLI-Konverter und darauf aufbauend eine Oberfläche mit egui/eframe entwickeln. Für E57 die vorhandene Rust-Crate `e57` verwenden. Den gefundenen Python-RTC360-Parser gezielt portieren, soweit seine Ergebnisse bestätigt werden. Codec-Bibliotheken zunächst anbinden, statt komplexe Decoder neu zu schreiben.

Die Machbarkeit eines vollständig Leica-unabhängigen, geometrisch korrekten Rohdatenimports ist noch nicht bewiesen. Ein erfolgreich geschriebener E57-Container allein bestätigt keine korrekte Messgeometrie. Rust-Anwendung mit nativen Codec-Abhängigkeiten und vollständig in Rust implementierte Software sind getrennte Zielsetzungen.

Bestätigte Anforderungen von Johann (maßgeblich für die folgenden Meilensteine):

- Eingang: originaler RTC360-USB-Projektordner.
- Zielsystem: Windows, möglichst ohne Leica-Abhängigkeit.
- Zielsoftware: Autodesk ReCap in der jeweils aktuellsten verfügbaren Version. Beim Abnahmetest konkrete Versions- und Buildnummer dokumentieren.
- Panoramabilder sind Pflicht für die erste nutzbare Version, keine optionale Erweiterung.
- Keine Neuregistrierung. Standard zunächst: einzelne scannerlokale Standpunkte. Zusätzlich gewünscht: vorhandene VIS-/Projektpositionen optional übernehmen, ohne eine neue Ausgleichung oder ICP-Registrierung durchzuführen.
- Bevorzugte Ausgabe: eine E57 je Standpunkt mit zugeordnetem Panorama.
- Standard-Zielordner: Unterordner `E57` direkt im geöffneten RTC360-Projektordner; automatisch vorbelegen und erst beim Export anlegen, falls noch nicht vorhanden.
- XYZ, Intensität, RGB-Punktfarben und Panoramabilder gehören zur ersten nutzbaren Version. Farbprojektion und Panorama-Einbettung werden getrennt geprüft.
- Strukturierte Ausgabe mit Originalraster wird für ReCap angestrebt und konkret getestet.

## 2. Recherche: wiederverwendbare Lösungen

### 2.1 Nativer RTC360-Parser: konkreter Portierungskandidat

[siyka-au/leica-rtc360-parser](https://github.com/siyka-au/leica-rtc360-parser) ist ein öffentliches Python-Projekt unter [MIT-Lizenz](https://github.com/siyka-au/leica-rtc360-parser/blob/master/LICENSE), das RTC360-Projekte ohne Cyclone auslesen soll. Es ist eine geeignete Forschungsgrundlage, noch kein von uns geprüfter produktiver Konverter.

Die [Formatbeschreibung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/RTC360_FORMAT.md) beschreibt `project.rtc360` als Marker eines Verzeichnisbaums mit Jobs, Setups, XML-Metadaten, `SetupPositions`, Scan-Slices und Bilddaten. Daher muss der vollständige Projektordner verarbeitet werden, nicht nur die Markerdatei.

Der [Scan-Decoder](https://github.com/siyka-au/leica-rtc360-parser/blob/master/rtc360/decoders/scan.py) verwendet `imagecodecs` für JPEG-XR und Pillow für JPEG. Er beschreibt SCV6-Dateien mit Distanz- und Intensitätsblöcken. Das sind native Codec-Abhängigkeiten hinter Python; eine Übersetzung des Python-Codes allein ersetzt sie nicht.

Die [Geometrieimplementierung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/rtc360/assembly/scan.py) enthält Raster-/Winkelumrechnung und sliceweisen Export. Bei der Sichtung fallen Prüfstellen auf: fehlende Slices werden aus der Liste entfernt; die betrachtete Zusammenführung summiert Zeilenoffsets; ein Drehsinn wird eingelesen, aber im betrachteten XYZ-Pfad nicht verwendet. Diese Stellen müssen anhand echter Dateien geprüft werden, statt sie unverändert zu übernehmen.

Die [TODO-Datei](https://github.com/siyka-au/leica-rtc360-parser/blob/master/TODO.md) enthält widersprüchliche, doppelte Fortschrittslisten, unter anderem für OpenEXR. Farbprojektion und Kameraparameter stehen teilweise offen; Kinematikparameter werden als Rohdaten erfasst. Aussagen über fertige Registrierung oder vollständige Exportfunktionen werden deshalb erst nach Prüfung übernommen. Angegebene Laufzeitwerte sind keine Leistungszusage für dieses Projekt.

**Portierungsumfang:** Projekt-/XML-Lader, SCV6-Containerparser, Rasterzuordnung, Metadatenmodell und geprüfte Geometrie nach Rust übertragen. Codec-Auswahl separat entscheiden. Farbprojektion erst nach Kalibrierungsprüfung. Den Python-Stand als Vergleichsimplementierung verwenden, nicht als alleinige geometrische Referenz. Vor Übernahmen Commit-ID und Lizenzhinweise dokumentieren.

### 2.2 E57 und Vergleichswerkzeuge

| Projekt | Nachgewiesener Nutzen | Entscheidung für dieses Projekt |
|---|---|---|
| [cry-inc/e57](https://github.com/cry-inc/e57) | Reines Rust zum Lesen/Schreiben von E57, MIT; Beispiele und Prüfwerkzeuge | Bevorzugter Writer; keine Portierung nötig |
| [libE57Format](https://github.com/asmaloney/libE57Format) | C++-Bibliothek zum E57-Lesen/Schreiben; [Boost-Lizenz](https://github.com/asmaloney/libE57Format/blob/master/LICENSE.md) | Unabhängiger Reader für Tests; FFI-Ausweichlösung bei Writer-Lücken |
| [pye57](https://github.com/davidcaron/pye57) | Python-Bindings für libE57Format, Lesen/Schreiben und Rohdatenzugriff | Testwerkzeug für Attribute und Metadaten; nicht portieren |
| [PDAL E57 Reader](https://pdal.org/en/stable/stages/readers.e57.html) | Streaming-E57-Reader für kartesische Daten | Ergänzende Prüfung und spätere Formatkonvertierung |
| [PDAL E57 Writer, Dokumentation 2.7.2](https://pdal.org/en/2.7.2/stages/writers.e57.html) | Dokumentiert kartesischen Export einer Wolke pro Datei | Für einen strukturtreuen Multi-Scan-Exporter nicht erste Wahl; Verhalten der gewählten Version prüfen |
| [CloudCompare](https://github.com/CloudCompare/CloudCompare) | Offenes Punktwolkenwerkzeug | Sichtprüfung und geometrischer Vergleich; keine vollständige Portierung |

Die [Rust-E57-Dokumentation](https://github.com/cry-inc/e57/blob/master/README.md) nennt Einschränkungen bei Punktgruppierung, Indexpaketen und String-Punktattributen. Row/Column-Indizes, Scan-Posen, Bildzuordnung und die Anforderungen der Zielsoftware müssen deshalb explizit im Prototyp geprüft werden. Keine pauschale Zusage „vollständig strukturiertes E57“ vor diesen Tests.

PDAL fasst beim dokumentierten Reader mehrere interne Wolken zusammen und liest nur gemeinsame Dimensionen; sphärische Wolken unterstützt dieser Reader nicht. Damit eignet sich PDAL nicht als alleiniger Nachweis für den Erhalt von Scanstruktur und sämtlichen Attributen.

### 2.3 Leica-gestützte Alternativen

- **RTC360-API/SDK:** Leica führt APIs für Windows, Linux, iOS und Android auf und verlangt eine Freigabe durch die zuständige Geschäftseinheit. Das belegt noch keinen frei verfügbaren Offline-Decoder. Zugang, Schnittstellen, Korrekturen, Laufzeitbedingungen und Weitergabe müssen geklärt werden. Bei Eignung: schmaler C-ABI-Wrapper und Rust-Adapter. Quelle: [Leica RTC360 Equipment List, Abschnitt API](https://leica-geosystems.com/-/media/files/leicageosystems/products/equipment-lists/leica_rtc360_equipment-list_v3-0-0.pdf?hash=E66D5B4F9A0A6C2837FC6C096CA92A53&sc_lang=ru).
- **Cyclone REGISTER 360 PLUS CLI:** Der dokumentierte Aufruf `register360.exe -regexp2e57` importiert, registriert und exportiert RTC360-Daten; optional kann ein gemeinsames E57 ausgegeben werden. Dies ist ein möglicher Automatisierungsadapter und Referenzexportweg, keine unabhängige Rohdatenkonvertierung. Die dokumentierte Verarbeitung verlangt einen lokalen Staging-Ordner. Installation, Version und benötigte Lizenz am Zielsystem prüfen. Quelle: [Leica CLI-Workflow](https://rcdocs.leica-geosystems.com/v1/docs/cyclone-register-360-rtc360-or-blk360-g1-files-to-registered-point-clouds-export).
- **FIELD 360 REST-API:** Leica dokumentiert E57-Downloads für RTC-Projekte aus auf dem Mobilgerät vorhandenen Rohdaten. Der beschriebene Export ist kinematisch korrigiert und ohne Punktfarben. Serverstart, Port und passende App-Version sind praktisch zu verifizieren. Das wäre ein alternativer Import-/Downloadweg, kein Offline-Parser des USB-Projekts. Quelle: [Leica FIELD 360 REST-API](https://rcdocs.leica-geosystems.com/docs/cyclone-field-360-rtc-series-scanners-full-data-download-via-restapi).

## 3. Funktionsvorschläge

### Erste nutzbare Version

- [ ] Projektordner öffnen, Jobs und Standpunkte erkennen, Vollständigkeit prüfen.
- [ ] Scanliste mit Name, Datum, Datenumfang, verfügbaren Attributen und Importstatus.
- [ ] Einzelne Standpunkte oder einen ganzen Job auswählen.
- [ ] XYZ, vorhandene Intensität und RGB-Punktfarben exportieren; fehlende Attribute eindeutig melden. Eine Ausgabe ohne erforderliche Farb-/Bilddaten nicht als vollständigen Erfolg melden.
- [ ] Eine E57 je Standpunkt; gemeinsames E57 mit getrennten `data3D`-Einträgen als anschließende Erweiterung.
- [ ] Standardmäßig scannerlokale Koordinaten exportieren; Projekt-/VIS-Posen dabei nicht anwenden. Bild-zu-Scanner-Ausrichtung getrennt davon erhalten.
- [ ] Optionalen Modus „VIS-/Projektpositionen übernehmen“ vorbereiten; nach erfolgreicher Posenprüfung freischalten. Vorhandene Positionen übernehmen, keine Neuregistrierung.
- [ ] Echte Panoramabilder pro Standpunkt in E57 einbetten und in ReCap prüfen; eine Intensitätsvorschau erfüllt diese Anforderung nicht.
- [ ] Fortschritt nach tatsächlich verarbeiteten Slices/Punkten, Laufzeit und Abbruch.
- [ ] Stapelverarbeitung mit Status je Auftrag und Fehlerbericht.
- [ ] Originaldateien unverändert lassen; zunächst temporär schreiben, erst nach erfolgreichem Abschluss freigeben.
- [ ] Vorhandene Zieldateien nicht still überschreiben.
- [ ] Maschinenlesbares JSON-Protokoll und verständliche deutsche Fehlermeldungen.
- [ ] CLI-Befehle `inspect`, `convert`, `validate` für reproduzierbare Abläufe.

### Pflichtfunktionen und Erweiterungen nach Priorität

| Funktion | Nutzen | Voraussetzung / Aufwand |
|---|---|---|
| RGB-Punktfarben – Pflicht in Version 1 | Nutzbarer farbiger Datenaustausch | Hoher Aufwand: Bilddecoder, Kalibrierung, Projektion und Sichtbarkeit |
| VIS-/Projektpositionen optional übernehmen | Vorhandene relative Aufstellung nutzen | Herkunft, Bezugssystem und Transformationsrichtung prüfen; keine neue Registrierung |
| Strukturierte E57-Ausgabe | Raster und Scannerpositionen für Folgesoftware erhalten | Originalindizes, ungültige Messungen und Writer-Kompatibilität prüfen |
| Panoramabilder in E57 – Pflicht in Version 1 | Bildansichten in ReCap | Projektion, Bildpose und Verknüpfung zum Scan nachweisen |
| Reduzierte 3D-Vorschau | Orientierung und Kontrolle vor Export | Eigene begrenzte Vorschau; Exportdaten bleiben davon unabhängig |
| Distanzfilter / Ausdünnung | Kleinere Ausgaben | Standardmäßig aus; Änderungen und Punktverluste protokollieren |
| Fortsetzen nach Abbruch | Große Projekte effizient bearbeiten | Zunächst nur bereits abgeschlossene Standpunkte wiederverwenden |
| Koordinatentransformation | Einbindung in Projektkoordinaten | Quell-/Zielsystem und Höhenbezug explizit festlegen |
| LAS/LAZ-Ausgabe | Weitere Zielprogramme bedienen | Nach stabilem E57-Kern |
| Registrierung / ICP | Nicht beauftragt | Außerhalb des Projektumfangs |

## 4. UI-Vorschlag

**Vorschlag: Desktop mit egui/eframe.** [egui](https://github.com/emilk/egui) bietet eine Rust-Oberfläche für native Anwendungen. Damit können Kern und Oberfläche in Rust bleiben. Alternative: Tauri mit Weboberfläche, falls HTML/CSS-Gestaltung wichtiger ist; das würde zusätzlich einen Web-Frontend-Stack einführen. Die Auswahl bleibt bis zur Rückmeldung vorläufig.

```text
Leica RTC360 → E57
[Projekt öffnen]  Quelle: ...                   [Einstellungen]

Projekt / Jobs          Standpunkte
  Job A                 ✓ Scan 001   Intensität   Pose vorhanden
  Job B                 ✓ Scan 002   RGB offen   Warnung: Slice fehlt

[Übersicht] [Export] [Aufträge] [Protokoll]

Export: Zielordner [...]  Modus: je Standpunkt / gemeinsames E57
Koordinaten: scannerlokal [Standard] / VIS-/Projektpositionen übernehmen
Panorama: erforderlich; Verfügbarkeit je Standpunkt anzeigen
Attribute: Intensität [✓]  RGB [✓ erforderlich; Verfügbarkeit prüfen]

Status: 12 von 40 Slices verarbeitet
[Konvertieren] [Abbrechen]
```

Die Oberfläche zeigt direkt, welche Daten erhalten bleiben und welche fehlen. Ein Standpunkt mit unbekannter Geometrie darf nicht als erfolgreich geprüft erscheinen. Verarbeitung läuft außerhalb des UI-Threads. Eine aufwendige 3D-Ansicht ist für den ersten Konverter nicht erforderlich.

## 5. Architektur und Datenvertrag

Geplante Cargo-Workspace-Struktur:

```text
crates/
  rtc360-core/       Projektmodell, Metadaten, Punkteblöcke, Fehler
  rtc360-reader/     XML, SCV6 und geprüfte Decoder-Adapter
  e57-export/        E57-Mapping und Writer
  converter/        Pipeline, Aufträge, Fortschritt, Validierung
  cli/              Kommandozeilenprogramm
  desktop/          egui-Oberfläche
tests/fixtures/     Kleine freigegebene Referenzfälle
docs/              Formatbefunde, Entscheidungen, Prüfberichte
```

Pipeline: Quelle → Metadaten/Scaninventar → Decoder → geprüfte Geometrie → begrenzte Punkteblöcke → E57-Writer → unabhängige Validierung.

- Gemeinsames Datenmodell: `Project`, `Scan`, `ScanPose`, `PointChunk`, `ImageAsset`, `ConversionOptions`, `ConversionReport`.
- Große Projekte streamen; begrenzte Warteschlangen verhindern, dass parallele Decoder den RAM aufbrauchen. Ein einzelner Codec kann dennoch einen ganzen Slice benötigen; Speicher messen und begrenzen.
- Koordinaten intern mit `f64`; Distanzeinheit im Modell explizit Meter. Intensitätsbereich und Farbtiefe dokumentieren.
- Scannerkalibrierung, Standpunktpose, Registrierung und geodätische Transformation getrennt behandeln.
- Bei lokalen Punkten plus E57-Pose die Transformation nicht zusätzlich in XYZ einrechnen. Bei bereits transformierten Punkten keine zweite nichttriviale Pose schreiben.
- Exportmodi explizit als `scanner_local` und `project_pose` modellieren. Im zweiten Modus lokale XYZ plus vorhandene E57-Scanpose bevorzugen; die Bildpose konsistent aus Projektpose und lokaler Bildkalibrierung zusammensetzen.
- Posenquelle und Qualitätsstatus protokollieren. Fehlende, widersprüchliche oder ungültige Posen im Projektmodus melden; keine stillschweigende Mischung lokaler und projektbezogener Standpunkte. VIS-Vorpositionierung nicht als geprüfte Endregistrierung ausgeben.
- Row/Column-Indizes und Gültigkeitsmasken erhalten; keine neuen Indizes nach Entfernen ungültiger Punkte erfinden.
- Bei unbekannten Formaten oder fehlenden Slices standardmäßig abbrechen. Teil-Export nur bewusst aktiviert und deutlich als unvollständig gekennzeichnet.
- JPEG-XR/JPEG-LS/OpenEXR-Unterstützung und deren Lizenzen separat bewerten. FFI nur in kleinen gekapselten Modulen; keine ungeprüften Buffergrößen.
- Neue Dateien mit Kommentarblock für Zweck, Hardware und Autor; deutsche Kommentare/Ausgaben, englische Bezeichner. Rust-Namenskonventionen verwenden; C++-Sonderregeln nicht auf Rust übertragen.
- Konfiguration, Größenlimits und Toleranzen als benannte Werte zentral verwalten. Keine projektspezifischen Pfade fest einbauen.

## 6. Abarbeitbare Meilensteine

### M0 – Anforderungen und Referenzdaten

- [ ] Rückfragen aus Abschnitt 8 beantworten und Entscheidungen hier festhalten.
- [ ] Kleines vollständiges Originalprojekt sowie passenden Leica-E57-Referenzexport bereitstellen.
- [ ] Firmware, Scanauflösung, Farbmodus, Registrierungsstatus und Exportoptionen dokumentieren.
- [ ] Zielsoftware und messbare Vergleichstoleranzen festlegen; noch keine Genauigkeitszahl versprechen.

**Abnahme:** Quelle, gewünschte Ausgabe und zulässige Abhängigkeiten sind eindeutig; Vergleichsdaten liegen vor.

### M1 – Machbarkeitsnachweis des Rohdatenimports

- [ ] Python-Parser auf festen Commit pinnen; Abhängigkeiten und Lizenzhinweise erfassen.
- [ ] Einen vollständigen Standpunkt dekodieren; keine bloße Vorschau-Cubemap als Messpunktwolke verwenden.
- [ ] Winkel, Drehsinn, Einheiten, Slice-Reihenfolge, Rasterlücken und Achsenorientierung verifizieren.
- [ ] Nachweisen, ob und welche kinematischen Korrekturen bereits in Rohdaten stecken oder angewendet werden müssen.
- [ ] Mit Leica-Export vergleichen: Punktzahlen, räumliche Grenzen, Orientierung und Distanzabweichungen über den gesamten Scan.
- [ ] Decoderstrategie für Rust festlegen: vorhandene Rust-Lösung nachweisen oder native Bibliothek anbinden.
- [ ] Bei fehlender Genauigkeit alternative SDK-/CLI-/REST-Wege mit Johann priorisieren.

**Abnahme / Entscheidungstor:** Geometrie erreicht die vereinbarten Kriterien. Andernfalls bleibt der native Import experimentell; keine Freigabe durch bloß plausible Darstellung.

### M1b – RGB, Panorama und ReCap: zusätzliches Entscheidungstor

- [ ] ReCap-Version erfassen und E57-Bildimport auf genau dieser Version nachweisen.
- [ ] Vorhandene RTC360-Panoramen/Cubemaps auf Decodierbarkeit prüfen; falls nötig Kamerabilder mit Kalibrierung zu einem sphärischen Panorama zusammensetzen.
- [ ] JPEG/PNG-Panorama mit sphärischer Repräsentation, Winkelauflösung und passender Scan-GUID schreiben.
- [ ] Bildorientierung gegen markante Punktwolkenkanten prüfen, einschließlich Naht und Horizont.
- [ ] Kamerakalibrierung und Bild-zu-Punkt-Projektion nachweisen; RGB-Zuordnung an Kanten, Überlappungen und verdeckten Flächen prüfen. Farbraum, Farbtiefe und Behandlung nicht einfärbbarer Punkte festlegen.
- [ ] Sicherstellen, dass im lokalen Exportmodus auch die Bildpose keine globale Projektposition in ReCap einführt.
- [ ] Falls das nicht gelingt, Forschungsbedarf dokumentieren; einen reinen XYZ-Exporter nicht als fertige erste Version ausgeben.

**Abnahme:** ReCap zeigt den lokalen Scan mit RGB-Punktfarben und echtem Panorama korrekt in RealView. Beide Farbdarstellungen passen geometrisch zusammen. Dieses Tor muss vor der Freigabe von Version 1 bestanden sein.

### M1c – Optionale Übernahme von VIS-/Projektpositionen

- [ ] `SetupPositions` und weitere vorhandene Posenquellen anhand eines Mehrstandpunktprojekts prüfen: Bezugssystem, Einheiten, Matrixkonvention und Transformationsrichtung.
- [ ] Vorhandene absolute Posen von relativen Verknüpfungen unterscheiden; widersprüchliche Quellen nicht automatisch zusammenführen.
- [ ] Optionalen Projektmodus mit unveränderten lokalen Punkten, Scanpose und konsistenter Bildpose exportieren.
- [ ] In ReCap relative Lage mehrerer Standpunkte, Panorama-Ausrichtung und fehlende Doppeltransformation nachweisen.
- [ ] Bei fehlenden Posen klaren Fehler bzw. bewussten Wechsel zum lokalen Modus anbieten.

**Abnahme:** Der optionale Modus erhält die vorhandene Aufstellung nachvollziehbar. Eine Verbesserung der Registrierungsgenauigkeit wird nicht behauptet. Die lokale erste Version bleibt unabhängig von diesem Zusatz nutzbar.

### M2 – Rust-Kern und E57-Prototyp

- [ ] Cargo-Workspace, Fehlerklassen und Datenmodell anlegen.
- [ ] Zuerst synthetischen Scan samt Pose und Intensität in E57 schreiben und unabhängig lesen.
- [ ] Projektlader und geprüften Decoderpfad portieren.
- [ ] Einen echten vollständigen Scan blockweise exportieren.
- [ ] Abbruch, Dateifinalisierung und Speicherverhalten prüfen.

**Abnahme:** Echte Ausgabe lässt sich mit libE57Format/pye57 und der Zielsoftware lesen; Geometrievergleich besteht. Ein Roundtrip nur mit derselben Rust-Bibliothek reicht nicht.

### M3 – CLI und große Projekte

- [ ] `inspect`, `convert`, `validate`, Exportoptionen und Exitcodes implementieren.
- [ ] Mehrere Standpunkte, Batchmodus und optional Multi-Scan-E57 ergänzen.
- [ ] Manifest für abgeschlossene Exporte mit Quellidentität und Optionen einführen.
- [ ] Fälle prüfen: beschädigter Header, fehlender Slice, NaN/Inf, falsche Blocklänge, leerer Scan, fehlende Pose, voller Datenträger und Abbruch.
- [ ] Windows-Pfade mit Leerzeichen/Umlauten und große Dateien prüfen.
- [ ] Referenzbenchmark mit dokumentierter Hardware, Eingangsgröße, Durchsatz und RAM-Spitze durchführen.

**Abnahme:** Keine stillen Punktverluste, keine als fertig gemeldeten Teildateien; Speicher bleibt innerhalb des vereinbarten Budgets.

### M4 – Desktop-Oberfläche

- [ ] Projekt-/Scanliste, Exportoptionen, Auftragsliste und Protokoll umsetzen.
- [ ] Hintergrundverarbeitung, Fortschrittsmeldungen und Abbruch anbinden.
- [ ] Fehlende Fähigkeiten verständlich anzeigen; ungültige Kombinationen verhindern.
- [ ] Kompletten Ablauf auf einem Zielrechner ohne Entwicklungsumgebung prüfen.

**Abnahme:** Ein Projekt kann ohne Kommandozeile ausgewählt, exportiert und geprüft werden; die UI bleibt bedienbar.

### M5 – Gewählte Zusatzfunktionen und Auslieferung

- [ ] RGB- und Panorama-Unterstützung aus M1b produktiv integrieren und strukturierte Ausgabe für ReCap absichern.
- [ ] Optionalen Posenmodus nach erfolgreichem M1c integrieren; beide Koordinatenmodi in CLI und UI eindeutig kennzeichnen.
- [ ] Tests für Doppeltransformationen, Bildzuordnung und große Koordinaten ergänzen.
- [ ] Versionen pinnen, Lizenzverzeichnis und unterstützte Datenvarianten dokumentieren.
- [ ] Portable Windows-Ausgabe oder Installer erstellen; notwendige Laufzeitbibliotheken prüfen.
- [ ] Format-, Integrations- und Abnahmetests sowie `cargo fmt`, `cargo clippy` und `cargo test` ausführen.

**Abnahme:** Unterstützte Firmware-/Datenvarianten, erhaltene Attribute und bekannte Einschränkungen sind dokumentiert; die vereinbarte Zielsoftware importiert die Referenzfälle korrekt.

## 7. Hauptrisiken und Umgang damit

| Risiko | Vorgehen |
|---|---|
| Rohdaten werden geometrisch nur näherungsweise interpretiert | M1 vor UI-Ausbau; Korrekturen und unabhängige Referenz verpflichtend |
| Parserdokumentation widerspricht dem tatsächlichen Code | Commit pinnen, Befunde mit konkreten Dateien belegen |
| Vollständiger Rust-Codec fehlt | FFI als getrennte Option; keine vollständige Codec-Portierung ohne Nutzenbeleg |
| VIS-/Setup-Posen werden als endgültige Registrierung missverstanden | Herkunft und Qualitätsstatus anzeigen; Genauigkeit separat prüfen |
| Farben oder Panoramen fehlen bzw. sind falsch zugeordnet | Gesonderte Abnahme, keine erfundenen Ersatzattribute |
| E57 ist lesbar, aber Attribute/Struktur gehen verloren | Attributinventar vor/nach Export vergleichen und Zielsoftware testen |
| Projekte überschreiten den Arbeitsspeicher | Streaming, begrenzte Parallelität und Codec-Speichermessung |

## 8. Rückfragen an Johann

**Bereits beantwortet:** USB-Projektordner; Windows möglichst Leica-unabhängig; aktuellstes ReCap; RGB und Panoramen erforderlich; zunächst eine E57 je scannerlokalem Standpunkt; optionale Übernahme vorhandener VIS-/Projektpositionen gewünscht; keine Neuregistrierung.

1. Welche RTC360-Firmware, RAM-Ausstattung und typischen Projektgrößen sind relevant?
2. Sind gekapselte Open-Source-C/C++-Codec-Bibliotheken zulässig? Empfehlung: ja, sofern keine Leica-Installation benötigt wird.
3. Sind Cyclone REGISTER 360 PLUS bzw. FIELD 360 für unabhängige Referenzexporte vorhanden?
4. Ist die vorgeschlagene native Desktop-Oberfläche passend? Ist eine 3D-Vorschau sofort nötig?
5. Welcher lokale Pfad enthält ein kleines Originalprojekt, möglichst mit mehreren Standpunkten und passendem Leica-Referenzexport?
6. Soll das Programm ausschließlich intern verwendet oder später veröffentlicht/weitergegeben werden?

## 9. Nächster Schritt

Aktueller Stand 04.12.2026 nach erfolgreichem instrumentiertem Referenzlauf 009:
`python scripts/check_real_sample_probe.py --setup 009 --reader-profile release`
hat alle 3.360 Positionen in 55,172 s statusgleich zugeordnet (1.198 valid,
2.162 missing). Ergebnis: `target/real-probe-009-1796380492427245500/result.json`.
Referenz, Eingangs-/Programmhash, Statuszahlen und XYZ-Typmetadaten bestätigt;
derselbe instrumentierte Reader wie beim erfolgreichen Lauf 005. XYZ jeweils
ScaledInteger, scale=0,00001 m, offset=0 m, Integergrenzen -2147483647 bis
2147483647. Ausgangsvergleich sechs Berichte / 120 Fenster bestanden.
Damit liegen reale Status-/Typprüfungen für die fixierte Auswahl aller drei
Standpunkte vor; der Lauf 001 verwendete den früheren Release-Reader.
Tatsächliche Quantisierung und kalibrierte Geometrie bleiben offen; keine
Exportfreigabe. Frühere Timeouts bleiben ungeklärt; der bestehende Prüflauf
erhält bei Erfolg keine stderr-Phasenzeiten.
Genau ein nächster kleiner Schritt: anhand der gespeicherten Ergebnisse
001/005/009 den reproduzierbaren Prüfvertrag für Quantisierung nach Entfernung
und Elevation festlegen, ohne weitere E57-Lesung.
Die folgenden Stände sind historisch.

Historischer Stand 04.12.2026 nach erfolgreichem instrumentiertem Referenzlauf 005:
`python scripts/check_real_sample_probe.py --setup 005 --reader-profile release`
hat alle 3.360 Positionen in 56,390 s statusgleich zugeordnet (1.183 valid,
2.177 missing). Ergebnis: `target/real-probe-005-1796380194097445700/result.json`.
XYZ jeweils ScaledInteger mit scale=0,00001 m, offset=0 m; Integergrenzen
-2147483647 bis 2147483647. Reader-SHA-256:
`b0c4ef806ccdc9781d7fb5e6abebacadca485d92802c0421bb44f1936f63a561`.
Ausgangsvergleich sechs Berichte / 120 Fenster und Artefaktprüfung bestanden.
Frühere Timeouts werden damit nicht erklärt; stderr-Phasenzeiten werden vom
bestehenden Prüflauf nur bei Timeout gespeichert. Reale Prüfung 009, tatsächliche
Quantisierung und kalibrierte Geometrie bleiben offen; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 009 mit derselben fixierten
Auswahl und demselben instrumentierten Release-Reader zeitlich begrenzt prüfen.
Die folgenden Stände sind historisch.

Historischer Stand 04.12.2026 nach der Code-/Diagnoseeingrenzung:
Die vorhandenen Meilensteine trennen Iterator-Lieferung und Datensatzverarbeitung
nicht; eine konkrete Timeout-Ursache bleibt unbelegt. Genau ein nächster kleiner
Schritt: getrennte Zeitmessung für Iterator-Lieferung und Datensatzverarbeitung
im Reader vorbereiten und synthetisch prüfen, ohne realen Scanlauf.
Reale Prüfung 005/009, Quantisierung und kalibrierte Geometrie bleiben offen;
keine Exportfreigabe. Befund und Reproduktion in `docs/reader-laufzeitvergleich.md`.
Die folgenden Stände sind historisch.

Historischer Stand 04.12.2026 nach dem begrenzten Lauf 005 mit Fortschrittsdiagnose:
Timeout nach 90 s; letzte gespeicherte Meldung 32.000.000/60.222.008 Datensätze
bei 31,225 s. Diagnose und Übergabe unter `target/real-probe-005-1796379002120086500/`;
keine vollständige Leserantwort, keine Ergebnisdatei. Genau ein nächster kleiner
Schritt: erhaltene Fortschrittsdiagnose anhand des Reader-Codes auf den
zeitbestimmenden Verarbeitungsschritt eingrenzen, ohne weiteren realen Scanlauf.
Reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte Geometrie
bleiben offen; keine Exportfreigabe. Die folgenden Stände sind historisch.

Historischer Stand 04.12.2026 nach der begrenzten Laufzeitdiagnose:
Reader und vorhandene Berichtszähler sowie Dateigrößen von 001/005 geprüft;
der reine Mengenzuwachs belegt keine Timeout-Ursache. Einzelheiten und
Reproduktionsbefehl in `docs/reader-laufzeitvergleich.md`. Genau ein nächster
kleiner Schritt: begrenzten Fortschrittsnachweis im Einzelpositionsleser
vorbereiten und synthetisch prüfen, ohne realen Vollscanlauf.
Reale Prüfung 005/009, Quantisierung und kalibrierte Geometrie bleiben offen;
keine Exportfreigabe. Die folgenden Stände sind historisch.

Historischer Stand 04.12.2026 nach begrenztem Prüflauf 005:
`python scripts/check_real_sample_probe.py --setup 005 --reader-profile release`
wurde nach 90 Sekunden durch `subprocess.run` mit `TimeoutExpired` beendet.
Die Eingabeprüfung aller 10.080 Positionen bestand vor und nach Übergabe;
1.183 valid / 2.177 missing für 005 sind nur Eingangszähler, kein realer Befund.
Keine vollständige Leserantwort und keine result.json. Übergabe erhalten:
`target/real-probe-005-1796361292974900300/input.json`.
Reader-SHA-256 stimmt mit erfolgreichem Lauf 001 überein:
`1318ab3278994fe0f45356645bdca65b60897224e657b55002e088f36e5bd64e`.
Ausgangsvergleich sechs Berichte / 120 Fenster bestätigt. Offen bleiben reale
Prüfung 005/009, unabhängige Quantisierung und kalibrierte Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: vorhandenen Reader
und Dateimetadaten von 001/005 auf mögliche Laufzeitunterschiede prüfen,
ohne erneuten Vollscanlauf. Die folgenden Aktualisierungen sind historische Stände.

Historischer Stand 04.12.2026 nach expliziter Reader-Auswahl:
`python scripts/check_real_sample_probe.py --setup 001 --reader-profile release`
hat alle 3.360 fixierten Positionen erfolgreich zugeordnet (1.075 valid,
2.285 missing); Laufzeit 51,453 s unter dem unveränderten 90-Sekunden-Limit.
Der Standardaufruf ohne Profil verwendet weiterhin debug. Fehlendes Programm
wird vor Erzeugen der Übergabe abgewiesen. Ergebnis speichert Profil und Pfad
zusätzlich zum Programmhash. XYZ-Typmetadaten: ScaledInteger, Grenzen
-2147483647 bis 2147483647, scale=0,00001 m, offset=0 m.
Dies bestätigt gespeicherte Attribute, noch keine unabhängige Quantisierung,
kalibrierte Geometrie oder Exportfähigkeit. Genau ein nächster kleiner Schritt:
Standpunkt 005 mit derselben fixierten Auswahl und demselben Release-Reader
zeitlich begrenzt prüfen. Die folgenden Aktualisierungen sind historische Stände.

Aktualisierung 04.12.2026 nach dem begrenzten realen Leseversuch:
`python scripts/check_real_sample_probe.py --setup 001` prüft die vollständige
fixierte Übergabe erneut und fordert nur einen Standpunkt beim bestehenden
Debug-Reader an. Das Zeitlimit von 90 Sekunden wurde überschritten; der Prozess
wurde beendet, keine Ergebnisdatei erzeugt. Die Eingabezähler sind kein realer
Statusnachweis. Der Leser durchläuft trotz fester Auswahl die gesamte Referenz.
Genau ein nächster kleiner Schritt: optimierten Einzelpositionsleser offline
mit Build-Artefakten im Workspace bauen und vorhandene synthetische Tests prüfen.
Reale Status-/Typmetadatenprüfung und Quantisierung bleiben offen; keine
Geometrie- oder Exportfreigabe. Nachfolgende Aktualisierungen sind historische
Teilstände. Kein weiterer Referenzlauf wurde in diesem Schritt gestartet.

Aktualisierung 04.12.2026 nach dem Python-Prozessadapter:
`run_process_probe(path, executable, timeout=60)` in
`scripts/sample_probe_results.py` verwendet die erneut geprüfte Übergabe über
`run_probe`; Referenzpfad und Option werden ohne Shell separat übergeben,
Positionen als JSON über stdin. Das Zeitlimit gilt je Referenzdatei und ist
explizit einstellbar. Kein automatischer Build und keine Dateiausgabe.
Elf Ergebnis-, elf Übergabe- und 15 Fensterprüfertests bestanden. Prozessprüfung
mit vorhandener synthetischer `selection-20020-1796343918144605500.e57`
unter `target/sample-attribute-tests`: Reihenfolge invalid/missing/valid,
lokale XYZ [1.25, -2.5, 3.75], separate Typmetadaten und Ablehnung einer
Statusabweichung bestätigt. Dafür wurde ausschließlich der Übergabelader mit
synthetischem Bericht ersetzt; echte Übergabeprüfung separat getestet.
Genau ein nächster kleiner Schritt: einen einzelnen realen Referenzstandpunkt
mit fixierter Positionsliste lesen und Status sowie Typmetadaten prüfen.
Reale Quantisierung und kalibrierte Geometrie bleiben offen; keine Exportfreigabe.
Die folgenden Aktualisierungen sind historische Teilstände.

Aktualisierung 04.12.2026 nach der Scanpose-Gegenprobe:
Der synthetische Dateitest bestätigt scannerlokale XYZ sowohl ohne Pose als
auch mit gespeicherter 180-Grad-Rotation um Z und Translation (10, 20, 30) m.
Die Pose wird nach erneutem Öffnen ausdrücklich geprüft; alle vier Tests des
Beispiels bestehen offline. Keine Reader-Logik geändert, kein realer Scan gelesen.
Genau ein nächster kleiner Schritt: den Auswahlkern über eine begrenzte JSON-CLI
für den Python-Prozessadapter zugänglich machen und synthetisch testen.
Reale Typmetadaten, unabhängige Quantisierung und kalibrierte Geometrie bleiben
offen; keine Exportfreigabe. Die nachfolgenden Einträge sind historische Teilstände.

Aktualisierung 04.12.2026 nach der Einzelpositionsauswahl:
`read_selected_cells` in `sample_attribute_probe.rs` liest feste E57-Indizes
ohne Fenstererweiterung. Die Rückgabe enthält nur gelesene angeforderte Zellen
in Anforderungsreihenfolge und separate XYZ-Typmetadaten; fehlende Positionen
bleiben für die vorhandene Python-Zuordnung abwesend. Drei gezielte Tests mit
`cargo test -p rtc360-core --example sample_attribute_probe --offline --locked`
bestanden (CARGO_TARGET_DIR im Workspace). Der neue synthetische Dateitest
prüft Status, XYZ, Auswahl und Reihenfolge, noch keine nichttriviale Pose.
Genau ein nächster kleiner Schritt: scannerlokale XYZ mit einer nichttrivialen
synthetischen Scanpose prüfen. CLI-/Python-Anbindung, Statusabgleich mit der
Originalstichprobe und reale Referenzlesungen bleiben danach offen.
Die folgenden Aktualisierungen beschreiben die bisherigen Teilstände.

Aktualisierung 04.12.2026 nach der Python-Vertragsprüfung:
Die verlustfreie Übernahme optionaler Float-Grenzen ist jetzt gezielt getestet:
`copy_attribute_types` erhält `min` und `max` für Single/Double unabhängig als
`null`; beide Schlüssel bleiben verpflichtend. Integergrenzen bleiben ganzzahlig
und erforderlich. Genau ein nächster kleiner Schritt: feste Einzelpositionsauswahl
im Rust-Leser an einer synthetischen E57-Datei einschließlich Status und XYZ prüfen.
Der Metadatenleser ist noch kein angeschlossener Callback.
Offline reproduzierbar mit `CARGO_TARGET_DIR` im Workspace und
`cargo test -p rtc360-core --example sample_attribute_probe --offline --locked`.
Anschließend bleiben Einzelpositionsauswahl, Status-/XYZ-Dateitest mit Pose und
Prozessadapter offen. Der nachstehende bisherige Reader-Plan gilt als weiteres
Prüfziel; reale Referenzen wurden in diesem Schritt nicht erneut gelesen.

Offline-Testweg am 04.12.2026 nachgewiesen: In PowerShell im Projektordner
`$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'target'` setzen und
`cargo test -p rtc360-core --example occupancy_window_probe --offline --locked`
ausführen. Beide bestehenden Tests bestanden; Build-Artefakte bleiben damit
innerhalb des erlaubten Workspace statt im konfigurierten `C:/rust-target`.
Die vollständige Workspace-Metadatenauflösung mit `cargo metadata --offline --locked
--format-version 1` scheitert dagegen am nicht gecachten `nix v0.32.0`; dies
blockiert den nachgewiesenen Core-Testweg nicht. Keine Abhängigkeit installiert.
Die zwei Tests prüfen Float64-Erhalt und Fensterabbildung, keinen E57-Datei-Roundtrip.
Der nächste kleine Schritt bleibt der Rust-Einzelpositionsleser mit synthetischem
E57-Dateitest; weder reale Typmetadaten noch Geometrie oder Export sind freigegeben.

Die Konsistenzprüfung der sechs gespeicherten Extrem-/Kontrollfensterberichte ist abgeschlossen: 120 Mittelpunkte, 2.880 Nachbarvorkommen, Statistikzähler, RMS, Kantenzähler und Variationssummen sind reproduziert (siehe [Prüfbericht](docs/fensterbericht-pruefung.md)). Diese Analysen nicht erneut implementieren.

Die Eingangsprüfung kann mit `--output <neue-Datei.json>` eine separate Übergabe erzeugen. Format: `reports` enthält je Standpunkt `setup`, `input_sha256` und den vollständigen unveränderten `report`; `geometry_verified` bleibt `false`. `load_probe_input` beziehungsweise `--input <Datei.json>` prüft die Übergabe beim Einlesen vollständig gegen erneut geprüfte Originalberichte und Rastermetadaten. Der Reader muss diesen Prüfpfad nutzen; die Datei allein ist kein Vertrauensnachweis. Schreiben und erneutes Einlesen sind getestet, der E57-Reader-Anschluss noch nicht implementiert.

Genau ein nächster kleiner Entwicklungsschritt: einen separaten Probe-Reader an die mit `scripts/check_sample_probe_input.py` geprüfte, fixierte Stichprobeneingabe anbinden und mit synthetischen E57-Daten gezielt testen. Ausgangspunkt ist `crates/rtc360-core/examples/occupancy_window_probe.rs`; statt Fenstern die festgelegten Einzelpositionen lesen, Reihenfolge und Positionsmenge erhalten, Statusabweichungen ablehnen und scannerlokale XYZ sowie gespeicherte Attributtypen separat ausgeben. Die Ergebniszuordnung `scripts/sample_probe_results.py` ist an synthetischen Zellen getestet und nach erneuter Übergabeprüfung einzubinden; sie liest selbst keine E57-Datei und prüft keine Herkunfts-Hashes. Vorhandene Berichte nicht überschreiben. Die vollständige Lesung der drei Referenzen gehört in einen späteren begrenzten Lauf.

Anschließendes Prüfziel bleibt die beobachtete Koordinatenquantisierung über Entfernung und Elevation; gespeicherte Attributauflösung und tatsächliches Koordinatenraster getrennt ausweisen. Kalibrierte Geometrie, RGB und echte Panoramen bleiben die Voraussetzungen für den produktiven Export; der aktuelle Diagnosebefund rechtfertigt keine Filterregel.

Vorbereiteter Aufruf für den nächsten Schritt: `run_probe(path, read_cells)` prüft über `load_probe_input` zuerst die gesamte Übergabe, übergibt anschließend Berichtskopien an den injizierten Leser und ordnet dessen Zellen zu. Ausgabe enthält Standpunkt, Quellenpfade und Eingabe-Hash; dieser Hash belegt nicht die Herkunft der gelesenen E57-Zellen. Der konkrete Leser ist noch anzubinden und an einer synthetischen E57-Datei zu testen; bisher wurden ausschließlich synthetische Zellen verwendet.

## 10. ReCap-spezifische Exportanforderungen

Ergänzung zum Probe-Leservertrag: Der Callback darf statt einer Zellfolge ein Objekt mit `cells` und `xyz_attribute_types` liefern. Letzteres enthält genau `cartesianX`, `cartesianY`, `cartesianZ`, jeweils mit `kind` (`Single`, `Double`, `Integer`, `ScaledInteger`), `min`, `max` sowie bei `ScaledInteger` zusätzlich `scale`, `offset`. Die Grenzen skalierter Integer beziehen sich auf die gespeicherten Integerwerte. Metadaten werden separat unter `result.xyz_attribute_types` kopiert; ohne Angaben bleibt dieser Wert `null`. Die Strukturprüfung bestätigt weder die Herkunft aus einer E57-Datei noch ein tatsächliches Koordinatenraster. Die konkrete Reader-Anbindung bleibt der nächste kleine Schritt.

Autodesk dokumentiert sphärische E57-Bilder als JPEG oder PNG, über `associatedData3DGuid` dem Scan zugeordnet. Bild- und Scanpose beeinflussen die Ausrichtung; bei fehlender/identischer Scanpose kann die Bildpose zur Scanposition werden. Beide müssen deshalb im gleichen lokalen Bezug bleiben. Original-Rasterindizes und gültige Grenzen möglichst erhalten. Quelle: [Autodesk E57 Import Support](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Creating_Scan_Projects/Importing_Scans/E57_Panorama_Images/import_e57_support.html).

Beim dokumentierten Import muss „Import Image“ aktiviert sein, damit ReCap die Bilddaten für RealView verwendet. Abnahme umfasst Punktwolkenimport und Bildansicht. Quelle: [Autodesk: Ein Panorama je Scan](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Creating_Scan_Projects/Importing_Scans/E57_Panorama_Images/import_scans_e57_single.html).

Ziel ist das jeweils aktuellste verfügbare ReCap. Die tatsächlich getestete Versions- und Buildnummer wird in M0 und im Abnahmebericht erfasst; spätere ReCap-Updates erhalten einen erneuten Kompatibilitätstest.
