<!-- Zweck: Bedienung der Exportbuttons und Grenzen des Testexports.
Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Exportfunktionen testen – Build 3

1. Projektordner öffnen und links die gewünschten Standpunkte markieren.
2. Unter „Exportfunktionen testen“ den Zielordner wählen. Jeder Start legt dort
   einen eigenen Unterordner an; vorhandene Dateien werden nicht überschrieben.
3. Für einen kurzen Versuch das voreingestellte Limit von 100.000 Punkten je
   Standpunkt beibehalten. Ohne Häkchen werden alle positiven endlichen Rohpunkte
   gelesen. Das Limit betrifft E57 und RGB, nicht den Bildexport.

| Button | Ausgabe | Voraussetzungen |
|---|---|---|
| E57 exportieren | Eine E57 je ausgewähltem Standpunkt mit XYZ, Intensität und Roh-Rasterindizes; daneben JSON-Prüfbericht | Ein oder mehrere markierte Standpunkte |
| Bilder exportieren | Alle Bildoriginale, JPEG-LS-Ströme, TIFF-Metadaten und Manifest | Ein oder mehrere markierte Standpunkte |
| Scandaten mit RGB exportieren | CSV direkt aus den Scandaten: XYZ, Intensität, Roh-Rasterposition, RGB, Statusfelder; daneben JSON-Prüfbericht | Genau ein markierter Standpunkt und dessen ausgerichtetes equirektangulares 2:1-Panorama |

Die HDR-Checkbox ergänzt beim Bildexport die erkannten vorhandenen EXR-Nutzdaten
und `hdr-plan.json`. Ohne Häkchen bleiben alle Originaldateien einschließlich
Cubemaps erhalten; nur diese zusätzlichen HDR-Ausgaben entfallen. Die Option
berechnet noch kein neues HDR-Bild aus den IMG-Belichtungsreihen.

RGB verwendet PNG/JPEG oder EXR als ausdrücklich gewähltes Kugelpanorama.
Ein Cubemap-EXR ist dafür nicht automatisch geeignet. Die Yaw-Einstellung
ändert die Panoramaausrichtung wie beim bisherigen CSV-Farbzuordner: +X ist
bei Yaw=0 die Bildmitte, +Z oben. EXR-Farben erhalten für die 8-Bit-CSV-Ausgabe
Reinhard-Tonemapping und sRGB-Übertragung. Originalbilder bleiben unverändert.

## Panorama als TIF und farbige E57 – 15.12.2026

| Button | Ausgabe | Voraussetzungen |
|---|---|---|
| Panorama als TIF exportieren | `panorama-2zu1.tif` (16-Bit-RGB) | Vorhandenes 2:1-Panorama (PNG, JPEG, TIF, EXR); kein Standpunkt nötig |
| E57 mit RGB aus Panorama-TIF | E57 mit XYZ, Intensität, **RGB** und Rasterindizes; JSON-Bericht | Genau ein Standpunkt und dessen 2:1-Panorama (TIF oder andere Formate) |

Der TIF-Export **konvertiert** ein vorhandenes equirektangulares Panorama. Er erzeugt
keines aus den IMG-Rohdaten: Demosaicing und Stitching sind weiter offen, und das
Leica-Cubemap-EXR ist nicht decodierbar. Als Quelle taugen z. B. die 2:1-JPGs
der Projektordner (11008 × 5504) oder ein Hugin-Ergebnis. EXR erhält Tonemapping und
sRGB; LDR-Quellen bleiben unverändert. Das Ziel muss neu sein.

Die farbige E57 verwendet dieselbe Abbildung wie die RGB-CSV (+X bei Yaw=0 in der
Bildmitte, +Z oben, Nächster-Nachbar). Punkte ohne gültiges Panoramapixel erhalten
Grau (128) und werden im Bericht als `uncolored_points` gezählt. `rgb_verified`
und `geometry_verified` bleiben `false`; keine Parallaxen- oder Verdeckungskorrektur.

```powershell
rtc360-cli export-panorama-tiff '<Panorama.jpg>' '<neue.tif>'
rtc360-cli export-e57-rgb '<Standpunktordner>' '<neue.e57>' '<Panorama.tif>' 0 100000
```

