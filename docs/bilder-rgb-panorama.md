<!-- Zweck: Bildexport, vorläufige RGB-Zuordnung und Panorama-/HDR-Recherche.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Bilder, RGB und HDR – 15.12.2026

## Bedienung

Build 3 ergänzt drei direkt bedienbare Exportbuttons und eine HDR-Checkbox.
Der RGB-Button verarbeitet jetzt Scandaten des markierten Standpunkts direkt;
der bisherige XYZ-CSV-Farbzuordner bleibt als CLI verfügbar.
[Bedienung der Exportbuttons und Testgrenzen](exportbuttons.md).

Die Desktopoberfläche bietet einen separaten Bildexport ausgewählter Standpunkte
und eine vorläufige RGB-Zuordnung zu scannerlokalen XYZ-CSV-Punkten. Beide laufen
im Hintergrund. Die CLI unterstützt dieselben Funktionen:

```powershell
rtc360-cli export-images '<Projektordner>' '<neuer Bildordner>'
rtc360-cli decode-img '<Original.img>' '<neues Raster.png>'
rtc360-cli plan-hdr '<manifest.json>' '<neuer HDR-Plan.json>'
rtc360-cli colorize-xyz '<Panorama.png oder .exr>' '<Punkte.csv>' '<neue RGB.csv>' 0
```

Ausgaben müssen neu sein. Bei Abbruch können unvollständige Ordner/Dateien
verbleiben; Wiederholungen überschreiben sie nicht. Ein `manifest.json`
kennzeichnet einen vollständig bearbeiteten Standpunkt. Unbekannte IMG-Varianten
bleiben als Original erhalten; Extraktionsfehler stehen im Manifest.

Pro Standpunkt entstehen:

- `original/`: sämtliche IMG-, Cubemap-, Thumbnail- und weiteren Bilddateien des
  Standpunktordners unverändert, auch nicht im XML referenzierte Bilder.
- `extracted/`: JPEG-LS-Ströme (`.img.jls`), TIFF-Metadaten (`.img.metadata.tiff`)
  und erkannte OpenEXR-Nutzdaten. Das Metadaten-TIFF allein enthält keine Pixel.
- `setup.xml`: ursprüngliche Metadaten einschließlich Kinematik.
- `manifest.json`: Originalnamen, Größen, Kamerakennung, Position, Belichtungszeit,
  Pose, weitere XML-Attribute, abgeleitete Dateien und Extraktionswarnungen.
- `hdr-plan.json`: Belichtungsgruppen je Kamera und Aufnahmeposition, aufsteigend
  nach tatsächlicher Belichtungszeit sortiert; individuelle XML-Attribute und
  Posen bleiben pro Aufnahme erhalten. Wird bei neuen GUI-/CLI-Bildexporten
  automatisch geschrieben. `plan-hdr` ergänzt den Bericht aus einem bestehenden
  Manifest, ohne den Bildexport zu wiederholen.

Der HDR-Plan meldet fehlende oder ungültige Gruppenattribute und nichtpositive
oder nichtendliche Belichtungszeiten unter `unassigned`. Bei doppelten Dateinamen
werden alle betroffenen Einträge dort ausgegeben. Gruppenwarnungen kennzeichnen
abweichende Aufnahmezahlen gegenüber den beobachteten fünf Belichtungen,
identische Belichtungszeiten, fehlende Posen und vorhandene Extraktionsfehler.
Fünf Aufnahmen ohne Warnungen belegen nur diese Metadatenprüfungen: Der Plan
prüft weder Pixeldateien noch die Gültigkeit der Posenmatrizen und führt keine
Ausrichtung, HDR-Fusion oder Farbkalibrierung aus. `rgb_verified` bleibt `false`.

`decode-img` decodiert das unveränderte JPEG-LS-Raster als 16-Bit-Graustufen-PNG.
Die ursprünglichen 12-Bit-Werte werden nicht hochskaliert. Das ist eine
Diagnoseausgabe, kein demosaiziertes Farbbild.

## Vorläufige RGB-Zuordnung

Eingabe: ausdrücklich **equirektangulares 2:1-Panorama** (PNG/JPEG oder EXR) und
CSV `x,y,z`, mit optionaler gleichlautender Kopfzeile. Punkte müssen im lokalen
Scannerbezug liegen. +Z zeigt nach oben; +X entspricht bei Yaw=0 der Bildmitte;
der Azimut nimmt nach +Y und im Bild nach rechts zu. Yaw ist in Grad einstellbar.
Dies ist eine explizite Schnittstelle, keine bestätigte Leica-Konvention.

