<!--
Zweck: Umsetzungsplan für einen RTC360-zu-E57-Konverter in Rust.
Hardware: Leica RTC360 als Datenquelle; Zielrechner Windows-PC.
Autor: Codex im Auftrag von Johann Gerner.
-->

# Plan: Leica RTC360 → E57 in Rust

Stand: 26.11.2026. Status: Rust-Desktopoberfläche, Rohdatenraster und Referenzvergleich implementiert; kalibrierte Konvertierung noch offen.

## Umsetzungsstand

- [x] 15.12.2026: Separater Bildexport (Originale, JPEG-LS, TIFF-Metadaten, HDR-EXR) und vorläufige RGB-Zuordnung aus explizitem 2:1-Panorama zu XYZ-CSV in GUI/CLI implementiert. IMG-Rasterdecoder an Originaldatei erfolgreich. Recherche zu OpenCV, Hugin/Enblend/Enfuse und HDR dokumentiert in `docs/bilder-rgb-panorama.md`. IMG-Umordnung/Demosaicing, kalibriertes Stitching, HDR-Fusion und echter E57-Export bleiben offen. Frühere nächste Schritte beziehen sich auf die Geometrieforschung.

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

Nach den Antworten M0 konkretisieren und M1 mit einem kleinen Originalprojekt beginnen. Noch keine vollständige Anwendung implementieren, bevor der geometrisch korrekte Importweg nachgewiesen ist. Der Aufwand für RGB und Kinematik wird erst nach diesem Nachweis belastbar geschätzt.

## 10. ReCap-spezifische Exportanforderungen

Autodesk dokumentiert sphärische E57-Bilder als JPEG oder PNG, über `associatedData3DGuid` dem Scan zugeordnet. Bild- und Scanpose beeinflussen die Ausrichtung; bei fehlender/identischer Scanpose kann die Bildpose zur Scanposition werden. Beide müssen deshalb im gleichen lokalen Bezug bleiben. Original-Rasterindizes und gültige Grenzen möglichst erhalten. Quelle: [Autodesk E57 Import Support](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Creating_Scan_Projects/Importing_Scans/E57_Panorama_Images/import_e57_support.html).

Beim dokumentierten Import muss „Import Image“ aktiviert sein, damit ReCap die Bilddaten für RealView verwendet. Abnahme umfasst Punktwolkenimport und Bildansicht. Quelle: [Autodesk: Ein Panorama je Scan](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Creating_Scan_Projects/Importing_Scans/E57_Panorama_Images/import_scans_e57_single.html).

Ziel ist das jeweils aktuellste verfügbare ReCap. Die tatsächlich getestete Versions- und Buildnummer wird in M0 und im Abnahmebericht erfasst; spätere ReCap-Updates erhalten einen erneuten Kompatibilitätstest.