Geprüft: 49 Core-Tests (neu: TIF-Roundtrip, 2:1-Prüfung, Überschreibschutz,
RGB-E57-Roundtrip), Clippy ohne Warnungen. Reale Daten: Setup 001, 1.000 Punkte mit
synthetischem Verlaufspanorama als TIF → E57 mit RGB, erneut gelesen. Ein 11008×5504-JPG
wurde als 363-MB-TIF geschrieben. Eine echte Farbtreue und die Ausrichtung des
Ricoh-Panoramas zum Scan (Yaw, Versatz) sind **nicht** geprüft.

## Grenzen des Testexports

E57 und RGB enthalten echte decodierte Scandaten, keine Platzhalterpunkte.
Die XYZ-Berechnung verwendet dieselbe **unkalibrierte Rohwinkelhypothese mit
XML-Tilt** wie der vorhandene Referenzvergleich. Kinematikkorrektur und
kalibrierte Farbzuordnung fehlen. Projekt-/VIS-Positionen werden nicht angewandt.
Die E57 enthält weder RGB noch eingebettete Panoramabilder; der separate
RGB-Export liefert CSV. Diese Dateien sind zum Funktionstest, nicht als
messtechnisch freigegebene Konvertierung vorgesehen.

Negative, nichtendliche und Null-Distanzen werden ausgelassen und gezählt.
Es wird keine anhand unbekannter Zusatzattribute vermutete E57-Filterregel
angewandt. Das Punktlimit wählt die ersten gültigen Punkte in Slice-/Rasterfolge,
keine räumlich gleichmäßig verteilte Stichprobe. `limit_reached` meldet das
Erreichen des Limits, nicht zwingend das Vorhandensein weiterer gültiger Punkte.

Die Oberfläche bleibt während des Exports bedienbar und zeigt einen laufenden
Status. Weitere Exportstarts und Projektwechsel sind bis zum Abschluss gesperrt.
Bei Fehlern können Teildateien zurückbleiben; nur ein erfolgreicher Status und
die zugehörigen Abschlussberichte kennzeichnen einen fertigen Export. Bei
mehreren Standpunkten können vorherige Dateien bereits vollständig sein.

## Kommandozeile

```powershell
rtc360-cli export-test-e57 '<Standpunktordner>' '<neue Datei.e57>' 100000
rtc360-cli export-scan-rgb '<Standpunktordner>' '<neue Datei.csv>' '<Panorama.png>' 0 100000
```

Das letzte Argument ist das Punktlimit; `0` bedeutet alle Punkte. Die CLI-Ziele
müssen neu sein und ihr Elternordner muss bereits existieren. Der JSON-Bericht
erhält denselben Dateistamm. Für Bildexport und vorhandene XYZ-CSV bleiben die
bisherigen CLI-Befehle verfügbar.

## Prüfung am 15.12.2026

- 54 Workspace-Tests im Release-Profil bestanden, darunter E57-Schreiben und
  erneutes Lesen von XYZ, Intensität und Rasterindizes sowie HDR an/aus bei
  unveränderten Bildoriginalen.
- Reale Daten von Setup 001 jeweils auf 1.000 Punkte begrenzt als E57 und RGB-CSV
  exportiert. E57 erneut geöffnet; 16 ausgelesene XYZ-/Intensitäts-/Rasterproben
  stimmen exakt mit der CSV überein. Alle 1.000 CSV-Zeilen besitzen endliche XYZ,
  RGB-/Intensitätswerte im Bytebereich und negative Freigabestatus.
- RGB-Probelauf verwendet ein synthetisches 2:1-Panorama: Prüfung des Datenwegs,
  keine Prüfung einer realen Farbzuordnung. Dateien unter `target/export-button-smoke`.
- Erneuter Export auf die vorhandene E57 erwartungsgemäß abgewiesen; SHA-256
  der vorhandenen Datei unverändert.
- Release-Build beider Programme erfolgreich; Windows-Dateiversion der GUI
  `0.1.0.3`. Sichtprüfung der gestarteten GUI mit geladenem Neun-Standpunkte-Projekt:
  drei Exportbuttons, HDR-Option, Zielordner und Punktlimit sichtbar.

Kein ReCap-Import und keine geometrische Genauigkeitsabnahme durchgeführt.