Die Zuordnung verwendet den nächstliegenden Rasterwert, behandelt die 360°-Naht
zyklisch und begrenzt die Polzeilen. Nicht endliche Punkte, der Ursprung und
nicht endliche Bildwerte erhalten leere RGB-Felder und `rgb_valid=false`.
Jede Zeile enthält `rgb_verified=false`. Ausgabe: XYZ, RGB und Status.
EXR-Originale bleiben unverändert; ausschließlich die 8-Bit-Punktfarben erhalten
Reinhard-Tonemapping und sRGB-Übertragung. PNG/JPEG werden als sRGB interpretiert.
Farbprofile, Weißabgleich, Verdeckung, Kameraversatz und Parallaxe werden noch
nicht korrigiert. Diese Zuordnung ist kein kalibrierter E57-Export.

Cubemap-EXR-Dateien dürfen nicht ohne Prüfung als Kugelpanorama verwendet werden.
Ein Seitenverhältnis allein beweist die Projektion nicht.

## Befund am Original

Erste IMG-Datei von Setup 001: Kennung 124, 64-Bit-Länge und zlib-komprimierte
TIFF-Metadaten. Danach Kennung 124, 64-Bit-Nutzdatenlänge, zusätzliches 64-Bit-Feld
und JPEG-LS. Die Extraktion prüft Längen, Dateiende und Signaturen.

TIFF: 4168 × 3062, CFA-Muster RGGB, Weißwert 4095. JPEG-LS: 6252 × 1531,
12 Bit, ein Kanal. Die Größen passen **nicht** zu einer direkten Übernahme
als gewöhnliches Bayer-Raster. Vor dem Demosaicing muss die Pack-/Umordnungsregel
nachgewiesen werden. RGB-Dreiergruppen wären eine unbelegte Annahme.
Der reale JPEG-LS-Decoderlauf war erfolgreich.

HDR-Gruppen anhand Standpunkt, `cameraId` und `positionIndex` bilden. Das XML
enthält fünf Belichtungen pro Gruppe. Die tatsächliche
`exposureTimeInMilliseconds` verwenden, keine angenommene Belichtungsverdopplung.
Die Kamerapose unterscheidet sich zwischen einzelnen Aufnahmen geringfügig.

## Bibliotheksrecherche

| Baustein | Kandidat | Eignung |
|---|---|---|
| JPEG-LS | [codecsls 0.1.0](https://docs.rs/codecsls/0.1.0/codecsls/jpegls/index.html) | Eingebunden, reines Rust; Rasterdecodierung ohne native DLL. |
| Decoder-Gegenprüfung | [CharLS](https://github.com/team-charls/charls), [Rust-Bindings](https://docs.rs/charls/latest/charls/) | Zusätzlicher JPEG-LS-Decoder; statische Einbindung möglich. Noch nicht eingebunden/gegeneinander geprüft. |
| Panorama | [OpenCV stitching](https://docs.opencv.org/4.x/d1/d46/group__stitching.html) | Feature-Zuordnung, Rotation, Warping, Nahtsuche, Belichtungskorrektur und Blending; geeignet für spätere Integration, benötigt native Build-Abhängigkeiten. |
| HDR | [OpenCV photo](https://docs.opencv.org/4.x/d3/db7/tutorial_hdr_imaging.html) | Debevec mit Belichtungszeiten/Kameraantwort für HDR; Mertens für LDR-Belichtungsfusion. Bewegung zwischen Belichtungen erfordert Ausrichtung/Geisterbildbehandlung. |
| Externe Panorama-Pipeline | [Hugin](https://hugin.sourceforge.io/docs/manual/Hugin.html), [Enblend](https://hugin.sourceforge.io/docs/manual/Enblend.html) | Mehrzeilige sphärische Panoramen, Korrekturen und HDR/16-Bit-Verarbeitung; sinnvoller unabhängiger Vergleich. |
| Belichtungsfusion | [Enfuse](https://hugin.sourceforge.io/docs/manual/Enfuse.html) | Gewichtet unterschiedlich belichtete Bilder; erzeugt kein physikalisches HDR-Masterbild. |
| HDR-Master | [OpenEXR](https://openexr.com/en/latest/) | Lineare HDR-Werte und Metadaten erhalten; Rust-Projekt enthält bereits EXR-Unterstützung über `image`. |

Empfehlung: IMG-Umordnung mit Referenzbildern nachweisen, anschließend in voller
nutzbarer Sensorauflösung demosaizieren. Pro Kameraposition Belichtungen ausrichten,
Schwarzwert/Weißwert und Farbkalibrierung berücksichtigen, lineares HDR erstellen.
Mit überprüften Intrinsics, Verzeichnung und Posen sphärisch projizieren und
überblenden. Als Master EXR behalten; daraus tonemapped PNG/JPEG und RGB ableiten.

Hugin eignet sich als externer Qualitätsvergleich; OpenCV bietet Bausteine für
die Programmintegration. Kein Kandidat ersetzt die Leica-Containeranalyse und
Kamerakalibrierung. Panoramaauflösung aus Brennweite/Bildwinkel und nutzbaren
Eingangspixeln bestimmen, nicht durch Hochskalieren erzeugen. Große Panoramen
streifenweise verarbeiten. Vollständiges Panorama-Stitching und HDR-Fusion sind
in diesem Stand noch nicht implementiert.

Die externe [RTC360-Formatbeschreibung](https://github.com/siyka-au/leica-rtc360-parser/blob/master/RTC360_FORMAT.md)
war ein Recherchehinweis; die obigen Containerbefunde stammen aus lokalen Originalen.

## Prüfung dieses Standes

Das Projekt `D:\3D-Scann Blaubeurer Tor\03.07.2026` wurde vollständig für alle
neun Standpunkte nach `dist/RTC360-Bilder-2026-12-15` exportiert: 1.674 Originale,
darunter 1.620 IMG-Dateien, zusammen 1.942.741.225 Originalbytes. Neun EXR-Inhalte
und je IMG ein JPEG-LS-Strom sowie TIFF-Metadaten ergeben 3.249 Extraktionen.
Keine Extraktionswarnungen. Alle Originalkopien unabhängig per SHA-256 gegen
die Quelle geprüft; alle Extraktionen mit Python/struct/zlib bytegenau gegen
die Quellblöcke geprüft. Zahlen: [Prüfbericht](bildexport-pruefung.json).

`cargo test --workspace --locked`: 48 Tests bestanden, einschließlich neuer
Prüfungen für IMG-Roundtrip/Originalerhalt, abgebrochene Container, Naht/Pol/Yaw,
ungültige Punkte und HDR-Tonemapping. Release-Build beider EXEs erfolgreich.
`cargo clippy --workspace --lib --bins --tests --locked -- -D warnings` bestanden.
`--all-targets` meldet einen bestehenden `manual_is_multiple_of`-Hinweis im
unabhängigen, bereits vorher uncommitteten Beispiel `sample_attribute_probe.rs`.
Diese Prüfung bestätigt keine Kalibrierung, IMG-Farbinterpretation oder Panoramaqualität.

## Fortsetzung: HDR-Gruppen – 15.12.2026

Die neue Gruppierung wurde gegen die neun vorhandenen Exportmanifeste geprüft:
je 36 Gruppen mit fünf Aufnahmen, insgesamt 324 Gruppen und 1.620 IMG-Dateien.
Keine unzugeordneten Aufnahmen und keine Gruppenwarnungen. Ein unabhängiger
Python-Abgleich bestätigte die vollständige einmalige Dateizuordnung, Kamera,
Position, sortierte unterschiedliche Belichtungszeiten und unveränderte Attribute
einschließlich individueller Pose. Manifest- und Plan-Hashes stehen in
[HDR-Gruppenprüfung](hdr-gruppen-pruefung.json); erzeugte Pläne liegen unter
`target/hdr-plan-check-2026-12-15`.

Validierung: 45 Core-Bibliothekstests bestanden, einschließlich vier neuer
HDR-Tests und erweitertem Export-/Manifest-Roundtrip mit Überschreibschutz.
`cargo clippy -p rtc360-core -p rtc360-cli --lib --bins --tests --offline --locked -- -D warnings`
bestanden; CLI-Debug-Build erfolgreich. Build-Artefakte im Workspace-`target`.
Bestehende Release-Pakete wurden nicht ersetzt.

Nächster Bildverarbeitungsschritt: die IMG-Pixelanordnung anhand der TIFF-Metadaten
und decodierter Raster untersuchen und mit Referenzbildern nachweisen. Erst danach
sind belastbares Demosaicing und eine HDR-Fusion dieser Gruppen möglich.
