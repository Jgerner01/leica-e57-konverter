<!-- Zweck: Dauerhafter Fortsetzungsstand für lokale Einzelschritte.
Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner. -->
# Arbeitsstand der lokalen Automatik

Stand: 03.12.2026. Vergleich der gespeicherten Rohdaten-/E57-Fensterberichte abgeschlossen;
Einzelbefunde und Prüfungen stehen in den nachfolgenden Entwicklungsprotokollen.
Keine kalibrierte Geometrie oder Exportfreigabe nachgewiesen.

Historischer Einrichtungsbefund (keine aktuelle Laufzeit- oder Kontingentfreigabe):
Windows-Aufgabe registriert und als `Ready` bestätigt, Intervall fünf Minuten.
Erster planmäßiger Start: 03.12.2026, 10:39 Uhr Europe/Berlin.
Letzter echter Probelauf: Fünf-Stunden-Kontingent 31 %, Wochenkontingent 5 %.
Diese Werte sind nur ein Einrichtungsbefund, niemals eine Startfreigabe für spätere Läufe.
13 Automatiktests bestanden; keine Modellarbeit während des Probelaufs.

Abgeschlossener erster Schritt: Vergleich der Rohdaten- und E57-Rasterfenster gemäß Plan.md.
Vorhandene Berichte in docs/paired-windows, docs/control-windows und
docs/occupancy-summary.json berücksichtigen. Die Anwesenheitsanalyse vom 27.11.2026
ist bereits abgeschlossen; die Änderungen sind noch nicht committet und müssen erhalten bleiben.

Nächster kleiner Schritt: einen separaten Probe-Reader an die fixierte
Stichprobeneingabe anbinden und mit synthetischen E57-Daten gezielt testen.
Eingangsprüfung: scripts/check_sample_probe_input.py; vorhandener Readerpfad:
crates/rtc360-core/examples/occupancy_window_probe.rs. Ziel sind E57-XYZ und
Attributtypen in einem separaten Bericht bei unveränderter Positionsmenge,
Reihenfolge und Statuskontrolle. Eine erneute Vollauswertung folgt erst in
einem eigenen begrenzten Schritt; Fensteranalysen nicht neu implementieren.

Steuerungszustand und letzte Kontingentmessung: automation/runtime/state.json.
Probelauf: automation/runtime/dry-run.json. Keine Kontingentwerte von Hand eintragen.

## Entwicklungsschritt 03.12.2026 – begonnen

Prüfung: gespeicherte Extrem-/Kontrollfenster der Standpunkte 001, 005 und 009
gegen ihre vorhandenen Auswahlberichte abgleichen: Rasteridentität (Hemisphäre,
Slice, Rohzeile, Rohspalte), E57-Mittelpunktsnorm und Rohmittelpunkt nach Float32-
Rückwandlung. Kein erneutes Decodieren, keine Wiederholung der Anwesenheitsanalyse.
Betroffene Dateien: neues scripts/check_window_reports.py, neuer Prüfbericht
 docs/fensterbericht-pruefung.md, Plan.md und automation/Arbeitsstand.md.
Vorhandene Änderungen laut git diff/status bleiben erhalten. Projektkonventionen
in Plan.md und Nutzervorgaben gelesen; keine zusätzliche AGENTS.md gefunden.

Abgeschlossene Änderung: scripts/check_window_reports.py ergänzt; alle sechs
Berichte mit insgesamt 120 Fenstern erfolgreich gegen Auswahlberichte geprüft.
Kontrollen werden über Rasteridentität statt Listenposition zugeordnet; kurze
JSON-Rohwerte werden vor Vergleich nach Float32 zurückgewandelt. Maximale
Mittelpunktabweichung 2,1316282072803006e-14 m bei Toleranz 1e-8 m.
Offen: Gegenprobe mit absichtlich verfälschten Berichtskopien und Ergebnisdokumentation.
Nächster kleiner Schritt bleibt nach Abschluss dieses Laufs: unabhängige
Vorabauswahl für die Quantisierungsprüfung nach Entfernung/Elevation festlegen.

## Entwicklungsschritt 03.12.2026 – abgeschlossen

Ergebnis: 120/120 Mittelpunktzuordnungen und Distanz-/Fehlerwerte bestätigt.
Prüfung: python scripts/check_window_reports.py erfolgreich; zwei Verfälschungen
an Speicherkopien (Rasterspalte / E57-Distanz +1 mm) erwartungsgemäß abgewiesen.
Prüfbericht docs/fensterbericht-pruefung.md und bewährten Befund in Plan.md ergänzt.
Offene Probleme: physische Rasterzuordnung und kalibrierte Geometrie damit nicht
unabhängig nachgewiesen; Quantisierung außerhalb bisheriger Auswahl ungeprüft.
Keine Filter- oder Exportfreigabe. Bestehende Änderungen und Daten erhalten;
keine Steuerungsdateien, Aufgaben oder Laufzeitdaten geändert.
Genau ein nächster kleiner Schritt: unabhängige Positionen für die
Quantisierungsprüfung über Entfernung und Elevation vorab festlegen.
Lauf nach diesem Schritt beendet.

## Anschlussprüfung 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, git diff und letzten Arbeitsstand
geprüft. Mittelpunktprüfung ist abgeschlossen; sie wird nicht neu implementiert.
Jetzt ausschließlich bisher ungeprüfte Nachbarzellen der sechs vorhandenen
Extrem-/Kontrollfensterberichte auf Distanzfehler- und Statuskonsistenz prüfen.
Betroffene Dateien: scripts/check_window_reports.py, neuer gezielter Test
scripts/test_check_window_reports.py, docs/fensterbericht-pruefung.md, Plan.md
und automation/Arbeitsstand.md. Originalberichte bleiben unverändert.
Keine neue E57-Lesung, Kalibrierung oder Exportfreigabe.

Änderung abgeschlossen: Nachbarprüfung und gezielte Gegenproben ergänzt.
Prüfung steht unmittelbar an: sechs Originalberichte lesen, vier verfälschte
Speicherkopien abweisen. Offen bleiben unabhängige Quantisierung und Geometrie.
Nächster kleiner Schritt nach diesem Lauf: unabhängige Positionen für die
Quantisierungsprüfung über Entfernung und Elevation vorab festlegen.

## Anschlussprüfung 03.12.2026 – abgeschlossen

Ergebnis: alle sechs Berichte bestanden. 2.880 Nachbarvorkommen geprüft:
2.156 gültige Fehlerwerte exakt reproduziert (maximale Abweichung 0 m),
699 fehlende und 25 nicht angeforderte Zellen statuskonsistent.
Prüfungen: python scripts/check_window_reports.py; python -m unittest discover
-s scripts -p test_check_window_reports.py. Zwei Tests mit vier absichtlichen
Verfälschungen bestanden. Prüfbericht und Plan.md unmittelbar ergänzt.
Offene Probleme: interne Rechnung bestätigt keine unabhängige Zuordnung,
Quantisierung oder kalibrierte Geometrie. Export bleibt gesperrt.
Originaldaten und vorhandene Änderungen erhalten; Steuerungsdateien unberührt.
Genau ein nächster kleiner Schritt: unabhängige Positionen für die
Quantisierungsprüfung über Entfernung und Elevation vorab festlegen.
Lauf beendet; kein zweiter Entwicklungsschritt.

## Vorabauswahl Quantisierung 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, git diff und letzte Einträge gelesen.
Ausgangskontrolle: vorhandener Fensterprüfer bestätigt sechs Berichte, 120
Mittelpunkte und 2.880 Nachbarvorkommen; keine Analyse neu implementiert.
Jetzt ausschließlich die unabhängige Positionsmenge für die spätere
Quantisierungsprüfung festlegen: alle ursprünglichen festen Rasterstichproben
verwenden, ohne nach E57-Status, Nibble oder Distanzfehler auszuwählen.
Prüfung: Identitäten gegen ursprüngliche Auswahl, Eindeutigkeit, Dateihashes
und Verfügbarkeit der Rohwinkel. Betroffene Dateien: neuer Bericht
 docs/quantisierung-vorabauswahl.md, Plan.md, automation/Arbeitsstand.md.
Keine Originaldaten, Skripte oder Steuerungsdateien ändern.
Genau ein nächster kleiner Schritt nach diesem Lauf: fehlende unkalibrierte
Rohwinkel für diese festgelegten Positionen ergänzen.

## Vorabauswahl Quantisierung 03.12.2026 – abgeschlossen

Ergebnis: docs/quantisierung-vorabauswahl.md angelegt und Befund in Plan.md
ergänzt. Alle 10.080 festen Positionen bleiben enthalten; keine Auswahl nach
bereits bekanntem E57-Status oder Nibble. Distanzberichte durch SHA-256 fixiert,
Distanz-/Elevationsklassen und relative Rasterhypothese vorab dokumentiert.
Prüfungen: Fensterprüfer erfolgreich; lesender Vergleich aller neun Stichproben-
berichte bestätigt je 3.360 eindeutige, identische Positionslisten sowie gleiche
Quelle/Referenz. Roh-Elevation vorhanden: 4.264; fehlend: 5.816.
Offene Probleme: bisherige Kontextwinkel nur für positive Nibble-4-Fälle;
vollständige Elevationsschichtung und unabhängige Quantisierungsprüfung offen.
Keine kalibrierte Geometrie oder Exportfreigabe. Bestehende Änderungen erhalten.
Genau ein nächster kleiner Schritt: fehlende unkalibrierte Rohwinkel für die
festgelegte Positionsmenge ergänzen, ohne die Auswahl zu verändern.
Lauf beendet; kein zweiter Entwicklungsschritt.

## Rohwinkelergänzung 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich: sechs Fensterberichte mit 120 Mittelpunkten und 2.880
Nachbarvorkommen bestanden. Bestehende Änderungen bleiben erhalten.
Jetzt ausschließlich Diagnosewinkel für die festgelegten 10.080 Positionen aus
bereits gespeicherten Zeilenparametern ergänzen. Alle 315 benötigten Slice-/
Zeilenpaare sind in den Kontextberichten vertreten. Parameterübereinstimmung
innerhalb jeder Zeile und Reproduktion vorhandener Winkel vor Ausgabe prüfen.
Betroffene Dateien: neues scripts/complete_sample_angles.py, neue
 docs/attribute-angles-{001,005,009}.json, Plan.md, automation/Arbeitsstand.md.
Originalberichte unverändert; keine Kalibrierung oder Exportfreigabe.
Genau ein nächster kleiner Schritt: unabhängige E57-Quantisierung an der
festgelegten Positionsmenge nach Entfernung und Elevation prüfen.

Änderung abgeschlossen: scripts/complete_sample_angles.py ergänzt. Prüft feste
Dateihashes, unveränderte Stichproben, eindeutige Identitäten, widerspruchsfreie
Zeilenparameter und vorhandene Winkel vor Schreiben neuer Dateien. Prüfung
und Erzeugung stehen jetzt an. Offene Probleme: Quantisierung und Kalibrierung.
Nächster kleiner Schritt bleibt die unabhängige E57-Quantisierungsprüfung.

Ausgabeänderung abgeschlossen: drei neue Winkelberichte erzeugt, je 3.360
Positionen und 105 Zeilen. Alle 4.264 vorhandenen Winkel exakt reproduziert
(maximale Abweichung 0); 5.816 fehlende Winkel aus denselben Zeilenparametern
ergänzt. Alle Eingangsprüfungen bestanden. Noch offen: Gegenproben und
abschließende Dokumentation; nächster Schritt bleibt E57-Quantisierung.

## Rohwinkelergänzung 03.12.2026 – abgeschlossen

Ergebnis: alle 10.080 vorab festgelegten Positionen besitzen jetzt Diagnosewinkel
in separaten attribute-angles-Berichten; Originalberichte unverändert.
Reproduktion: python scripts/complete_sample_angles.py (nur bei noch nicht
vorhandenen Ausgaben; bestehende Dateien werden absichtlich abgewiesen).
Prüfungen: fixierte SHA-256 aller drei Distanzberichte, unveränderte Originalfelder,
315 widerspruchsfreie Zeilen, 4.264 exakt reproduzierte Kontextwinkel.
Zusätzlich alle Ausgabeidentitäten einschließlich Reihenfolge und endliche
Elevationen in [-90,90] geprüft. Drei verfälschte Speicherkopien (Zeilenparameter,
Winkel, Rasterspalte) wurden abgewiesen. Bewährten Befund in Plan.md ergänzt.
Offene Probleme: Wiederverwendung gespeicherter Parameter ist keine unabhängige
Winkelvalidierung; E57-Quantisierung, kalibrierte Geometrie, RGB und Panoramen
bleiben offen. Keine Exportfreigabe. Steuerungsdateien unverändert.
Genau ein nächster kleiner Schritt: unabhängige E57-Quantisierung an der
festgelegten Positionsmenge nach Entfernung und Elevation prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt.

## Datenverfügbarkeit Quantisierung 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, git diff/status und letzte
Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich
mit python scripts/check_window_reports.py bestanden: sechs Berichte, 120
Mittelpunkte, 2.880 Nachbarvorkommen. Abgeschlossene Analyse bleibt erhalten.
Jetzt ausschließlich prüfen, ob die festgelegten Stichproben bereits E57-XYZ
und Attributauflösung für die nächste Quantisierungsprüfung enthalten.
Erste Sichtung: Distanzbericht enthält Status, aber kein XYZ; Winkelbericht
enthält nur Diagnosewinkel. Bei bestätigter Lücke nur Zustand und Abhilfe
dokumentieren, keine neue E57-Lesung oder Implementierung beginnen.
Betroffene Dateien: docs/quantisierung-datenverfuegbarkeit.md (neu), Plan.md,
automation/Arbeitsstand.md. Originalberichte und Steuerungsdateien unverändert.
Genau ein nächster kleiner Schritt: fehlende E57-XYZ an den festgelegten
Rasterpositionen mit dem vorhandenen Reader in einen separaten Bericht übernehmen.

## Datenverfügbarkeit Quantisierung 03.12.2026 – abgeschlossen

Änderung abgeschlossen: docs/quantisierung-datenverfuegbarkeit.md angelegt;
bestätigten Befund in Plan.md ergänzt. Zwölf Berichte enthalten identische
Positionslisten und Quellen; alle drei fixierten Distanzbericht-Hashes stimmen.
3.456 gültige und 6.624 fehlende Positionen gezählt. E57-XYZ und Attributauflösung
fehlen in diesen Stichprobenberichten. Drei Referenzpfade existieren; E57-Inhalte
nicht erneut gelesen. Vorhandener Reader erwartet Fenster statt Stichproben.
Prüfungen: Fensterprüfer erfolgreich; lesende Identitäts-/Hash-/Feldkontrolle
aller zwölf Berichte erfolgreich. Reproduktionscode im neuen Bericht enthalten.
Offene Probleme: fehlende E57-XYZ verhindern die geplante Rastermessung anhand
dieser Berichte; keine kalibrierte Geometrie oder Exportfreigabe nachgewiesen.
Keine derzeit belegte Notwendigkeit menschlicher Abhilfe oder zusätzlicher Rechte.
Genau ein nächster kleiner Schritt: separaten Probe-Reader für die fixierte
Stichprobenliste auf Basis des vorhandenen Readerpfads ergänzen und gezielt testen.
Vorhandene Änderungen erhalten, keine Steuerungsdateien verändert.
Lauf beendet; kein zweiter Entwicklungsschritt.

Abschlussprüfung: Reproduktionscode direkt aus dem neuen Markdown-Bericht
extrahiert und erfolgreich ausgeführt; git diff --check ohne Befund.
Erster Extraktionsaufruf scheiterte an PowerShell-Backtickauswertung;
mit chr(96) korrigiert, keine Dateiänderung dafür erforderlich.
Nächster kleiner Schritt unverändert: separaten Probe-Reader für die fixierte
Stichprobenliste ergänzen und gezielt testen. Keine weitere Arbeit gestartet.

## Probe-Reader-Eingangsprüfung 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, Diff/status und letzte Protokolle
im Arbeitsstand gelesen. Vorhandener Fensterprüfer bestätigt sechs Berichte,
120 Mittelpunkte und 2.880 Nachbarvorkommen; bestehende Änderungen bleiben erhalten.
Der nächste Reader-Schritt wird auf seine separat prüfbare Eingangsvalidierung
begrenzt: fixierte Distanzbericht-Hashes, Stichprobenzahl, eindeutige Roh-/E57-
Identitäten und unveränderte Statusfälle vor jeder späteren E57-Lesung prüfen.
Betroffene Dateien: scripts/check_sample_probe_input.py (neu),
scripts/test_sample_probe_input.py (neu), Plan.md und automation/Arbeitsstand.md.
Keine Originaldaten oder Steuerungsdateien ändern, keine E57-Vollauswertung.
Genau ein nächster kleiner Schritt: Probe-Reader an diese geprüfte Eingabe anbinden
und E57-XYZ sowie Attributtypen in einen separaten Bericht übernehmen.

Änderung abgeschlossen: separate Eingangsprüfung und vier gezielte Tests ergänzt.
Prüfungen folgen unmittelbar: alle drei fixierten Berichte und Gegenproben für
Hashänderung, Doppelindizes, ungültige Felder sowie ausgelassene Stichproben.
Offen bleiben E57-Reader-Anbindung, XYZ und Attributtypen; keine Exportfreigabe.
Genau ein nächster kleiner Schritt bleibt die Reader-Anbindung an diese Eingabe.

## Probe-Reader-Eingangsprüfung 03.12.2026 – abgeschlossen

Ergebnis: scripts/check_sample_probe_input.py prüft die drei fixierten
Distanzberichte rein lesend. Alle 10.080 Positionen besitzen eindeutige Roh-
und E57-Identitäten; 3.456 valid und 6.624 missing bleiben unverändert enthalten.
Prüfungen: python scripts/check_sample_probe_input.py erfolgreich;
python -m unittest discover -s scripts -p test_sample_probe_input.py:
vier Tests bestanden, einschließlich sieben Feld-/Doppelindex-Verfälschungen,
Hashänderung und ausgelassener Stichprobe. Unveränderte Reihenfolge und Inhalte
explizit geprüft. Ausgangsvergleich mit check_window_reports.py erfolgreich.
Bewährten Befund in Plan.md ergänzt. Bestehende Änderungen erhalten.
Offene Probleme: Eingangsprüfung ersetzt keine Prüfung der Rasterabbildung
gegen Rohmetadaten oder E57; XYZ, Attributtypen und Quantisierung weiterhin offen.
Keine kalibrierte Geometrie oder Exportfreigabe. Keine Zusatzrechte erforderlich.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte Eingabe anbinden
und E57-XYZ sowie Attributtypen in einen separaten Bericht übernehmen.
Lauf beendet; keine E57-Vollauswertung und kein zweiter Schritt gestartet.

## Stichproben-Rasterabbildung 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände gelesen.
Ausgangsvergleich mit check_window_reports.py bestätigt sechs Berichte, 120
Mittelpunkte und 2.880 Nachbarvorkommen. Keine Analyse neu implementiert.
Jetzt nur die feste Stichprobeneingabe gegen den vorhandenen Rasterbericht
prüfen: Quelldatei, Slice-Zeilenbereich, Rastergrenzen und Hemisphärenabbildung.
Betroffene Dateien: scripts/check_sample_probe_input.py,
scripts/test_sample_probe_input.py, Plan.md, automation/Arbeitsstand.md.
Keine neue E57-Lesung. Die Reader-Anbindung wird damit um eine separat prüfbare
Voraussetzung ergänzt; interne Konsistenz bestätigt keine physische Geometrie.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte Eingabe anbinden
und E57-XYZ sowie Attributtypen in einen separaten Bericht übernehmen.

Änderung abgeschlossen: Rasterabbildung und Slice-Zuordnung in die vorhandene
Eingangsprüfung aufgenommen; zwei gezielte Tests ergänzt. Prüfung folgt jetzt
an allen drei fixierten Berichten sowie synthetischen Rand-/Verfälschungsfällen.
Offen bleiben E57-XYZ, Attributtypen und unabhängige Geometrievalidierung.
Genau ein nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.




## Stichproben-Rasterabbildung 03.12.2026 – abgeschlossen

Ergebnis: alle 10.080 Positionen stimmen mit dem vorhandenen Rasterbericht
überein: eindeutiger Standpunktname, Slice-Zeilenbereich und direkte Abbildung
beider Hemisphären. Reihenfolge, Inhalte und Status bleiben unverändert.
Prüfungen: python scripts/check_sample_probe_input.py erfolgreich;
python -m unittest discover -s scripts -p test_sample_probe_input.py:
sechs Tests bestanden. Neue Gegenproben: vier falsche Index-/Slice-Zuordnungen
abgewiesen; Zenit, beide äußeren zulässigen Spalten und Zeilengrenzen geprüft.
Sechs ungültige Rand-/Typfälle abgewiesen. Befund in Plan.md festgehalten.
Offene Probleme: Rasterbericht ist gespeicherte Evidenz, keine neue unabhängige
Prüfung der Rohmetadaten oder E57-Dateien. E57-XYZ, Attributtypen, Quantisierung
und kalibrierte Geometrie bleiben offen. Keine Exportfreigabe.
Vorhandene Änderungen erhalten; Steuerungsdateien unberührt, keine Zusatzrechte.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte Eingabe anbinden
und E57-XYZ sowie Attributtypen in einen separaten Bericht übernehmen.
Lauf beendet; kein zweiter Schritt gestartet.

## Fensterstatistik-Abgleich 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände geprüft. Ausgangsvergleich der sechs vorhandenen Fensterberichte
bestanden (120 Mittelpunkte, 2.880 Nachbarvorkommen). Bestehende Änderungen bleiben.
Jetzt nur die bisher nicht geprüften Statistikzähler für gültige Nachbarn,
Fehler ab 10 mm und gleichgerichtete große Fehler aus den Fensterwerten reproduzieren.
Betroffene Dateien: scripts/check_window_reports.py, scripts/test_check_window_reports.py,
docs/fensterbericht-pruefung.md, Plan.md und automation/Arbeitsstand.md.
Keine neue Rohdaten-/E57-Lesung und keine Kalibrierungs- oder Exportfreigabe.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte feste
Stichprobeneingabe anbinden und XYZ sowie Attributtypen separat übernehmen.

Änderung abgeschlossen: drei Statistikzähler je Fenster werden aus den geprüften
Nachbarfehlern reproduziert; Gegenproben ändern nur Speicherkopien (Zähler +1,
Boolescher Wert und Text). Prüfung aller sechs Originalberichte folgt unmittelbar.
Offen bleiben Reader-Anbindung, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.

## Fensterstatistik-Abgleich 03.12.2026 – abgeschlossen

Ergebnis: 360 Statistikzähler in allen sechs Berichten / 120 Fenstern aus den
geprüften Einzelwerten reproduziert. Plan.md und Prüfbericht unmittelbar ergänzt.
Prüfungen: python scripts/check_window_reports.py erfolgreich;
python -m unittest discover -s scripts -p test_check_window_reports.py:
drei Tests bestanden, einschließlich neun Statistik- und vier Nachbar-Verfälschungen.
Offene Probleme: RMS, Kantenzähler und Variationssummen damit nicht zusätzlich
geprüft; E57-XYZ der festen Stichprobe, Attributtypen, Quantisierung und kalibrierte
Geometrie weiter offen. Keine Geometrie- oder Exportfreigabe.
Vorhandene Änderungen und Originalberichte erhalten, Steuerungsdateien unberührt.
Keine Zusatzrechte benötigt. Genau ein nächster kleiner Schritt: Probe-Reader
an die geprüfte feste Stichprobeneingabe anbinden und XYZ sowie Attributtypen
separat übernehmen. Lauf beendet; kein zweiter Schritt begonnen.

## Fenster-RMS-Abgleich 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen. Ausgangsvergleich: sechs Fensterberichte, 120 Mittelpunkte
und 2.880 Nachbarvorkommen bestanden. Bestehende Änderungen bleiben erhalten.
Jetzt ausschließlich den noch ungeprüften Nachbar-RMS aus den geprüften
Einzelfehlern reproduzieren, einschließlich fehlender Nachbarn und Nullfall.
Betroffene Dateien: scripts/check_window_reports.py, scripts/test_check_window_reports.py,
docs/fensterbericht-pruefung.md, Plan.md und automation/Arbeitsstand.md.
Keine neue Rohdaten-/E57-Lesung oder Exportfreigabe. Keine Zusatzrechte nötig.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte feste
Stichprobeneingabe anbinden und XYZ sowie Attributtypen separat übernehmen.

Änderung abgeschlossen: Nachbar-RMS-Prüfung mit endlichem, nichtnegativem
Zahlenwert beziehungsweise null ohne gültige Nachbarn ergänzt. Zwei gezielte
Tests für sieben Verfälschungen und einen isolierten Mittelpunkt hinzugefügt.
Prüfung folgt unmittelbar an sechs Berichten und allen Fensterprüfer-Tests.
Offen bleiben Kantenzähler, Variationssummen, Reader-Anbindung und Geometrie.
Genau ein nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.

## Fenster-RMS-Abgleich 03.12.2026 – abgeschlossen

Ergebnis: alle 120 Nachbar-RMS-Werte der sechs vorhandenen Fensterberichte exakt
reproduziert, maximale Abweichung 0 m. Plan.md und Prüfbericht ergänzt.
Prüfungen: python scripts/check_window_reports.py erfolgreich;
python -m unittest discover -s scripts -p test_check_window_reports.py:
fünf Tests bestanden, einschließlich sieben RMS-Verfälschungen und isoliertem
Mittelpunkt (null erforderlich, numerische Null abgewiesen).
Offene Probleme: Kantenzähler und Variationssummen noch ungeprüft; E57-XYZ und
Attributtypen der festen Stichprobe, Quantisierung und kalibrierte Geometrie offen.
Keine Exportfreigabe. Originalberichte und bestehende Änderungen erhalten;
Steuerungsdateien unberührt, keine Zusatzrechte benötigt.
Genau ein nächster kleiner Schritt: Probe-Reader an die geprüfte feste
Stichprobeneingabe anbinden und XYZ sowie Attributtypen separat übernehmen.
Lauf beendet; kein zweiter Schritt begonnen.

Abschlusskontrolle: git diff --check ohne Befund. Keine weitere Arbeit gestartet.

## Fenster-Kantenzähler 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich aller sechs vorhandenen Fensterberichte bestanden.
Jetzt ausschließlich den noch offenen Kantenzähler paired_edges reproduzieren:
horizontale/vertikale Kanten zwischen positiven gültigen Paaren, jeweils einmal.
Betroffene Dateien: scripts/check_window_reports.py, scripts/test_check_window_reports.py,
docs/fensterbericht-pruefung.md, Plan.md und automation/Arbeitsstand.md.
Bestehende Änderungen bleiben erhalten. Keine neue E57-Lesung oder Exportfreigabe.
Genau ein nächster kleiner Schritt: Probe-Reader an die fixierte Stichprobeneingabe
anbinden und XYZ sowie Attributtypen separat übernehmen.

Änderung abgeschlossen: Kantenzählerprüfung und gezielte Gegenproben ergänzt;
der isolierte Mittelpunkt im bestehenden RMS-Test enthält jetzt null Kanten.
Prüfung der sechs Berichte und aller Fensterprüfer-Tests folgt unmittelbar.
Offen: Variationssummen, Probe-Reader und Geometrievalidierung.
Genau ein nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.

## Fenster-Kantenzähler 03.12.2026 – abgeschlossen

Ergebnis: alle 120 Kantenzähler in sechs Extrem-/Kontrollfensterberichten
reproduziert. Plan.md und Prüfbericht unmittelbar ergänzt.
Prüfungen: python scripts/check_window_reports.py erfolgreich;
python -m unittest discover -s scripts -p test_check_window_reports.py:
sieben Tests bestanden, einschließlich vier Zähler-Verfälschungen sowie
vollständigem Raster, inneren/äußeren Fehlstellen und leerem Referenzraster.
git diff --check ohne Befund vor der abschließenden Dokumentation.
Offene Probleme: Variationssummen, E57-XYZ/Attributtypen der festen Stichprobe,
Quantisierung und kalibrierte Geometrie bleiben offen. Keine Exportfreigabe.
Bestehende Änderungen und Originalberichte erhalten, Steuerungsdateien unberührt;
keine Zusatzrechte benötigt. Genau ein nächster kleiner Schritt: Probe-Reader
an die fixierte Stichprobeneingabe anbinden und XYZ sowie Attributtypen separat
übernehmen. Lauf beendet; kein zweiter Schritt begonnen.

## Fenster-Variationssummen 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände gelesen.
Ausgangsvergleich der sechs vorhandenen Fensterberichte bestanden (120 Fenster).
Jetzt nur die noch offenen Roh-/E57-Variationssummen über dieselben positiven
horizontalen/vertikalen Kanten reproduzieren; Rohwerte als Float32 rekonstruieren.
Betroffene Dateien: scripts/check_window_reports.py, scripts/test_check_window_reports.py,
docs/fensterbericht-pruefung.md, Plan.md und automation/Arbeitsstand.md.
Bestehende Änderungen bleiben erhalten; keine neue E57-Lesung oder Exportfreigabe.
Genau ein nächster kleiner Schritt: Probe-Reader an die fixierte Stichprobeneingabe
anbinden und XYZ sowie Attributtypen separat übernehmen.

Änderung abgeschlossen: beide Variationssummen im Fensterprüfer ergänzt,
14 Verfälschungsfälle und synthetische Kanten-/Fehlstellenprüfung hinzugefügt.
Prüfung der sechs Berichte und aller Fensterprüfer-Tests folgt unmittelbar.
Offen bleiben Probe-Reader, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt bleibt die Probe-Reader-Anbindung.

## Fenster-Variationssummen 03.12.2026 – abgeschlossen

Ergebnis: alle 240 Roh-/E57-Variationssummen der 120 Fenster exakt reproduziert,
maximale Abweichung 0 m. Bewährten Befund in Plan.md und Prüfbericht festgehalten.
Prüfungen: python scripts/check_window_reports.py erfolgreich (sechs Berichte);
python -m unittest discover -s scripts -p test_check_window_reports.py:
neun Tests bestanden, einschließlich 14 Variations-Verfälschungen, zentraler
Stufen und Fehlstellen sowie leerem Referenzraster. Originalberichte unverändert.
Offene Probleme: E57-XYZ/Attributtypen der festen Stichprobe, Quantisierung und
kalibrierte Geometrie bleiben offen. Keine Geometrie- oder Exportfreigabe.
Bestehende Änderungen erhalten; Steuerungsdateien unberührt, keine Zusatzrechte.
Genau ein nächster kleiner Schritt: Probe-Reader an die fixierte Stichprobeneingabe
anbinden und XYZ sowie Attributtypen separat übernehmen.
Lauf beendet; kein zweiter Schritt begonnen.

## Fortsetzungsverweis 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen. Der kleine reproduzierbare Ausgangsvergleich mit
python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster.
Die Fensterprüfungen sind abgeschlossen; der Kopf dieses Arbeitsstands nennt
jedoch noch ihre Erstprüfung als nächsten Schritt und einen veralteten Status.
Jetzt ausschließlich diese Fortsetzungsverweise mit dem belegten Stand abgleichen.
Betroffene Dateien: automation/Arbeitsstand.md und Plan.md (Abschnitt 9).
Keine neue Analyse, keine Rohdaten-/E57-Lesung und keine Steuerungsänderung.
Prüfung: vorhandene Fensterprüfer-Tests sowie Diffkontrolle der Dokumentation.
Offen: E57-XYZ/Attributtypen der festen Stichprobe, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: einen separaten Probe-Reader an die fixierte
Stichprobeneingabe anbinden und mit synthetischen E57-Daten gezielt testen.

Änderung abgeschlossen: veralteten Kopfstatus und erledigten Erstauftrag im
Arbeitsstand korrigiert; Plan.md Abschnitt 9 benennt die vorhandene Prüfevidenz
und den konkreten Reader-Anschluss samt begrenztem synthetischem Testumfang.
Historische Einrichtungsdaten ausdrücklich als historischen Befund erhalten.
Prüfung der neun vorhandenen Fensterprüfer-Tests und git diff --check folgt jetzt.
Offen bleiben E57-XYZ/Attributtypen, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt: separaten Probe-Reader anbinden und mit
synthetischen E57-Daten testen. Keine Reader-Implementierung in diesem Lauf.

## Fortsetzungsverweis 03.12.2026 – abgeschlossen

Ergebnis: Arbeitsstand-Kopf und Plan.md Abschnitt 9 stimmen jetzt mit den
abgeschlossenen Fensterprüfungen überein. Erledigte Erstprüfung wird nicht
mehr als offener Folgeauftrag genannt. Bewährte Ergebnisse in Plan.md erhalten.
Prüfungen: sechs vorhandene Fensterberichte / 120 Fenster bestanden;
maximale Mittelpunktabweichung 2,1316282072803006e-14 m, Nachbarfehler-, RMS-
und Variationsrestabweichung jeweils 0 m. Neun Fensterprüfer-Tests bestanden;
git diff --check ohne Befund. Änderungen ausschließlich an den beiden
Fortsetzungsdokumenten; bestehende Änderungen und Originalberichte erhalten.
Offene Probleme: E57-XYZ/Attributtypen der fixierten Stichprobe fehlen weiterhin;
Quantisierung und kalibrierte Geometrie nicht nachgewiesen, keine Exportfreigabe.
Keine Zusatzrechte benötigt, keine Steuerungsdateien oder Laufzeitdaten geändert.
Genau ein nächster kleiner Schritt: separaten Probe-Reader an die fixierte
Stichprobeneingabe anbinden und mit synthetischen E57-Daten gezielt testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Probe-Reader-Übergabe 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände gelesen.
Ausgangsvergleich der sechs Fensterberichte / 120 Fenster bestanden; abgeschlossene
Analysen werden nicht neu implementiert. Jetzt als begrenzten Teil der Reader-Anbindung
geprüfte Stichproben als separate Übergabedatei bereitstellen: Hash- und Rasterprüfung
vor dem Schreiben, Reihenfolge und Inhalte erhalten, vorhandene Ausgaben ablehnen.
Betroffene Dateien: scripts/check_sample_probe_input.py,
scripts/test_sample_probe_input.py, Plan.md und automation/Arbeitsstand.md.
Keine E57-Lesung in diesem Schritt. Prüfung mit temporären synthetischen Eingaben
und den drei fixierten Originalberichten, keine Installation oder Zusatzrechte.
Offen: Reader, E57-XYZ/Attributtypen und Quantisierung; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: den E57-Probe-Reader an die geprüfte Übergabedatei
anbinden und mit synthetischen E57-Daten testen.

Änderung abgeschlossen: optionales --output erzeugt erst nach vollständiger Hash-
und Rasterprüfung eine neue Übergabedatei mit unveränderten Berichten und Herkunfts-
Hashes. Exklusives Anlegen schützt vorhandene Dateien. Zwei Tests ergänzt für
Inhalts-/Reihenfolgetreue, Überschreibschutz und fehlende Ausgabe bei Prüfungsfehlern.
Prüfung folgt unmittelbar; Reader und Quantisierung bleiben offen.
Genau ein nächster kleiner Schritt bleibt der E57-Reader-Anschluss samt synthetischem Test.

## Probe-Reader-Übergabe 03.12.2026 – abgeschlossen

Ergebnis: optionale separate Übergabe nach vollständiger Prüfung implementiert.
Alle drei Berichte mit insgesamt 10.080 Positionen bleiben in Inhalt, Reihenfolge
und Status erhalten; Herkunfts-Hashes mitgegeben, geometry_verified bleibt false.
Prüfungen: python -m unittest discover -s scripts -p test_sample_probe_input.py:
acht Tests bestanden. Neue Gegenproben bestätigen unveränderte vorhandene Ausgabe
bei erneutem Schreiben und keine Ausgabe bei Hash-/Rasterprüfungsfehlern.
python scripts/check_sample_probe_input.py bestätigt 3.456 valid und 6.624 missing.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden. git diff --check
ohne Befund (nur vorhandene Zeilenende-Hinweise). Plan.md um Befund und Übergabeformat
ergänzt. Getestet wurde die Übergabe realer gespeicherter Berichte in temporäre Dateien,
keine synthetische E57-Datei und keine neue Lesung der E57-Referenzen.
Offene Probleme: Reader-Anschluss, E57-XYZ/Attributtypen, Quantisierung und kalibrierte
Geometrie bleiben offen. Übergabedateien beim Reader-Einlesen erneut validieren.
Keine Exportfreigabe. Bestehende Änderungen und Originalberichte erhalten;
Steuerungsdateien unberührt, keine Zusatzrechte erforderlich.
Genau ein nächster kleiner Schritt: E57-Probe-Reader an die geprüfte Übergabedatei
anbinden und mit synthetischen E57-Daten gezielt testen.
Lauf beendet; kein zweiter Schritt begonnen.

## Probe-Übergabe beim Einlesen prüfen 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände gelesen.
Ausgangsvergleich mit python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster; Nachbar-, RMS- und Variationsrestabweichung 0 m.
Jetzt nur die offene erneute Validierung der Übergabe beim Einlesen ergänzen:
Inhalte, Reihenfolge, Herkunft und Freigabestatus gegen frisch geprüfte Quellen.
Betroffene Dateien: scripts/check_sample_probe_input.py,
scripts/test_sample_probe_input.py, Plan.md und automation/Arbeitsstand.md.
Gezielte Tests für manipulierte Übergaben; keine neue E57-Lesung.
Bestehende Änderungen bleiben erhalten; keine Zusatzrechte erforderlich.
Offen: Reader-Anschluss, E57-XYZ/Attributtypen, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: E57-Probe-Reader an die erneut geprüfte
Übergabe anbinden und mit synthetischen E57-Daten testen.

Änderung abgeschlossen: load_probe_input und CLI --input ergänzt; vollständiger
Vergleich gegen frisch hash- und rastergeprüfte Quellen einschließlich Typen,
Reihenfolge und geometry_verified=false. Drei Tests für unverändertes Einlesen,
acht Übergabeverfälschungen und erneute Quellenprüfung ergänzt.
Prüfung folgt unmittelbar. Offen bleiben E57-Reader und Geometrienachweis.
Genau ein nächster kleiner Schritt bleibt der Reader-Anschluss samt synthetischem E57-Test.

## Probe-Übergabe beim Einlesen prüfen 03.12.2026 – abgeschlossen

Ergebnis: Übergaben können mit --input erneut gegen frisch hash- und rastergeprüfte
Quellen geprüft werden. Inhalt, Reihenfolge, Herkunft und Freigabestatus bleiben
verbindlich; auch numerische Null statt false wird abgewiesen. Plan.md ergänzt.
Prüfungen: python -m unittest discover -s scripts -p test_sample_probe_input.py:
elf Tests bestanden. Acht manipulierte Übergaben abgewiesen; Hash- und
Rasterprüfungsfehler der Quellen werden beim erneuten Einlesen weitergegeben.
Unveränderte Übergabe aller 10.080 Positionen erfolgreich gelesen, Datei erhalten.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden.
Offene Probleme: E57-Reader-Anschluss, XYZ/Attributtypen, Quantisierung und
kalibrierte Geometrie bleiben offen. Keine neue E57-Lesung oder Exportfreigabe.
Bestehende Änderungen erhalten; Steuerungsdateien und Laufzeitdaten unberührt.
Keine Zusatzrechte benötigt. Genau ein nächster kleiner Schritt: E57-Probe-Reader
an die erneut geprüfte Übergabe anbinden und mit synthetischen E57-Daten testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

Abschlusskontrolle: git diff --check ohne Befund (bestehende Zeilenende-Hinweise);
CLI-Hilfe zeigt --input und --output als gegenseitig ausschließende Optionen.
Keine weitere Arbeit gestartet.

## Probe-Ergebniszuordnung 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände gelesen.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden; maximale
Mittelpunktabweichung 2,1316282072803006e-14 m, übrige Restabweichungen 0 m.
Jetzt nur die Ergebniszuordnung als begrenzten Teil der Reader-Anbindung ergänzen:
E57-Zellen gegen feste Positionen und Status prüfen, Reihenfolge und Originalwerte
bewahren, doppelte/unbekannte Zellen und ungültige XYZ ablehnen.
Betroffene Dateien: scripts/sample_probe_results.py,
scripts/test_sample_probe_results.py, Plan.md und automation/Arbeitsstand.md.
Prüfung mit synthetischen Zellen, ausdrücklich keine synthetische E57-Datei und
keine neue E57-Lesung. Bestehende Änderungen bleiben erhalten.
Offen: E57-Reader, Attributtypen, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt: E57-Probe-Reader mit dieser Ergebniszuordnung
und erneut geprüfter Übergabe verbinden und an synthetischer E57-Datei testen.

Änderung abgeschlossen: separate Ergebniszuordnung und drei gezielte Tests ergänzt.
Prüfung folgt unmittelbar; nur synthetische Zellen, noch kein E57-Reader-Anschluss.
Offen bleiben Attributtypen, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt bleibt der Reader-Anschluss samt synthetischem E57-Test.

## Probe-Ergebniszuordnung 03.12.2026 – abgeschlossen

Ergebnis: Ergebniszuordnung in scripts/sample_probe_results.py ergänzt und in
Plan.md festgehalten. Originalstichproben und XYZ werden kopiert, Reihenfolge
bleibt erhalten. Fehlende gelesene Positionen werden als missing abgeglichen;
Statuswechsel, doppelte/unbekannte Zellen und ungültige XYZ werden abgewiesen.
Prüfungen: drei neue Tests mit synthetischen Zellen bestanden, einschließlich
unveränderter Eingaben, Reihenfolge, Fehlstellen und neun Status-/Index-/XYZ-
Gegenproben; elf vorhandene Eingangsprüfungen bestanden. Ausgangsvergleich:
sechs Fensterberichte / 120 Fenster erfolgreich. git diff --check ohne Befund
(nur bestehende Zeilenende-Hinweise). Keine E57-Datei in diesem Schritt gelesen.
Offene Probleme: Reader-Anschluss, Übernahme der Attributtypen, Quantisierung und
kalibrierte Geometrie bleiben offen. Ergebniszuordnung ersetzt nicht die erneute
Hash-/Rasterprüfung der Übergabe. Keine Exportfreigabe, keine Zusatzrechte nötig.
Bestehende Änderungen und Originalberichte erhalten; Steuerungsdateien unberührt.
Genau ein nächster kleiner Schritt: E57-Probe-Reader mit dieser Ergebniszuordnung
und erneut geprüfter Übergabe verbinden und an synthetischer E57-Datei testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Geprüfte Übergabe mit Ergebniszuordnung verbinden 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte Arbeitsstände
geprüft. Ausgangsvergleich mit python scripts/check_window_reports.py erfolgreich:
sechs Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; Nachbar-, RMS- und Variationsrestabweichung 0 m.
Jetzt nur einen gemeinsamen Aufruf ergänzen: Übergabe erneut prüfen, anschließend
je Standpunkt einen injizierten Leser aufrufen und Ergebnisse zuordnen.
Betroffene Dateien: scripts/sample_probe_results.py,
scripts/test_sample_probe_results.py, Plan.md und automation/Arbeitsstand.md.
Gezielte Prüfung mit echten Übergabedaten und synthetischen Zellen; noch keine
E57-Dateilesung. Vorhandene Änderungen bleiben erhalten, keine Zusatzrechte nötig.
Offen: konkreter E57-Leser, Attributtypen, Quantisierung und kalibrierte Geometrie.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an diesen Aufruf anbinden
und an einer synthetischen E57-Datei testen.

Änderung abgeschlossen: run_probe verbindet erneute Gesamtprüfung, injizierten
Leser und bestehende Ergebniszuordnung; Eingabekopien schützen vor Leseränderungen.
Zwei Integrationstests ergänzt; Prüfung folgt unmittelbar. Noch keine E57-Lesung.
Offen: konkreter Leser, Attributtypen und Geometrienachweis.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## Geprüfte Übergabe mit Ergebniszuordnung verbinden 03.12.2026 – abgeschlossen

Ergebnis: run_probe prüft die gesamte Übergabe vor dem ersten Leseraufruf und
verbindet je Standpunkt einen injizierten Leser mit merge_probe_results.
Berichtskopien isolieren Leseränderungen; Reihenfolge, Quellenpfade und Eingabe-Hashes
bleiben erhalten. Die Hashes belegen ausschließlich die Stichprobeneingabe.
Plan.md um bewährtes Ergebnis und Aufruf ergänzt.
Prüfungen: python -m unittest discover -s scripts -p test_sample_probe_results.py:
fünf Tests bestanden; python -m unittest discover -s scripts -p test_sample_probe_input.py:
elf Tests bestanden. Alle 10.080 Positionen aus echter Übergabe mit synthetischen
Zellen zugeordnet; veränderte Übergabe und Quellenfehler verhindern den Leseraufruf.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden.
Offene Probleme: konkreter E57-Leser, Attributtypen, Quantisierung und kalibrierte
Geometrie. Keine E57-Dateilesung und keine Exportfreigabe in diesem Schritt.
Vorhandene Änderungen erhalten, Steuerungsdateien unberührt, keine Zusatzrechte nötig.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden und
an einer synthetischen E57-Datei testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## XYZ-Attributtypen getrennt übernehmen 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden; maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restabweichungen 0 m.
Jetzt als begrenzten Teil der Leser-Anbindung eine strukturierte Leserantwort
mit Zellen und separaten XYZ-Attributtypen ergänzen; bestehende Zell-Leser bleiben
unterstützt und erhalten ausdrücklich keine behaupteten Attributtypen.
Betroffene Dateien: scripts/sample_probe_results.py,
scripts/test_sample_probe_results.py, Plan.md und automation/Arbeitsstand.md.
Prüfung: synthetische Metadaten, Kopierisolation und fehlerhafte Typangaben.
Offen: konkreter E57-Leser, reale Metadaten und Quantisierung; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an den geprüften Aufruf
anbinden und an einer synthetischen E57-Datei testen.

Änderung abgeschlossen: strukturierte Leserantwort und getrennte, kopierte
XYZ-Typmetadaten ergänzt. Ohne Metadaten bleibt xyz_attribute_types ausdrücklich
null. Zwei gezielte Tests ergänzt; Prüfung folgt unmittelbar.
Offen bleiben E57-Lesung und tatsächliches Koordinatenraster.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## XYZ-Attributtypen getrennt übernehmen 03.12.2026 – abgeschlossen

Ergebnis: run_probe übernimmt optional cells und xyz_attribute_types als
strukturierte Leserantwort. XYZ-Typnamen, Grenzen und Skalierungsparameter werden
strukturell geprüft und separat kopiert; ohne Metadaten ausdrücklich null.
Koordinaten werden weder gerundet noch anhand dieser Metadaten verändert.
Plan.md um Ergebnis und konkreten Callback-Datenvertrag ergänzt.
Prüfungen: sieben Tests in test_sample_probe_results.py und elf Tests in
 test_sample_probe_input.py bestanden. Synthetische Single-/Double-/Integer-/
ScaledInteger-Metadaten, Kopierisolation und elf fehlerhafte Metadatensätze geprüft.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden.
git diff --check ohne Befund, nur bestehende Zeilenende-Hinweise.
Offene Probleme: konkreter E57-Leser und Herkunft der Typmetadaten, unabhängige
Quantisierung sowie kalibrierte Geometrie bleiben unbewiesen. Keine neue E57-Lesung,
keine Exportfreigabe. Bestehende Änderungen erhalten; Steuerungsdateien unberührt.
Keine Zusatzrechte benötigt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Rasteridentitäten als Regression absichern 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte Arbeitsstände
geprüft. Ausgangsvergleich mit python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; Nachbar-, RMS- und Variationsrestabweichung 0 m.
Jetzt ausschließlich die bereits bewährte Zuordnung über Rasteridentitäten als
Regression absichern: unabhängig umsortierte Kontrollfenster und Auswahlpunkte
müssen dasselbe Ergebnis liefern; doppelte und fremde Identitäten müssen scheitern.
Betroffene Dateien: scripts/test_check_window_reports.py, Plan.md und
 automation/Arbeitsstand.md. Nur Speicherkopien vorhandener Berichte verändern.
Keine neue Analyseimplementierung, E57-Lesung oder Exportfreigabe.
Offen: konkreter E57-Leser, reale Typmetadaten, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.

Änderung abgeschlossen: zwei Regressionstests für unabhängige Listenreihenfolge
und drei Identitätsverfälschungen ergänzt. Originalberichte und Prüfer unverändert.
Prüfung folgt unmittelbar. Offen bleiben konkreter E57-Leser und Geometrienachweis.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## Rasteridentitäten als Regression absichern 03.12.2026 – abgeschlossen

Ergebnis: zwei Tests ergänzt; unabhängige Umsortierungen von Kontrollfenstern und
Auswahlpunkten erhalten das vollständige Prüfergebnis. Drei Gegenproben erkennen
doppelte Fenster, doppelte Auswahlpunkte und eine fremde Rasteridentität.
Bewährtes Ergebnis in Plan.md ergänzt; bestehende Änderungen erhalten.
Prüfungen: python -m unittest discover -s scripts -p test_check_window_reports.py:
elf Tests bestanden. Ausgangsvergleich mit python scripts/check_window_reports.py:
sechs Berichte / 120 Fenster bestanden, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; Nachbar-, RMS- und Variationsrestabweichung jeweils 0 m.
Offene Probleme: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung
und kalibrierte Geometrie bleiben offen. Keine E57-Lesung oder Exportfreigabe.
Keine Zusatzrechte benötigt; Steuerungsdateien und Laufzeitdaten unberührt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Mittelpunktwerte prüfen 03.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände geprüft. Keine zusätzliche AGENTS.md im Projekt gefunden.
Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden, maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restabweichungen 0 m.
Jetzt nur die fehlende explizite Typ-/Endlichkeitsprüfung der Mittelpunktmesswerte
vor Berechnungen ergänzen und mit verfälschten Speicherkopien prüfen.
Betroffene Dateien: scripts/check_window_reports.py,
scripts/test_check_window_reports.py, Plan.md und automation/Arbeitsstand.md.
Bestehende Änderungen und Originalberichte bleiben erhalten.
Offen: konkreter E57-Leser, reale Typmetadaten, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.

Änderung abgeschlossen: sieben Mittelpunktfelder werden vor der Berechnung auf
numerischen Typ (ohne bool) und Endlichkeit geprüft; 35 Gegenproben ergänzt.
Prüfung folgt unmittelbar. Offen bleiben E57-Leser und Geometrienachweis.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## Mittelpunktwerte prüfen 03.12.2026 – abgeschlossen

Ergebnis: explizite Typ-/Endlichkeitsprüfung für sieben Mittelpunktmessfelder
ergänzt; None, bool, Zeichenfolge, NaN und Unendlich ergeben gezielt ValueError
mit deutscher Meldung. Bewährtes Ergebnis in Plan.md festgehalten.
Prüfungen: python -m unittest discover -s scripts -p test_check_window_reports.py:
zwölf Tests bestanden, einschließlich 35 neuer Gegenproben.
python scripts/check_window_reports.py: sechs Berichte / 120 Fenster bestanden;
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m, Nachbar-, RMS- und
Variationsrestabweichung jeweils 0 m; geometry_verified=false.
git diff --check ohne Befund (bestehende Zeilenende-Hinweise).
Offene Probleme: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung
und kalibrierte Geometrie bleiben offen. Keine neue E57-Lesung oder Exportfreigabe.
Bestehende Änderungen und Originalberichte erhalten, Steuerungsdateien und
Laufzeitdaten unberührt; keine Zusatzrechte oder Installationen benötigt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## XYZ-Eingaben im Fenstervergleich prüfen 03.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte Arbeitsstände
geprüft. Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden; maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restabweichungen 0 m.
Jetzt ausschließlich XYZ-Tripel in Fenster- und Auswahlbericht vor Subtraktion
auf Listenform, Länge, numerischen Typ ohne bool und Endlichkeit prüfen.
Betroffene Dateien: scripts/check_window_reports.py,
scripts/test_check_window_reports.py, Plan.md und automation/Arbeitsstand.md.
Gezielte Gegenproben mit Speicherkopien; Originalberichte bleiben unverändert.
Offen: konkreter E57-Leser, reale Typmetadaten, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.

Änderung abgeschlossen: XYZ-Listenform, Tripellänge, Typ und Endlichkeit werden
vor dem Koordinatenvergleich geprüft. Ein Test mit 36 Gegenproben ergänzt.
Prüfung folgt unmittelbar; E57-Lesung und Geometrienachweis bleiben offen.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser samt synthetischer Datei.

## XYZ-Eingaben im Fenstervergleich prüfen 03.12.2026 – abgeschlossen

Ergebnis: ungültige XYZ-Tripel und Messwerte werden in beiden Berichtsquellen
vor Subtraktion mit deutscher ValueError-Meldung abgewiesen. Plan.md ergänzt.
Prüfungen: python -m unittest discover -s scripts -p test_check_window_reports.py:
13 Tests bestanden, einschließlich 36 neuer Gegenproben für beide XYZ-Felder
und beide Quellen. python scripts/check_window_reports.py: sechs Berichte /
120 Fenster bestanden, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; geometry_verified=false. git diff --check ohne Befund,
nur bestehende Zeilenende-Hinweise. Keine neue E57-Lesung oder Exportfreigabe.
Offene Probleme: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung
und kalibrierte Geometrie. Bestehende Änderungen und Originalberichte erhalten;
Steuerungsdateien und Laufzeitdaten unberührt, keine Zusatzrechte benötigt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Schritt begonnen.

## Aktuellen Fenstervergleich zusammenführen 03.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände gelesen; keine zusätzliche AGENTS.md im Projekt gefunden.
Der vorhandene Prüfer bestätigt sechs Berichte / 120 Fenster. Die Analyse ist
bereits abgeschlossen; historische nächste Schritte im Prüfbericht sind überholt.
Jetzt ausschließlich einen aktuellen Ergebnisüberblick mit den sechs reproduzierten
Teilresultaten und dem offenen Reader-Anschluss ergänzen, keine neue Analyse.
Betroffene Dateien: docs/fensterbericht-pruefung.md, Plan.md,
automation/Arbeitsstand.md. Code und Originalberichte bleiben unverändert.
Prüfung: bestehender Fenstervergleich und dessen gezielte Regressionstests;
Tabellenwerte gegen die strukturierte Prüferausgabe abgleichen.
Offen: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung und
kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.

Änderung abgeschlossen: aktueller Überblick im Fensterprüfbericht ergänzt;
sechs Teilresultate und historische Prüfstände klar voneinander abgegrenzt.
Prüfungen laufen anschließend; offene Probleme bleiben unverändert.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## Aktuellen Fenstervergleich zusammenführen 03.12.2026 – abgeschlossen

Ergebnis: aktueller Ergebnisüberblick mit sechs Teilresultaten ergänzt;
historische offene Prüfungen sind als überholt gekennzeichnet. Bewährten Stand
in Plan.md festgehalten. Ausschließlich Dokumentation geändert.
Prüfungen: python scripts/check_window_reports.py erfolgreich (sechs Berichte,
120 Fenster); 13 Tests mit python -m unittest discover -s scripts -p
test_check_window_reports.py bestanden. Alle sechs Tabellenzeilen per Python
gegen die strukturierte Prüferausgabe abgeglichen; Gesamtsummen bestätigt:
2.156 gültige, 699 fehlende, 25 nicht angeforderte Nachbarvorkommen.
Maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige ausgewiesene
Restabweichungen 0 m, geometry_verified=false.
Offene Probleme: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung
und kalibrierte Geometrie. Keine neue E57-Lesung und keine Exportfreigabe.
Vorhandene Änderungen erhalten, Originalberichte und Steuerungsdateien unberührt;
keine Zusatzrechte oder Installationen benötigt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Schritt begonnen.

## Herkunftsprüfung der Fensterberichte absichern 03.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen. Keine zusätzliche AGENTS.md gefunden. Kleiner
Ausgangsvergleich mit python scripts/check_window_reports.py: sechs Berichte /
120 Fenster bestanden, maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m.
Jetzt ausschließlich die vorhandene Herkunftsprüfung als Regression absichern:
abweichende Rohquelle, E57-Referenz und gelesene Datensatzanzahl in jeder der
beiden Berichtsquellen müssen abgewiesen werden; ebenso vertauschte Standpunkte.
Betroffene Dateien: scripts/test_check_window_reports.py, Plan.md und
 automation/Arbeitsstand.md. Nur Speicherkopien ändern, keine neue Analyse.
Offen: konkreter E57-Leser, reale Typmetadaten, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.

Änderung abgeschlossen: zwei Regressionstests ergänzt, sechs einzelne
Herkunftsverfälschungen und eine vertauschte Standpunktauswahl. Prüfer und
Originalberichte unverändert. Gezielte Prüfung folgt unmittelbar.
Offen bleiben E57-Leser und Geometrienachweis.
Genau ein nächster kleiner Schritt bleibt der konkrete E57-Leser mit synthetischer Datei.

## Herkunftsprüfung der Fensterberichte absichern 03.12.2026 – abgeschlossen

Ergebnis: zwei Regressionstests sichern die bestehende Herkunftsprüfung ab.
Alle sechs Einzelverfälschungen und eine vertauschte Standpunktauswahl werden
mit der erwarteten Herkunftsfehlermeldung abgewiesen. Plan.md aktualisiert.
Prüfungen: python -m unittest discover -s scripts -p test_check_window_reports.py:
15 Tests bestanden. Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden;
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m; Nachbar-, RMS- und
Variationsrestabweichung 0 m, geometry_verified=false.
Offene Probleme: konkreter E57-Leser, reale Typmetadaten, unabhängige Quantisierung
und kalibrierte Geometrie. Keine neue E57-Lesung oder Exportfreigabe.
Vorhandene Änderungen erhalten, Prüfer und Originalberichte unverändert;
Steuerungsdateien und Laufzeitdaten unberührt, keine Zusatzrechte benötigt.
Genau ein nächster kleiner Schritt: konkreten E57-Leser an run_probe anbinden
und an einer synthetischen E57-Datei einschließlich Typmetadaten testen.
Lauf beendet; kein zweiter Schritt begonnen.

## Reader-Anschluss anhand vorhandener Implementierung prüfen 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden.
Ausgangsvergleich: python scripts/check_window_reports.py bestätigt sechs Berichte /
120 Fenster; größte Mittelpunktrestabweichung 2,1316282072803006e-14 m.
Jetzt ausschließlich die Anschlusslücken zwischen occupancy_window_probe.rs und
run_probe anhand des vorhandenen Codes dokumentieren und den nächsten Schritt
mit konkreten synthetischen Prüffällen abgrenzen. Keine erneute Vollscan-Analyse.
Betroffene Dateien: docs/fensterbericht-pruefung.md, Plan.md und
 automation/Arbeitsstand.md. Code und Originalberichte bleiben unverändert.
Prüfung: bestehende Fenster-, Übergabe- und Ergebniszuordnungstests.
Offen: konkreter Einzelpositionsleser, reale Typmetadaten, Quantisierung und
kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: einen Rust-Einzelpositionsleser mit separaten
XYZ-Typmetadaten an einer synthetischen E57-Datei testen.

Änderung abgeschlossen: Anschlussprüfung im Fensterprüfbericht ergänzt.
Eingabe-, Auswahl-, Ausgabe-, Metadaten- und Statusunterschiede am bestehenden
Code belegt; synthetischen Dateitest als nächsten begrenzten Schritt beschrieben.
Prüfungen folgen unmittelbar. Keine Implementierung oder Originaldaten geändert.
Offen bleiben Leser, Prozessadapter, reale Quantisierung und Geometrienachweis.
Genau ein nächster kleiner Schritt: Rust-Einzelpositionsleser mit separaten
XYZ-Typmetadaten an einer synthetischen E57-Datei testen.

## Reader-Anschluss anhand vorhandener Implementierung prüfen 04.12.2026 – abgeschlossen

Ergebnis: Anschlusslücken des vorhandenen Fensterlesers gegenüber run_probe
im Prüfbericht belegt; Plan.md unmittelbar um das bewährte Ergebnis und den
kleiner abgegrenzten nächsten Schritt ergänzt. Nur drei Dokumentationsdateien
geändert; bestehende Änderungen erhalten.
Prüfungen: sechs Berichte / 120 Fenster erfolgreich verglichen;
15 Fensterprüfer-, elf Übergabe- und sieben Ergebniszuordnungstests bestanden.
Größte Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige ausgewiesene
Restabweichungen 0 m, geometry_verified=false.
Offene Probleme: Rust-Einzelpositionsleser und Python-Prozessadapter fehlen;
reale Typmetadaten, unabhängige Quantisierung und kalibrierte Geometrie bleiben
unbewiesen. Keine neue E57-Lesung oder Exportfreigabe. Keine Zusatzrechte nötig;
Steuerungsdateien und Laufzeitdaten unberührt, keine Installationen.
Genau ein nächster kleiner Schritt: einen Rust-Einzelpositionsleser mit separaten
XYZ-Typmetadaten an einer synthetischen E57-Datei testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Offline-Prüfbarkeit des Einzelpositionslesers 04.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen. Kleiner Ausgangsvergleich mit
python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster;
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m.
Jetzt ausschließlich prüfen, ob die vorhandenen Rust-Abhängigkeiten für den
geplanten synthetischen E57-Test offline verfügbar sind. Der konfigurierte
Buildpfad C:/rust-target/leica-e57-konverter liegt außerhalb des Schreibbereichs;
für diese Prüfung CARGO_TARGET_DIR auf target im Workspace begrenzen.
Betroffene Dateien: automation/Arbeitsstand.md und bei gesichertem Befund Plan.md.
Keine Installation, keine Änderung an Cargo-Konfiguration oder Steuerungsdateien.
Prüfung: cargo metadata --offline --locked --format-version 1.
Offen: Einzelpositionsleser, reale Typmetadaten, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: bei verfügbarer Offline-Buildumgebung den
Rust-Einzelpositionsleser mit synthetischer E57-Datei testen.

Prüfbefund unmittelbar ergänzt: cargo metadata --offline --locked scheitert an
fehlendem nix v0.32.0 im lokalen Cache. Dies betrifft zunächst die Auflösung des
gesamten Workspace, noch nicht nachweislich den gezielten Core-Test. Keine
Abhängigkeit heruntergeladen. Als Abgrenzung folgt nur der vorhandene
occupancy_window_probe-Test mit -p rtc360-core --offline --locked --no-run.
Offen bleiben Offline-Prüfbarkeit des Core-Lesers und die Leserimplementierung.
Genau ein nächster kleiner Schritt bleibt der synthetische Einzelpositionslesertest
nach Verfügbarkeit seiner Offline-Buildumgebung.

## Offline-Prüfbarkeit des Einzelpositionslesers 04.12.2026 – abgeschlossen

Ergebnis: Der gezielte bestehende Core-Beispieltest lässt sich im Workspace
vollständig offline bauen und ausführen. Plan.md unmittelbar um reproduzierbare
PowerShell-Befehle und die Abgrenzung zur Workspace-Metadatenauflösung ergänzt.
Prüfungen: cargo test -p rtc360-core --example occupancy_window_probe --offline
--locked --no-run erfolgreich (29,19 s); anschließender Aufruf ohne --no-run:
beide Tests bestanden. CARGO_TARGET_DIR jeweils auf den Workspace-Unterordner
target gesetzt; persistente Cargo-Konfiguration unverändert.
Ausgangsvergleich: sechs Fensterberichte / 120 Fenster bestanden, maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige ausgewiesene
Restabweichungen 0 m, geometry_verified=false.
Offene Probleme: cargo metadata für den gesamten Workspace scheitert offline an
nix v0.32.0. Das ist keine Blockade des erfolgreich geprüften Core-Testwegs;
für vollständige Workspace-Metadaten wäre ein separat bereitgestellter Cache nötig.
Einzelpositionsleser, synthetischer E57-Datei-Roundtrip, Prozessadapter, reale
Typmetadaten, Quantisierung und kalibrierte Geometrie bleiben offen. Bestehende
Tests lesen keine E57-Datei; keine Exportfreigabe. Keine Installation oder
Zusatzrechte, Originaldaten und vorhandene Änderungen erhalten. Steuerungsdateien
und automation/runtime unberührt. Nur Plan.md und dieser Arbeitsstand geändert;
zusätzlich ignorierte Build-Artefakte unter target erzeugt.
Genau ein nächster kleiner Schritt: den Rust-Einzelpositionsleser mit separaten
XYZ-Typmetadaten implementieren und über den nachgewiesenen Offline-Testweg an
einer synthetischen E57-Datei testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## XYZ-Typmetadaten als Reader-Teil 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, Diff und letzte
Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich
mit python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Jetzt nur die separate XYZ-Typmetadatenübernahme als kleinen Reader-Teil ergänzen
und durch eine synthetische E57-Datei prüfen. Der gesamte Einzelpositionsleser
wird hierfür weiter aufgeteilt. Betroffen: neues Rust-Beispiel
crates/rtc360-core/examples/sample_attribute_probe.rs, Plan.md und dieser
Arbeitsstand; temporäre Testdatei ausschließlich unter target, ohne Löschung.
Prüfung: gezielter Cargo-Beispieltest --offline --locked mit CARGO_TARGET_DIR
im Workspace. Keine Abhängigkeiten installieren, keine Steuerungsdateien ändern.
Offen: Einzelpositionsauswahl, Python-Anbindung, reale Typmetadaten, Quantisierung
und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: den Metadatenleser um die feste
Einzelpositionsauswahl mit synthetischer Status-/XYZ-Prüfung erweitern.

Änderung abgeschlossen: separates Beispiel sample_attribute_probe.rs ergänzt;
liest nur XYZ-Prototypmetadaten, keine Punkte. Synthetischer E57-Dateitest und
Gegenproben für fehlende/doppelte Attribute vorbereitet; Prüfung folgt sofort.
Neu erkannte Vertragslücke: E57 erlaubt fehlende Float-Grenzen (null), der
Python-Vertrag lehnt sie bisher ab. Keine Grenzen erfinden; vor Anschluss klären.
Genau ein nächster kleiner Schritt: den Python-Metadatenvertrag für optionale
Float-Grenzen verlustfrei erweitern und gezielt testen.

## XYZ-Typmetadaten als Reader-Teil 04.12.2026 – abgeschlossen

Ergebnis: sample_attribute_probe.rs liest die drei XYZ-Typmetadaten separat aus
einer E57-Wolke. Single, Double, Integer und ScaledInteger werden unterschieden;
Integergrenzen bleiben gespeicherte Integerwerte, scale/offset separat.
Fehlende Float-Grenzen bleiben ausdrücklich null. Keine Punktlesung oder Pose.
Prüfungen: cargo test -p rtc360-core --example sample_attribute_probe --offline
--locked mit CARGO_TARGET_DIR=Workspace/target: zwei Tests bestanden. Synthetische
E57-Datei mit ScaledInteger, Single und Double geschrieben und erneut gelesen;
Metadaten einschließlich fehlender Double-Grenzen exakt bestätigt. Integer-
Abbildung sowie fehlende/doppelte XYZ-Attribute separat geprüft. rustfmt angewandt.
Ausgangsvergleich: sechs bestehende Berichte / 120 Fenster bestanden.
Offen: Python akzeptiert bisher keine null-Float-Grenzen; deshalb noch kein
anschließbarer Callback. Einzelpositionsauswahl, Status-/XYZ-Dateitest mit Pose,
Prozessadapter, reale Quantisierung und kalibrierte Geometrie bleiben offen.
Keine Exportfreigabe. Keine Installation oder Zusatzrechte; vorhandene Änderungen,
Originalberichte und Steuerungsdateien erhalten. Testdatei bleibt unter target.
Plan.md wird unmittelbar um diesen bestätigten Teilbefund ergänzt.
Genau ein nächster kleiner Schritt: den Python-Metadatenvertrag für optionale
Float-Grenzen verlustfrei erweitern und gezielt testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

Abschlussprüfung: Plan.md um Testergebnis und den vorrangigen nächsten kleinen
Schritt ergänzt; git diff --check erfolgreich. In diesem Lauf nur das neue
Rust-Beispiel, Plan.md und Arbeitsstand geändert, zusätzlich Test-/Buildartefakte
unter target. Bestehende Änderungen bleiben erhalten.

## Optionale Float-Grenzen im Python-Vertrag 04.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich
mit python scripts/check_window_reports.py: sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Jetzt ausschließlich den dokumentierten Python-Metadatenvertrag erweitern:
Single/Double dürfen min und max unabhängig als null erhalten; Integergrenzen
bleiben verpflichtend. Keine Ersatzgrenzen, Koordinatenänderung oder Punktlesung.
Betroffen: scripts/sample_probe_results.py, scripts/test_sample_probe_results.py,
Plan.md und automation/Arbeitsstand.md. Prüfung: gezielte Ergebniszuordnungs-,
Übergabe- und Fensterprüfertests, einschließlich ungültiger Grenzwerte.
Offen: Einzelpositionsleser, Prozessadapter, reale Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: feste Einzelpositionsauswahl im Rust-Leser
an einer synthetischen E57-Datei einschließlich Status und XYZ prüfen.

Änderung abgeschlossen: optionale Float-Grenzen werden verlustfrei kopiert;
Reihenfolgeprüfung gilt bei zwei vorhandenen Grenzen. Zwei Tests ergänzen sechs
Leser-/JSON-Fälle, ungültige Werte, verpflichtende Integergrenzen und fehlende
Schlüssel. Gezielte Prüfung folgt unmittelbar. Offene Probleme unverändert.
Genau ein nächster kleiner Schritt bleibt die feste Rust-Einzelpositionsauswahl
mit synthetischer Status-/XYZ-Prüfung.

## Optionale Float-Grenzen im Python-Vertrag 04.12.2026 – abgeschlossen

Ergebnis: Single-/Double-Grenzen bleiben unabhängig als null erhalten, auch
über strukturierte Leserantwort und JSON. Integergrenzen bleiben verpflichtend;
Bool, Text, NaN, Unendlich, umgekehrte Grenzen und fehlende Schlüssel werden
abgewiesen. Koordinaten, Stichproben und geometry_verified=false unverändert.
Prüfungen: python -m unittest discover -s scripts -p test_sample_probe_results.py
(9 Tests), entsprechend test_sample_probe_input.py (11 Tests) und
test_check_window_reports.py (15 Tests): alle bestanden. Sechs Berichte /
120 Fenster als Ausgangskontrolle bestätigt; git diff --check ohne Befund,
nur vorhandene Zeilenende-Hinweise. Plan.md um Ergebnis und Folgeschritt ergänzt.
Offen: Einzelpositionsleser, Status-/XYZ-Dateitest mit Pose, Prozessadapter,
reale Typmetadaten, unabhängige Quantisierung und kalibrierte Geometrie.
Keine neue E57-Lesung oder Exportfreigabe; keine Zusatzrechte oder Installation.
Nur die zwei genannten Python-Dateien, Plan.md und Arbeitsstand geändert;
vorhandene Änderungen erhalten, Originalberichte und Steuerungsdateien unberührt.
Genau ein nächster kleiner Schritt: feste Einzelpositionsauswahl im Rust-Leser
an einer synthetischen E57-Datei einschließlich Status und XYZ prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Feste Einzelpositionsauswahl 04.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich:
python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m.
Jetzt nur eine feste E57-Einzelpositionsauswahl ohne Fenstererweiterung ergänzen
und mit synthetischer Datei prüfen: Reihenfolge, gültige/ungültige/fehlende Zellen,
XYZ und doppelte Anforderungen. Betroffen: crates/rtc360-core/examples/
sample_attribute_probe.rs, Plan.md und automation/Arbeitsstand.md.
Gezielter Cargo-Test offline/locked, Build- und neue Testdateien unter target;
keine Löschung. CLI-/Python-Anbindung, Pose-Gegenprobe und reale Referenzen bleiben
separate Folgearbeit. Keine Geometrie- oder Exportfreigabe.
Genau ein nächster kleiner Schritt: den Einzelpositionsleser mit einer
nichttrivialen synthetischen Scanpose auf scannerlokale XYZ prüfen.

Änderung abgeschlossen: Auswahlkern und synthetischer Dateitest ergänzt.
Angeforderte gelesene Zellen folgen der Eingabereihenfolge; fehlende Zellen
bleiben für die bestehende Python-Zuordnung abwesend. Status und XYZ separat,
Metadaten unverändert. Gezielte Prüfung folgt unmittelbar.
Offen: Pose-Gegenprobe, CLI-/Python-Anschluss und reale Quantisierung/Geometrie.
Genau ein nächster kleiner Schritt bleibt der synthetische Scanpose-Test.

Prüfbefund: Build erfolgreich, neuer Dateitest zunächst am synthetischen
Prototyp abgewiesen: CartesianInvalidState erlaubt höchstens 2, nicht die
Rastergrenze 3. Nur Testprototyp korrigieren, Reader unverändert.
Offene Probleme und nächster Schritt (Scanpose-Test) unverändert.

Testkorrektur abgeschlossen: eigene benannte Statusgrenze 2 statt Rastergrenze.
Erneuter gezielter Test folgt; keine Änderung an Originaldaten.
Offen und nächster kleiner Schritt unverändert: synthetische Scanpose prüfen.

## Feste Einzelpositionsauswahl 04.12.2026 – abgeschlossen

Ergebnis: separater Auswahlkern read_selected_cells ergänzt; feste Integer-
Rasteridentitäten ohne Fenstererweiterung, gelesene angeforderte Zellen in
Anforderungsreihenfolge, separate XYZ-Typmetadaten. Fehlende Positionen bleiben
für die bestehende Python-Zuordnung abwesend. Noch kein CLI-/Python-Anschluss.
Prüfungen: cargo test -p rtc360-core --example sample_attribute_probe --offline
--locked mit CARGO_TARGET_DIR im Workspace: alle drei Tests bestanden.
Neue synthetische E57-Datei bestätigt gültige/ungültige/fehlende Positionen,
XYZ, Reihenfolge, Auslassen nicht angeforderter Zellen, leere Auswahl sowie
Ablehnung doppelter/negativer Anforderungen. Erster Testlauf scheiterte am
Testprototyp; Statusgrenze korrigiert, erneuter Lauf vollständig erfolgreich.
Ausgangsvergleich: sechs Berichte / 120 Fenster, größte Mittelpunktrestabweichung
2,1316282072803006e-14 m; übrige ausgewiesene Restabweichungen 0 m.
Plan.md unmittelbar um bestätigten Befund und aktuellen Folgeschritt ergänzt.
Offen: nichttriviale Pose-Gegenprobe, CLI-/Python-Anbindung samt Statusabgleich,
reale Typmetadaten/Quantisierung und kalibrierte Geometrie. Bibliotheksinterner
synthetischer Roundtrip ist kein unabhängiger Geometrienachweis. Keine Freigabe.
Nur Rust-Beispiel, Plan.md und Arbeitsstand geändert, neue Build-/Testartefakte
unter target erhalten. Vorhandene Änderungen und Originalberichte erhalten;
Steuerungsdateien und Laufzeitdaten unberührt, keine Zusatzrechte/Installation.
Genau ein nächster kleiner Schritt: scannerlokale XYZ mit einer nichttrivialen
synthetischen Scanpose prüfen. Lauf beendet; kein zweiter Schritt begonnen.

## Scannerlokale XYZ bei Scanpose 04.12.2026 – begonnen

Vor Änderungen: Plan.md, Projektkonventionen, Diff und letzte Arbeitsstände
geprüft. Ausgangsvergleich mit python scripts/check_window_reports.py:
sechs Berichte / 120 Fenster bestanden, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m, übrige Restwerte 0 m, geometry_verified=false.
Jetzt ausschließlich den bestehenden synthetischen Auswahltest um eine
nichttriviale gespeicherte Rotation und Translation erweitern; scannerlokale
XYZ, Status, Auswahl und Metadaten müssen unverändert bleiben.
Betroffen: crates/rtc360-core/examples/sample_attribute_probe.rs, Plan.md und
automation/Arbeitsstand.md. Offline-Cargo-Test mit Build-/Testdateien unter target.
Offen: CLI-/Python-Anbindung, reale Typmetadaten/Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: den Auswahlkern über eine begrenzte
JSON-CLI für den Python-Prozessadapter zugänglich machen und synthetisch testen.

Änderung abgeschlossen: vorhandenen Auswahl-Dateitest als gemeinsamen Prüffall
für fehlende und nichttriviale Pose erweitert. Neuer Test prüft gespeichertes
Quaternion und Translation ausdrücklich nach erneutem Öffnen; dieselben lokalen
XYZ und Status-/Auswahlprüfungen gelten für beide Fälle. Reader unverändert.
Gezielter Offline-Test folgt unmittelbar. Offene Probleme unverändert.
Genau ein nächster kleiner Schritt bleibt die begrenzte JSON-CLI-Anbindung.

## Scannerlokale XYZ bei Scanpose 04.12.2026 – abgeschlossen

Ergebnis: synthetische Gegenprobe bestätigt lokale XYZ bei gespeicherter
180-Grad-Rotation um Z und Translation (10, 20, 30) m. Pose nach erneutem Öffnen
explizit geprüft; lokale Koordinaten [1.25, -2.5, 3.75] bleiben erhalten,
Status, Auswahlreihenfolge und separate Metadaten bestehen dieselben Prüfungen.
Reader-Logik unverändert. Plan.md unmittelbar um Befund und Folgeschritt ergänzt.
Prüfungen: cargo test -p rtc360-core --example sample_attribute_probe --offline
--locked mit CARGO_TARGET_DIR=Workspace/target: vier Tests bestanden; rustfmt
angewandt. Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige Restwerte 0 m.
Offen: CLI-/Python-Anbindung, reale Typmetadaten, unabhängige Quantisierung und
kalibrierte Geometrie. Synthetischer Bibliotheks-Roundtrip ist kein unabhängiger
Geometrienachweis, keine Exportfreigabe. Keine Zusatzrechte oder Installation.
Nur Rust-Beispiel, Plan.md und Arbeitsstand geändert; zusätzliche Build- und
Testartefakte unter target erhalten. Vorhandene Änderungen und Originalberichte
erhalten; Steuerungsdateien und automation/runtime unberührt.
Genau ein nächster kleiner Schritt: den Auswahlkern über eine begrenzte
JSON-CLI für den Python-Prozessadapter zugänglich machen und synthetisch testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Begrenzte JSON-CLI 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, Diff und letzte
Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich
mit python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige Restwerte 0 m.
Jetzt nur Auswahlkern über optionales --positions-stdin zugänglich machen:
JSON-Liste aus [Zeile, Spalte], begrenzte Eingabegröße und Positionsanzahl,
strukturierte Ausgabe über stdout. Bestehenden Metadatenaufruf erhalten.
Betroffen: crates/rtc360-core/examples/sample_attribute_probe.rs, Plan.md und
Dieser Arbeitsstand. Prüfung: Offline-Cargo-Tests und synthetischer CLI-Aufruf.
Offen: Python-Prozessadapter, reale Typmetadaten/Quantisierung und Geometrie;
keine Exportfreigabe. Build-/Testartefakte unter target, keine Löschung.
Genau ein nächster kleiner Schritt: Python-Prozessadapter an die geprüfte
Übergabe anbinden und synthetisch einschließlich Statusabweichung testen.

Änderung abgeschlossen: optionalen stdin-JSON-Modus und begrenzten, strikt
getypten Positionsparser ergänzt; Reihenfolge bleibt erhalten. Bestehender
Metadatenmodus bleibt verfügbar. Parser-Gegenproben ergänzt; Offline- und
Prozessprüfung folgen unmittelbar. Offene Probleme unverändert.
Genau ein nächster kleiner Schritt bleibt der Python-Prozessadapter.

## Begrenzte JSON-CLI 04.12.2026 – abgeschlossen

Ergebnis: Auswahlkern über --positions-stdin aufrufbar. JSON-Liste aus
Integerpaaren [Zeile, Spalte], maximal 1 MiB / 10.080 Positionen; negative,
doppelte oder strukturell ungültige Positionen werden vor E57-Lesung abgewiesen.
Ausgabe genau cells und xyz_attribute_types, passend zum bestehenden Vertrag;
keine Freigabe. Metadatenmodus ohne Option unverändert. Plan.md unmittelbar
um bestätigten Befund, reproduzierbaren Aufruf und Folgeschritt ergänzt.
Prüfungen: cargo test -p rtc360-core --example sample_attribute_probe --offline
--locked: fünf Tests bestanden. Entsprechender Offline-Build erfolgreich.
CARGO_TARGET_DIR jeweils Workspace/target; rustfmt angewandt.
Zusätzliche Python-subprocess-Prüfung des gebauten Programms mit neu erzeugter
synthetischer selection-Datei: Anforderungsreihenfolge, invalid/valid, fehlende
Zelle ausgelassen, lokale XYZ und separate Metadaten bestätigt. Alter Modus
liefert dieselben Metadaten und geometry_verified=false. Fünf Fehlerfälle
(fehlende Argumente, unbekannte Option, Bool-Index, Duplikat, angehängtes JSON)
liefern Fehlerstatus, stderr und leeres stdout. Parsertests prüfen außerdem
Bytegrenze, Positionslimit, Float-/negative/überlaufende Indizes und Listenform.
Ausgangsvergleich: sechs Berichte / 120 Fenster erfolgreich; maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Offen: Python-Prozessadapter, erneuter Statusabgleich mit geprüfter Übergabe,
reale Typmetadaten, unabhängige Quantisierung und kalibrierte Geometrie.
Synthetische Bibliotheksdatei ist kein unabhängiger Geometrie-/Exportnachweis.
Nur Rust-Beispiel, Plan.md und Arbeitsstand geändert; zusätzliche Build-/
Testartefakte unter target erhalten. Vorhandene Änderungen und Originalberichte
erhalten; Steuerungsdateien und automation/runtime unberührt. Keine Installation
oder Zusatzrechte erforderlich.
Genau ein nächster kleiner Schritt: Python-Prozessadapter an die geprüfte
Übergabe anbinden und synthetisch einschließlich Statusabweichung testen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Python-Prozessadapter 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, Diff und letzte
Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich:
python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster,
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Jetzt nur Python-Prozessadapter an run_probe anbinden: feste Positionen per stdin,
Referenzpfad als separates Argument, JSON-Antwort und bestehender Statusabgleich.
Betroffen: scripts/sample_probe_results.py, scripts/test_sample_probe_results.py,
Plan.md und automation/Arbeitsstand.md. Prüfung: gezielte Python-Tests sowie
Aufruf des vorhandenen Rust-Programms mit vorhandener synthetischer E57-Datei.
Keine reale Vollscanlesung, Installation, Löschung oder Steuerungsänderung.
Offen: reale Referenzlesung, Typmetadaten/Quantisierung und kalibrierte Geometrie;
keine Exportfreigabe.
Genau ein nächster kleiner Schritt: einen einzelnen realen Referenzstandpunkt
mit der fixierten Positionsliste lesen und Status sowie Typmetadaten prüfen.

Änderung abgeschlossen: run_process_probe ergänzt; Prozessaufruf ohne Shell,
feste Positionsreihenfolge, UTF-8-JSON, Zeitlimit und Fehlerweitergabe. Bestehende
Übergabeprüfung läuft vor jedem Prozess; Ergebniszuordnung prüft Status und XYZ.
Zwei Adaptertests ergänzt; gezielte Prüfung folgt unmittelbar.
Offen und nächster kleiner Schritt unverändert: einen realen Referenzstandpunkt
mit fixierter Positionsliste auf Status und Typmetadaten prüfen.

## Python-Prozessadapter 04.12.2026 – abgeschlossen

Ergebnis: run_process_probe(path, executable, timeout=60) verbindet die erneut
geprüfte Übergabe mit dem vorhandenen Rust-Programm. Keine Shell, keine Sortierung,
keine Dateiausgabe; Zeitlimit je Referenzdatei explizit einstellbar. Prozessfehler,
Zeitüberschreitung und ungültige Antworten werden abgewiesen. Bestehende Prüfung
übernimmt Typmetadaten separat und lehnt Statusabweichungen ab.
Prüfungen: python -m unittest discover -s scripts -p test_sample_probe_results.py
(11 Tests), test_sample_probe_input.py (11 Tests), test_check_window_reports.py
(15 Tests): alle bestanden. Sechs Originalberichte / 120 Fenster bestätigt.
Zusätzlicher echter Prozessaufruf mit target/debug/examples/sample_attribute_probe.exe
und vorhandener synthetischer selection-20020-1796343918144605500.e57:
Reihenfolge invalid/missing/valid, XYZ [1.25, -2.5, 3.75], drei Typmetadaten und
geometry_verified=false bestätigt; absichtliche Statusabweichung abgewiesen.
Für diesen synthetischen Prozessfall wurde load_probe_input ersetzt; die echte
Übergabeprüfung ist separat getestet, noch kein durchgehender realer Referenzlauf.
Plan.md unmittelbar um bestätigten Befund und aktuellen Folgeschritt ergänzt.
Offen: reale Referenzlesung und Typmetadaten, unabhängige Quantisierung sowie
kalibrierte Geometrie; keine Exportfreigabe. git diff --check ohne Befund,
nur bestehende Zeilenende-Hinweise. Keine Installation oder Zusatzrechte.
Nur die zwei genannten Python-Dateien, Plan.md und Arbeitsstand geändert;
vorhandene Änderungen, Originaldaten und Steuerungsdateien erhalten.
Genau ein nächster kleiner Schritt: einen einzelnen realen Referenzstandpunkt
mit fixierter Positionsliste lesen und Status sowie Typmetadaten prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Reale Einzelreferenz 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Konventionen, Diff und letzte Arbeitsstände
geprüft; keine zusätzliche AGENTS.md gefunden. Ausgangsvergleich bestätigt
sechs Berichte / 120 Fenster, maximale Restabweichung 2,1316282072803006e-14 m.
Jetzt ausschließlich Standpunkt 001 mit sämtlichen fixierten Positionen lesen,
Status und Typmetadaten prüfen. Vorher alle Eingabe-Hashes und Rasterzuordnungen
prüfen, neue Übergabe schreiben und erneut einlesen; keine Stichprobenauswahl.
Betroffen: neuer reproduzierbarer Prüflauf scripts/check_real_sample_probe.py,
neue Prüfartefakte unter target, Plan.md und automation/Arbeitsstand.md.
Zeitlimit der einzelnen Referenzlesung: 90 Sekunden; keine Installation/Builds.
Bei Zeitüberschreitung nur Befund dokumentieren. Keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: denselben Status-/Typvergleich für
Standpunkt 005 durchführen, sofern die Einzelprüfung erfolgreich ist.

Änderung abgeschlossen: separaten Einzelreferenz-Prüflauf ergänzt; neue
Übergabe wird vor Auswahl eines Standpunkts vollständig erneut geprüft.
Originalpositionen bleiben erhalten, Status-/XYZ-Zuordnung und Typprüfung werden
wiederverwendet. Ergebnisdatei enthält Eingabe-/Programmhash, Laufzeit und XYZ.
Prüfung folgt unmittelbar; offene Geometrie-/Quantisierungsfragen unverändert.
Genau ein nächster kleiner Schritt bleibt der Status-/Typvergleich für 005
bei erfolgreicher Einzelprüfung.

## Reale Einzelreferenz 04.12.2026 – begrenzter Schritt abgeschlossen

Ergebnis: reproduzierbaren Einzelreferenz-Prüflauf ergänzt. Aufruf:
python scripts/check_real_sample_probe.py --setup 001
Alle drei fixierten Eingaben vor Ausgabe und nach erneutem Einlesen bestätigt:
je 3.360 Positionen, insgesamt 10.080. Reale Referenz 001 wurde mit allen
3.360 Positionen angefordert. Das vorhandene Debug-Programm überschritt das
90-Sekunden-Limit; subprocess.run beendete den Kindprozess. Kein vollständiges
Leserergebnis, kein realer Statusabgleich und keine Typmetadatenbestätigung.
Die gemeldeten 1.075 valid / 2.285 missing stammen nur aus dem Eingabebericht.
Neue Übergabe erhalten: target/real-probe-001-1796360417218843300/input.json.
Keine result.json erzeugt. Kein erneuter Versuch in diesem Lauf.
Prüfungen: sechs Fensterberichte / 120 Fenster bestanden; elf Tests mit
python -m unittest discover -s scripts -p test_sample_probe_results.py bestanden;
git diff --check ohne Befund (bestehende Zeilenende-Hinweise).
Offen: Laufzeit der vollständigen Referenzlesung, reale Status-/XYZ-/Typprüfung,
unabhängige Quantisierung und kalibrierte Geometrie; keine Exportfreigabe.
Keine menschliche Abhilfe oder Zusatzrechte aktuell erforderlich. Keine
Installation, Originaldatenänderung oder Änderung an Automatik/Laufzeitdaten.
Genau ein nächster kleiner Schritt: optimierten Einzelpositionsleser offline
im Workspace bauen und seine vorhandenen synthetischen Tests prüfen, um einen
weiteren begrenzten realen Leselauf vorzubereiten. Standpunkt 005 noch nicht lesen.
Plan.md wird unmittelbar um diesen Befund ergänzt; danach Lauf beendet.

Dokumentationsänderung abgeschlossen: bewährten Fenstervergleich, neuen
Prüfaufruf und tatsächlichen Timeout-Befund in Plan.md festgehalten; aktuellen
Folgeschritt vor historische Einträge gestellt. Abschließender Diff-Check
ohne Fehler. Offene Probleme unverändert; genau ein nächster kleiner Schritt:
optimierten Einzelpositionsleser offline im Workspace bauen und synthetisch prüfen.
Lauf beendet, keine weitere Entwicklung begonnen.

## Optimierter Einzelpositionsleser 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden.
Ausgangsvergleich mit python scripts/check_window_reports.py bestätigt sechs
Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; übrige Restabweichungen 0 m, geometry_verified=false.
Jetzt ausschließlich bestehenden Leser offline im Release-Profil bauen und
seine vorhandenen synthetischen Tests im selben Profil ausführen.
Betroffen: neue Build-/Testartefakte unter target, Plan.md und dieser Arbeitsstand.
CARGO_TARGET_DIR wird nur im Prozess auf Workspace/target gesetzt; keine
Konfigurations-, Reader- oder Automatikänderung, keine Installation/Löschung.
Offen: reale Laufzeit und Status-/XYZ-/Typprüfung, Quantisierung und Geometrie.
Keine Exportfreigabe. Der reale Prüflauf verwendet bisher fest den Debug-Pfad.
Genau ein nächster kleiner Schritt: den Einzelreferenz-Prüflauf um eine explizite
Reader-Auswahl ergänzen und damit Standpunkt 001 zeitlich begrenzt prüfen.

Build abgeschlossen: cargo build -p rtc360-core --example sample_attribute_probe
--release --offline --locked erfolgreich (47,74 s). Optimiertes Programm liegt
unter target/release/examples/sample_attribute_probe.exe. Reader unverändert;
synthetische Release-Tests folgen unmittelbar. Reale Laufzeit weiter ungeprüft.
Offene Probleme unverändert; genau ein nächster kleiner Schritt bleibt die
explizite Reader-Auswahl im Einzelreferenz-Prüflauf samt begrenzter Prüfung 001.

Tests abgeschlossen: cargo test -p rtc360-core --example sample_attribute_probe
--release --offline --locked: fünf Tests bestanden, null Fehler. Bestätigt sind
strikte begrenzte Positionseingabe, Typmetadaten/Integergrenzen, Auswahlreihenfolge,
Status/XYZ sowie scannerlokale XYZ bei synthetischer Scanpose. Testbuild 10,68 s,
Tests 0,02 s; diese Zeiten belegen keine reale Scan-Lesegeschwindigkeit.
Plan.md wird jetzt um Build-/Testbefund und reproduzierbare Befehle ergänzt.
Offen: reale Laufzeit und Status-/XYZ-/Typprüfung, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt bleibt die explizite
Reader-Auswahl im Einzelreferenz-Prüflauf samt zeitlich begrenzter Prüfung 001.

Dokumentationsänderung abgeschlossen: bestätigten Release-Build, fünf erfolgreiche
Tests und reproduzierbare Befehle in Plan.md festgehalten; aktuellen Folgeschritt
vor historische Einträge gestellt. Nur Plan.md und Arbeitsstand als Quelldateien
geändert, zusätzliche Build-/Testartefakte unter target erhalten. Vorhandene
Änderungen und Originaldaten erhalten; keine Installation, Zusatzrechte oder
Änderung an Automatik, Aufgabenplaner und automation/runtime.
Offen: reale Laufzeit, Status-/XYZ-/Typprüfung, Quantisierung und Geometrie.
Keine Exportfreigabe. Genau ein nächster kleiner Schritt: explizite Reader-Auswahl
im Einzelreferenz-Prüflauf ergänzen und damit Standpunkt 001 zeitlich begrenzt prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt und kein realer Leselauf gestartet.

## Explizite Reader-Auswahl 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden; maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Jetzt nur --reader-profile debug/release im Einzelreferenz-Prüflauf ergänzen,
Standard debug erhalten, ausgewählten Programmpfad im Ergebnis festhalten.
Betroffen: scripts/check_real_sample_probe.py, Plan.md, dieser Arbeitsstand
und neue Prüfartefakte unter target. Prüfung: CLI-Hilfe, bestehende Adaptertests
und einmal Standpunkt 001 mit vorhandenem Release-Reader, Zeitlimit 90 Sekunden.
Keine Installation, Zusatzrechte oder Änderungen an Steuerungsdateien.
Offen: reale Status-/Typprüfung, Quantisierung und kalibrierte Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt bei Erfolg:
Standpunkt 005 mit derselben fixierten Auswahl und demselben Reader prüfen;
bei Timeout zunächst Laufzeitursache im Reader eingrenzen.

Codeänderung abgeschlossen: explizite Profilauswahl ergänzt, Standard debug
beibehalten; fehlendes Programm wird vor Ausgabe der Übergabe abgewiesen.
Ergebnis erhält Programmpfad und Profil zusätzlich zum bestehenden SHA-256.
Prüfungen folgen unmittelbar. Offene Probleme unverändert; nächster kleiner
Schritt abhängig vom begrenzten Lauf wie oben festgelegt.

## Explizite Reader-Auswahl 04.12.2026 – Prüfung abgeschlossen

Ergebnis: Standpunkt 001 mit --reader-profile release vollständig innerhalb
des 90-Sekunden-Limits gelesen (51,453 s einschließlich Ergebniszuordnung).
Alle 3.360 fixierten Positionen statusgleich: 1.075 valid mit XYZ, 2.285 missing.
XYZ-Attributtypen jeweils ScaledInteger, Integergrenzen -2147483647 bis
2147483647, scale=0,00001 m und offset=0 m. Die gespeicherte Auflösung von
0,01 mm beweist weder das tatsächliche Koordinatenraster noch Messgenauigkeit.
Artefakte erhalten: target/real-probe-001-1796360999599490300/input.json
und result.json (inklusive Reader-Pfad, Profil und Programm-SHA-256).
Prüfungen: CLI-Hilfe erfolgreich; elf bestehende Adaptertests bestanden;
fixierte Eingaben vor Übergabe und erneutem Einlesen bestätigt; sechs
Fensterberichte / 120 Fenster als Ausgangskontrolle bestanden.
Offen: Referenzen 005/009, unabhängige Quantisierung und kalibrierte Geometrie;
geometry_verified=false, keine Exportfreigabe. Keine menschliche Abhilfe nötig.
Genau ein nächster kleiner Schritt: Standpunkt 005 mit derselben fixierten
Auswahl und demselben Release-Reader zeitlich begrenzt prüfen.
Plan.md wird unmittelbar um diesen bestätigten Befund ergänzt.

Dokumentationsänderung abgeschlossen: bestätigten Status-/Typbefund und
reproduzierbaren Release-Aufruf in Plan.md festgehalten. Nur Prüflauf, Plan
und Arbeitsstand als Quelldateien geändert; neue Artefakte unter target.
Vorhandene Änderungen erhalten, Steuerungsdateien und automation/runtime
unberührt. Offen bleiben Quantisierung und Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 005 mit derselben fixierten
Auswahl und demselben Release-Reader zeitlich begrenzt prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt und kein weiterer Referenzlauf.

## Reale Einzelreferenz 005 am 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden.
Ausgangsvergleich mit python scripts/check_window_reports.py bestätigt sechs
Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; übrige Restabweichungen 0 m.
Jetzt ausschließlich den dokumentierten Folgefall 005 mit fixierter Auswahl
und vorhandenem Release-Reader prüfen, Zeitlimit 90 Sekunden. Kein vorhandener
Prüfordner real-probe-005-* gefunden. Reader und Prüflauf bleiben unverändert.
Betroffen: neue Prüfartefakte unter target, Plan.md und dieser Arbeitsstand.
Prüfbefehl: python scripts/check_real_sample_probe.py --setup 005 --reader-profile release
Offen: Referenz 009, unabhängige Quantisierung und kalibrierte Geometrie;
keine Exportfreigabe. Keine Installation oder Steuerungsänderung vorgesehen.
Genau ein nächster kleiner Schritt bei Erfolg: Standpunkt 009 mit derselben
fixierten Auswahl und demselben Release-Reader zeitlich begrenzt prüfen.

## Reale Einzelreferenz 005 am 04.12.2026 – begrenzte Prüfung abgeschlossen

Ergebnis: Der unveränderte Release-Prüflauf für Standpunkt 005 wurde nach
90 Sekunden durch subprocess.run mit TimeoutExpired beendet (Exitcode 1).
Keine vollständige Leserantwort, kein realer Status-/XYZ-/Typnachweis für 005.
Die ausgegebenen 1.183 valid / 2.177 missing sind ausschließlich Eingangszähler.
Alle 10.080 fixierten Eingabepositionen wurden vor Übergabe und nach erneutem
Einlesen geprüft. Sechs Fensterberichte / 120 Fenster als Ausgangskontrolle
bestätigt; maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m.
Programm-SHA-256 stimmt mit erfolgreichem Lauf 001 überein:
1318ab3278994fe0f45356645bdca65b60897224e657b55002e088f36e5bd64e.
Neue Übergabe unter target/real-probe-005-* erhalten; keine Ergebnisdatei.
Plan.md wird unmittelbar um diesen Timeout-Befund ergänzt. Kein weiterer Versuch.
Offen: Laufzeitursache bei 005, reale Prüfung 005/009, unabhängige Quantisierung
und kalibrierte Geometrie; keine Exportfreigabe. Keine Zusatzrechte oder
menschliche Abhilfe derzeit erforderlich. Keine Änderungen an Code/Steuerung.
Genau ein nächster kleiner Schritt: vorhandenen Reader und Dateimetadaten von
001/005 auf mögliche Laufzeitunterschiede prüfen, ohne erneuten Vollscanlauf.

Dokumentationsänderung abgeschlossen: Timeout und reproduzierbaren Aufruf in
Plan.md festgehalten; aktuellen Folgeschritt vor historische Stände gesetzt.
Erhaltene Übergabe: target/real-probe-005-1796361292974900300/input.json.
Nur Plan.md und Arbeitsstand als Quelldateien geändert; neuer Prüfordner unter
target. Originalberichte und bestehende Änderungen erhalten. Keine Installation,
Zusatzrechte oder Änderung an Automatik, Aufgabenplaner und automation/runtime.
Offene Probleme unverändert; genau ein nächster kleiner Schritt: vorhandenen
Reader und Dateimetadaten von 001/005 auf mögliche Laufzeitunterschiede prüfen,
ohne erneuten Vollscanlauf. Lauf beendet; kein zweiter Schritt begonnen.

## Laufzeitdiagnose 001/005 am 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden. Skill Prog gelesen.
Ausgangsvergleich: sechs Berichte / 120 Fenster bestanden, maximale
Mittelpunktrestabweichung 2,1316282072803006e-14 m; übrige Restwerte 0 m.
Jetzt nur Reader-Schleife, vorhandene Datensatzzähler und Dateigrößen von
001/005 vergleichen. Kein Vollscanlauf und keine Änderung am Reader.
Betroffen: docs/reader-laufzeitvergleich.md (neu), Plan.md und dieser Arbeitsstand.
Prüfung: Berichtszähler gegeneinander, Dateistatistik und vorhandenen Reader-Hash
gegen erfolgreichen Lauf 001 prüfen; Befunde und Reproduktionsbefehl festhalten.
Offen: tatsächliche Timeout-Ursache, Status-/XYZ-Prüfung 005/009, Quantisierung
und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: einen begrenzten Fortschrittsnachweis im
Einzelpositionsleser vorbereiten und synthetisch prüfen.

Diagnoseänderung abgeschlossen: docs/reader-laufzeitvergleich.md ergänzt.
Prüfung: Referenzpfade und Datensatzzähler zweier Berichte je Standpunkt stimmen
überein; Dateigrößen per stat gelesen; aktueller Release-Hash stimmt mit Ergebnis
001 überein. 005 hat 60.222.008 statt 53.632.254 Datensätze (Faktor 1,122869).
Lineares Modell: 57,775 s statt gemessener 51,453 s bei 001; keine Prognose und
keine belegte Timeout-Ursache. Reader durchläuft alle Datensätze, kein Fortschritt
vor Abschluss sichtbar. Reproduktionsbefehl im Bericht; keine E57-Neulesung.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: begrenzten Fortschrittsnachweis im
Einzelpositionsleser vorbereiten und synthetisch prüfen, ohne realen Vollscanlauf.
Plan.md wird jetzt um den bestätigten Diagnosebefund ergänzt.

Planänderung abgeschlossen: bestätigte Laufzeitgrundlagen und aktuellen
Folgeschritt in Plan.md festgehalten; frühere Stände als historisch erhalten.
Prüfung: Reproduktionscode direkt aus dem neuen Bericht ausgeführt, alle
Assertions bestanden und Zahlen bestätigt. git diff --check ohne Fehler;
nur bestehende Zeilenende-Hinweise. Keine Codeänderung, Installation,
Zusatzrechte oder Änderung an Automatik, Aufgabenplaner und automation/runtime.
Nur neuer Diagnosebericht, Plan.md und Arbeitsstand in diesem Schritt geändert;
vorhandene Änderungen und Originaldaten erhalten.
Offen: tatsächliche Timeout-Ursache, reale Prüfung 005/009, unabhängige
Quantisierung und kalibrierte Geometrie. Keine Exportfreigabe.
Genau ein nächster kleiner Schritt: begrenzten Fortschrittsnachweis im
Einzelpositionsleser vorbereiten und synthetisch prüfen, ohne realen Vollscanlauf.
Lauf beendet; kein zweiter Schritt begonnen.

## Begrenzter Reader-Fortschritt 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte Protokolle
geprüft. Keine zusätzliche AGENTS.md gefunden; vorhandene Änderungen bleiben erhalten.
Ausgangsvergleich: python scripts/check_window_reports.py bestätigt sechs Berichte /
120 Fenster; maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m,
übrige Restabweichungen 0 m, geometry_verified=false.
Jetzt ausschließlich begrenzte Fortschrittsmeldungen auf stderr im Einzelpositionsleser
ergänzen: Start, jeweils eine Million gelesene Datensätze und bestätigtes Ende.
JSON auf stdout und vollständiger Lesedurchlauf bleiben erhalten.
Betroffen: crates/rtc360-core/examples/sample_attribute_probe.rs (inklusive Tests),
Plan.md, automation/Arbeitsstand.md; Testartefakte nur unter target.
Prüfung: gezielte synthetische Offline-Tests, keine reale Vollscanlesung.
Offen: Timeout-Ursache 005, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Keine Installation oder Steuerungsänderung.
Genau ein nächster kleiner Schritt: Fortschrittsmeldungen im Python-Adapter bei
Timeout erhalten und synthetisch prüfen.

Codeänderung abgeschlossen: Fortschrittscallback im Leser ergänzt; CLI schreibt
Zähler, verstrichene Sekunden und Abschlussstatus ausschließlich auf stderr.
Start und Millionenintervalle melden vollständig=false; Abschluss erst nach
bestätigter Datensatzanzahl. Synthetische Prüfungen für Meldungsgrenzen,
unveränderte Ergebnisse und abgewiesene doppelte Eingaben ergänzt.
Prüfung folgt unmittelbar. Offene Probleme unverändert; genau ein nächster
kleiner Schritt: Fortschrittsmeldungen im Python-Adapter bei Timeout erhalten
und synthetisch prüfen.

Synthetische Prüfung abgeschlossen: sechs Rust-Tests mit cargo test -p rtc360-core
--example sample_attribute_probe --offline --locked bestanden (0 Fehler).
Formatierung mit rustfmt --edition 2021 durchgeführt. Meldungsgrenzen sowie
Start/Ende an synthetischen Dateien mit und ohne Pose bestätigt; Ergebnisse
identisch, doppelte Eingaben erzeugen keine Fortschrittsmeldung.
Offline-Debug-Build für getrennte stdout/stderr-Prozessprüfung läuft; Cargo
meldet Copy-Fallback für nicht verfügbare Hardlinks, keine Installation.
Offen bleiben reale Laufzeit/Timeout-Ursache, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: Fortschrittsmeldungen im Python-Adapter
bei Timeout erhalten und synthetisch prüfen.

Prozessprüfung abgeschlossen: Offline-Debug-Build erfolgreich; synthetische Datei
 target/sample-attribute-tests/selection-25332-1796361933046229900.e57
mit [[1,0],[3,0],[0,0]] gelesen. stdout als JSON geparst, Status invalid/valid
erhalten; stderr enthält genau Start 0/3 vollständig=false und Ende 3/3
vollständig=true samt Sekunden. Erster Prüfversuch scheiterte am Umlautliteral
in der PowerShell-Pipe; mit Unicode-Escapes im Prüfsnippet bestanden, ohne
Readeränderung. Sechs Rust-Tests bestanden; git diff --check ohne Fehler.
Keine reale Referenzlesung; Release-Programm unverändert und noch ohne neue
Meldungen. Python-Adapter erhält Meldungen derzeit nicht als Prüfartefakt.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Fortschrittsmeldungen
im Python-Adapter bei Timeout erhalten und synthetisch prüfen.
Plan.md wird unmittelbar um diesen bestätigten Befund ergänzt.

Planänderung abgeschlossen: Fortschrittsnachweis, sechs bestandene Tests und
synthetische Prozessprüfung in Plan.md festgehalten. Nur Reader samt Tests,
Plan.md und Arbeitsstand als Quelldateien geändert; Build-/Testartefakte unter
target. Vorhandene Änderungen und Daten erhalten; Automatik, Aufgabenplaner,
Kontingentsteuerung und automation/runtime unberührt. Keine Zusatzrechte nötig.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Fortschrittsmeldungen im Python-Adapter
bei Timeout erhalten und synthetisch prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Timeout-Fortschritt im Python-Adapter 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich mit python scripts/check_window_reports.py: sechs Berichte /
120 Fenster bestanden; maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m,
übrige Restabweichungen 0 m; geometry_verified=false.
Jetzt nur stderr-Fortschritt bei Timeout in der Adapterfehlermeldung erhalten;
Bytes sicher als UTF-8 anzeigen, ursprüngliche Exception als Ursache erhalten.
Betroffen: scripts/sample_probe_results.py, scripts/test_sample_probe_results.py,
Plan.md und automation/Arbeitsstand.md. Synthetische Tests für Bytes, Text,
fehlende Ausgabe und abgeschnittenes UTF-8; kein reales E57-Lesen.
Offen: dauerhafte Diagnoseablage im separaten realen Prüflauf, Timeout-Ursache
005, reale Prüfung 005/009, Quantisierung und Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: Timeout-Diagnose im realen Einzelreferenz-
Prüflauf als separates Artefakt erhalten und synthetisch prüfen.

Codeänderung abgeschlossen: Timeout separat behandelt, vorhandenes stderr in
Fehlermeldung erhalten, Bytes mit UTF-8-Ersatzzeichen darstellbar. Originalbytes
bleiben über die Exception-Ursache erhalten; partielle stdout-Antwort wird nicht
als Ergebnis verarbeitet. Fünf synthetische Fälle ergänzt; Prüfung folgt jetzt.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Timeout-Diagnose im realen Einzelreferenz-
Prüflauf als separates Artefakt erhalten und synthetisch prüfen.

Prüfung abgeschlossen: python -m unittest discover -s scripts -p
 test_sample_probe_results.py: zwölf Tests bestanden, einschließlich fünf
Timeout-Fällen. Original-Exception und stderr erhalten, Referenz/Zeitlimit
angezeigt, kein zweiter Prozessaufruf und keine Ergebniszuordnung bei Timeout.
git diff --check bestanden (nur vorhandene Zeilenende-Hinweise).
Kein realer Scanlauf, keine Aussage zur tatsächlichen Timeout-Ursache.
Plan.md wird jetzt um diesen geprüften Befund ergänzt.
Offen: separate Diagnoseablage des realen Prüflaufs, reale Prüfung 005/009,
Quantisierung und Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: Timeout-Diagnose im realen Einzelreferenz-
Prüflauf als separates Artefakt erhalten und synthetisch prüfen.

Planänderung abgeschlossen: bestätigten Adapterbefund und nächsten Schritt
in Plan.md festgehalten. Dieser Lauf änderte ausschließlich Adapter, Adaptertests,
Plan.md und Arbeitsstand. Bestehende Änderungen und Originalberichte erhalten;
Automatik, Kontingentsteuerung, Aufgabenplaner und automation/runtime unberührt.
Keine Installation oder Zusatzrechte benötigt. Der separate reale Prüflauf
check_real_sample_probe.py ist unverändert und speichert noch keine Timeout-Diagnose.
Offen bleiben reale Prüfung 005/009, Timeout-Ursache, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Timeout-Diagnose im
realen Einzelreferenz-Prüflauf als separates Artefakt erhalten und synthetisch prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Timeout-Diagnoseartefakt 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, Diff und letzte Arbeitsstände
geprüft. Vorhandene Änderungen bleiben erhalten. Ausgangsvergleich mit
python scripts/check_window_reports.py bestätigt sechs Berichte / 120 Fenster;
maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m, übrige Restwerte 0 m.
Jetzt ausschließlich Timeout-Diagnose im separaten Einzelreferenz-Prüflauf als
JSON-Artefakt sichern; partielle Leserantwort nicht als Ergebnis übernehmen.
Betroffen: scripts/check_real_sample_probe.py, neuer synthetischer Test
scripts/test_real_sample_probe.py, Plan.md und automation/Arbeitsstand.md.
Prüfung: simulierte Timeouts einschließlich fehlendem und abgeschnittenem stderr;
kein reales E57-Lesen. Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung
und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: vorhandenen Release-Reader mit dem bereits
synthetisch geprüften Fortschrittsnachweis offline neu bauen und prüfen.

Codeänderung abgeschlossen: Timeout erzeugt separates timeout.json mit Referenz,
Reader-Profil/-Hash, Eingangs-Hash, Zeitlimit, Laufzeit und stderr; Originalexception
bleibt Ursache. UTF-8-Teilbytes werden lesbar ersetzt. Keine Ergebniszuordnung
oder Wiederholung bei Timeout. Fünf synthetische Fälle ergänzt; Prüfung folgt.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Release-Reader mit Fortschrittsnachweis offline
neu bauen und prüfen.

Prüfung abgeschlossen: neuer Test mit fünf Timeout-Fällen bestanden; zwölf
bestehende Adaptertests bestanden. Diagnoseinhalt und Reader-Hash bestätigt,
kein zweiter Prozessaufruf, keine Ergebniszuordnung und keine result.json bei
Timeout. git diff --check ohne Fehler (nur bestehende Zeilenende-Hinweise).
Kein reales E57-Lesen; Timeout-Ursache bleibt offen. Plan.md wird jetzt um den
bestätigten Befund ergänzt. Keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Release-Reader mit Fortschrittsnachweis offline
neu bauen und prüfen.

Planänderung abgeschlossen: bestätigten Diagnosebefund und genau einen nächsten
Schritt in Plan.md festgehalten. Dieser Lauf änderte ausschließlich den separaten
Prüflauf, dessen neuen Test, Plan.md und Arbeitsstand. Bestehende Änderungen und
Originalberichte erhalten; geschützte Automatikdateien und automation/runtime
unberührt. Keine Installation oder Zusatzrechte benötigt.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt:
Release-Reader mit Fortschrittsnachweis offline neu bauen und prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Release-Reader mit Fortschritt 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, Diff-Übersicht und letzte
Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden. Skill Prog gelesen.
Ausgangsvergleich mit python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; übrige Restwerte 0 m, geometry_verified=false.
Jetzt ausschließlich den vorhandenen Reader offline im Release-Profil neu bauen
und seine sechs vorhandenen synthetischen Tests prüfen. Keine reale Scanlesung.
Betroffen: Build-/Testartefakte unter target, Plan.md und dieser Arbeitsstand.
CARGO_TARGET_DIR wird nur für diesen Prozess auf Workspace/target gesetzt.
Bestehende Quellenänderungen bleiben erhalten; keine Installation oder Änderung
an Automatik, Kontingentsteuerung, Aufgabenplaner und automation/runtime.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit
dem aktualisierten Release-Reader und erhaltener Timeout-Diagnose begrenzt prüfen.

Build abgeschlossen: cargo build -p rtc360-core --example sample_attribute_probe
--release --offline --locked erfolgreich (2,95 s). Release-Programm unter
target/release/examples/sample_attribute_probe.exe aktualisiert; keine Quelle
geändert. Vorhandene synthetische Release-Tests folgen unmittelbar.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem aktualisierten
Release-Reader und erhaltener Timeout-Diagnose begrenzt prüfen.

Release-Prüfung abgeschlossen: sechs vorhandene synthetische Tests bestanden
(0 Fehler); Fortschrittsgrenzen, Auswahl, Status, lokale XYZ, Scanpose und
Typmetadaten geprüft. Build 32,77 s, Tests 0,02 s. Programm-SHA-256:
f0519edd3fd7a67809971c352653390590d7c275f9534e050f6a8d00f4040364.
Jetzt getrennte stdout/stderr-Prüfung des gebauten Release-Programms an einer
vorhandenen synthetischen Datei; keine reale Referenzlesung.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem aktualisierten
Release-Reader und erhaltener Timeout-Diagnose begrenzt prüfen.

Prozessprüfung abgeschlossen: aktualisiertes Release-Programm mit vorhandener
synthetischer selection-25332-1796361933046229900.e57 und [[1,0],[3,0],[0,0]]
geprüft. stdout ist gültiges JSON, Statusfolge invalid/valid erhalten; stderr
enthält genau Start 0/3 vollständig=false und Ende 3/3 vollständig=true.
Kein reales E57-Lesen und keine Aussage zur tatsächlichen Timeout-Ursache.
Plan.md wird jetzt um Build, Tests und Programmhash ergänzt.
Offen: reale Prüfung 005/009, Quantisierung und kalibrierte Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit
dem aktualisierten Release-Reader und erhaltener Timeout-Diagnose begrenzt prüfen.

Planänderung abgeschlossen: Offline-Release-Build, sechs Tests, synthetische
Prozessprüfung und Programmhash in Plan.md festgehalten. Dieser Schritt änderte
nur Plan.md, Arbeitsstand und Build-/Testartefakte unter target. Vorhandene
Quellenänderungen und Originalberichte erhalten; geschützte Automatikdateien
und automation/runtime unberührt. Keine Installation oder Zusatzrechte nötig.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt
005 mit dem aktualisierten Release-Reader und erhaltener Timeout-Diagnose
zeitlich begrenzt prüfen. Lauf beendet; kein zweiter Schritt begonnen.

## Begrenzter Referenzlauf 005 mit Fortschritt – 04.12.2026

Vor Änderungen: Plan.md, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände geprüft; keine weitere AGENTS.md gefunden. Skill Prog
angewendet. Ausgangsvergleich python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster; maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m, übrige Restwerte 0 m, geometry_verified=false.
Jetzt genau einen Prüflauf für 005 mit vorhandenem Release-Reader und festem
90-Sekunden-Zeitlimit durchführen. Vorhandener Versuch ohne Fortschritt bleibt
erhalten; keine Wiederholung bei Timeout. Betroffen: neuer eindeutiger Ordner
unter target/real-probe-005-*, Plan.md und automation/Arbeitsstand.md.
Keine Quelländerung, Installation oder Änderung geschützter Automatikdateien.
Prüfung: fixierte Eingabe vor/nach Übergabe, Status-/Typzuordnung bei Erfolg,
sonst erhaltene Timeout-Diagnose auf Fortschritt prüfen.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt wird nach
diesem Lauf anhand seines Befunds festgelegt.

Prüflauf abgeschlossen: 005 nach festem 90-Sekunden-Zeitlimit beendet (Exit 1).
Eingabeprüfung aller 10.080 Positionen vor und nach Übergabe bestanden.
Neue Artefakte unter target/real-probe-005-1796379002120086500: input.json und
timeout.json; keine vollständige Leserantwort. Diagnose wird jetzt geprüft;
Eingangszähler sind kein realer Statusnachweis. Keine Geometrie-/Exportfreigabe.
Offen: Timeout-Ursache, reale Prüfung 005/009 und Quantisierung.
Genau ein nächster kleiner Schritt: erhaltene Fortschrittsdiagnose anhand des
Reader-Codes auf den zeitbestimmenden Verarbeitungsschritt eingrenzen, ohne
weiteren realen Scanlauf.

Diagnoseprüfung abgeschlossen: 33 Fortschrittsmeldungen, zuletzt 32.000.000 von
60.222.008 Datensätzen bei 31,225 s; danach keine weitere gespeicherte Meldung.
Timeout-Laufzeit 90,282 s. Reader-Hash gegen Programmdatei, Eingangs-Hash und
Referenz gegen Übergabe bestätigt; alle Meldungen vollständig=false;
keine result.json vorhanden. Dies grenzt den beobachteten Fortschritt ein,
belegt aber keine Ursache des anschließenden Ausbleibens weiterer Meldungen.
Plan.md wird um diesen Befund ergänzt. Offen: reale Prüfung 005/009,
Quantisierung und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: erhaltene Fortschrittsdiagnose anhand des
Reader-Codes auf den zeitbestimmenden Verarbeitungsschritt eingrenzen, ohne
weiteren realen Scanlauf.

Planänderung abgeschlossen: begrenzten Prüflauf, erhaltene Diagnose und nächsten
Schritt in Umsetzungsstand und Abschnitt 9 festgehalten. Bestehende Änderungen
und Originalberichte erhalten. Dieser Lauf änderte nur Plan.md, Arbeitsstand
und neue Prüfartefakte unter target; keine Zusatzrechte oder Installation nötig.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt: erhaltene
Fortschrittsdiagnose anhand des Reader-Codes auf den zeitbestimmenden
Verarbeitungsschritt eingrenzen, ohne weiteren realen Scanlauf.
Lauf beendet; kein zweiter Schritt begonnen.

Abschlussprüfung: Erste Diagnose-Assertion scheiterte beim Umlautvergleich in
der PowerShell-Pipe; mit Unicode-Escape erneut ausgeführt und vollständig
bestanden (33 Meldungen, beide Hashes, Referenz, Zeitlimit, fehlende result.json).
Diagnosedatei unverändert. git diff --check bestanden, nur bestehende
Zeilenende-Hinweise. Offene Probleme und genau ein nächster kleiner Schritt
bleiben wie oben dokumentiert; kein weiterer Scanlauf.

## Eingrenzung der Fortschrittslücke 005 – 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände gelesen; keine zusätzliche AGENTS.md gefunden. Skill Prog angewendet.
Ausgangsvergleich mit python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m, übrige Restwerte 0 m, geometry_verified=false.
Jetzt ausschließlich vorhandene timeout.json und Reader-Kontrollfluss vergleichen;
kein neuer Scanlauf und keine Reader-Änderung. Betroffene Dateien:
docs/reader-laufzeitvergleich.md, Plan.md, automation/Arbeitsstand.md.
Prüfung: gespeicherte Fortschrittsintervalle, Reihenfolge der Reader-Phasen und
Hashes der erhaltenen Diagnose/Programmeingabe. Bestehende Änderungen bleiben erhalten.
Offen: tatsächliche Timeout-Ursache, reale Prüfung 005/009, Quantisierung und
kalibrierte Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt:
auf Basis dieser Eingrenzung einen gezielten synthetischen Diagnose-Test festlegen.

Dokumentationsänderung abgeschlossen: docs/reader-laufzeitvergleich.md ergänzt
um Diagnosezuordnung, 33 Meilensteine, Intervallstatistik und Code-Phasen.
Historische Hash-Prüfung ausdrücklich als vor dem Neubau gültig markiert.
Lesende Python-Prüfung bestanden: Programmhash, Eingangs-Hash, Referenz,
Meldeanzahl/-folge und fehlende Ergebnisdatei. Erstes Intervall 5,941 s,
weitere 0,781–0,934 s, Median 0,794 s. Kein kausaler Engpass nachgewiesen;
Elternprozess-/Reader-Zeitdifferenz ist keine Phasendauer. Keine Quelländerung.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie.
Genau ein nächster kleiner Schritt: getrennte Zeitmessung für Iterator-Lieferung
und Datensatzverarbeitung im Reader vorbereiten und synthetisch prüfen,
ohne realen Scanlauf. Plan wird jetzt um den gesicherten Befund ergänzt.

Planänderung abgeschlossen: gesicherte Diagnoseeingrenzung und genau einen
Folgeschritt in Umsetzungsstand und Abschnitt 9 festgehalten. Bestehende
Änderungen erhalten. Offen bleiben Timeout-Ursache, reale Prüfung 005/009,
Quantisierung und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: getrennte Zeitmessung für Iterator-Lieferung
und Datensatzverarbeitung im Reader vorbereiten und synthetisch prüfen,
ohne realen Scanlauf. Abschließend dokumentierten Reproduktionsblock und Diff prüfen.

Abschlussprüfung bestanden: aktuellen Reproduktionsblock direkt aus der
Dokumentation ausgeführt; alle Assertions und dokumentierten Zahlen bestätigt.
git diff --check bestanden, lediglich bestehende Zeilenende-Hinweise.
Dieser Lauf änderte ausschließlich docs/reader-laufzeitvergleich.md, Plan.md
und diesen Arbeitsstand. Keine Installation, Zusatzrechte oder neuen Scanläufe;
geschützte Automatikdateien und automation/runtime unberührt.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: getrennte Zeitmessung
für Iterator-Lieferung und Datensatzverarbeitung im Reader vorbereiten und
synthetisch prüfen, ohne realen Scanlauf. Lauf beendet; kein zweiter Schritt.

## Getrennte Reader-Zeitmessung – 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, Diff und letzte Arbeitsstände geprüft.
Ausgangsvergleich python scripts/check_window_reports.py bestanden: sechs Berichte,
120 Fenster, maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m;
übrige Restabweichungen 0 m, geometry_verified=false. Bestehende Änderungen bleiben.
Jetzt ausschließlich kumulierte Zeiten für Iterator-Lieferung und Verarbeitung
im Reader ergänzen und synthetisch prüfen. Betroffen:
crates/rtc360-core/examples/sample_attribute_probe.rs, Plan.md, dieser Arbeitsstand
sowie Build-/Testartefakte unter target. Kein realer Scanlauf oder Release-Neubau.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: den instrumentierten
Reader offline im Release-Profil bauen und synthetisch auf Prozessebene prüfen.

Codeänderung abgeschlossen: getrennte kumulierte Duration-Werte für next()
und Datensatzverarbeitung ergänzt; Ausgabe auf stderr an bisherigen Meilensteinen.
Lieferung umfasst I/O und Decodierung; Ausgabe, Vorbereitung und JSON-Aufbau sind
nicht enthalten. Zusätzliche Zeitabfragen pro Datensatz verursachen Messaufwand;
die Werte sind Diagnosezeiten, kein unverfälschter Laufzeitbenchmark.
Synthetische Prüfung folgt: getrennte Summen, Startwerte, monotone Endwerte und
bestehende Auswahl-/Status-/XYZ-/Posetests. Kein realer Scanlauf.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: instrumentierten Reader offline im
Release-Profil bauen und synthetisch auf Prozessebene prüfen.

Prüfung abgeschlossen: cargo test -p rtc360-core --example sample_attribute_probe
--offline --locked mit CARGO_TARGET_DIR=Workspace/target: sieben Tests bestanden,
0 Fehler (Tests 0,03 s). Getrennte Summierung und synthetischer E57-Lesepfad mit
unveränderter Auswahl, Status, XYZ und Scanpose bestätigt. rustfmt angewendet;
git diff --check bestanden, nur bestehende Zeilenende-Hinweise. Keine reale
Laufzeit-/Engpassaussage und kein Release-Neubau. Plan wird jetzt ergänzt.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: instrumentierten Reader
offline im Release-Profil bauen und synthetisch auf Prozessebene prüfen.

Planänderung abgeschlossen: bestätigte Zeitmessung, sieben Tests und Grenzen
in Plan.md festgehalten. Dieser Lauf änderte ausschließlich den separaten Reader,
Plan.md und diesen Arbeitsstand sowie erzeugte Build-/Testartefakte unter target.
Vorhandene Änderungen und Daten erhalten; geschützte Automatikdateien und
Runtime unberührt. Keine Installation oder Zusatzrechte benötigt.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: instrumentierten Reader
offline im Release-Profil bauen und synthetisch auf Prozessebene prüfen.
Lauf beendet; kein zweiter Schritt begonnen.

## Instrumentierter Release-Reader – 04.12.2026 – begonnen

Vor Änderungen: Plan.md, übergebene Projektkonventionen, vorhandenen Diff und
letzte Arbeitsstände geprüft; keine weitere AGENTS.md gefunden. Skill Prog gelesen.
Ausgangsvergleich python scripts/check_window_reports.py bestanden: sechs Berichte /
120 Fenster, maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m,
übrige Restabweichungen 0 m, geometry_verified=false.
Jetzt ausschließlich den bereits instrumentierten Reader offline im Release-Profil
bauen und mit vorhandenen synthetischen Tests sowie einem Prozessaufruf prüfen.
Betroffen: Build-/Testartefakte unter target, Plan.md und dieser Arbeitsstand.
Keine Quelländerung oder reale Scanlesung; bestehende Änderungen bleiben erhalten.
CARGO_TARGET_DIR wird nur im Buildprozess auf Workspace/target gesetzt.
Offen: Timeout-Ursache, reale Prüfung 005/009, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt
005 mit dem instrumentierten Release-Reader zeitlich begrenzt prüfen.

Build abgeschlossen: cargo build -p rtc360-core --example sample_attribute_probe
--release --offline --locked erfolgreich (4,04 s); Programm unter
 target/release/examples/sample_attribute_probe.exe aktualisiert, keine Quelle geändert.
Jetzt sieben vorhandene synthetische Tests im Release-Profil prüfen.
Offen bleiben Timeout-Ursache, reale Prüfung 005/009, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem
instrumentierten Release-Reader zeitlich begrenzt prüfen.

Release-Tests abgeschlossen: sieben Tests bestanden, 0 Fehler (0,02 s;
Testbuild 3,15 s). Getrennte Zeitsummierung, Fortschrittsgrenzen, Auswahl,
Status, lokale XYZ, Scanpose und Typmetadaten bestätigt.
Jetzt synthetische Prozessebene prüfen: JSON auf stdout, Start/Ende und zwei
monotone Phasenzeitpaare auf stderr. Kein realer Scanlauf.
Offene Probleme unverändert; keine Geometrie-/Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 005 mit dem instrumentierten
Release-Reader zeitlich begrenzt prüfen.

Prozessprüfung abgeschlossen: vorhandene synthetische
selection-25332-1796361933046229900.e57 mit [[1,0],[3,0],[0,0]] gelesen.
JSON, Statusfolge invalid/valid, fehlende Zelle ausgelassen, lokale XYZ
[1.25,-2.5,3.75] und drei XYZ-Typmetadaten bestätigt. Genau vier stderr-Zeilen:
Start 0/3, Phasenzeiten null, Ende 3/3, monotone Phasenzeiten
(Lieferung 0,000003 s; Verarbeitung 0,000011 s in diesem Aufruf).
Erste Prüfassertion am Umlautvergleich fehlgeschlagen; stderr separat inspiziert
und Prüfung mit ASCII-Präfix/Statussuffix wiederholt, vollständig bestanden.
Keine Reader-Änderung. Programm-SHA-256:
b0c4ef806ccdc9781d7fb5e6abebacadca485d92802c0421bb44f1936f63a561.
Plan.md wird jetzt um Build und gesicherte synthetische Ergebnisse ergänzt.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt 005 mit
dem instrumentierten Release-Reader zeitlich begrenzt prüfen.

Planänderung abgeschlossen: Offline-Release-Build, sieben Tests, synthetische
Prozessprüfung und Programmhash in Plan.md festgehalten. Bestehende Änderungen
und Originalberichte erhalten. Dieser Lauf änderte nur Plan.md, Arbeitsstand
und Build-/Testartefakte unter target. Keine Installation oder Zusatzrechte;
geschützte Automatikdateien und automation/runtime unberührt.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt: Standpunkt
005 mit dem instrumentierten Release-Reader zeitlich begrenzt prüfen.
Lauf beendet; kein zweiter Schritt begonnen.

## Instrumentierter Referenzlauf 005 – 04.12.2026 – begonnen

Vor Änderungen: Plan, übergebene Projektkonventionen, vorhandenen Diff und letzte
Arbeitsstände geprüft; keine zusätzliche AGENTS.md gefunden. Skill Prog angewendet.
Ausgangsvergleich mit python scripts/check_window_reports.py bestanden:
sechs Berichte / 120 Fenster, maximale Mittelpunktrestabweichung
2,1316282072803006e-14 m; übrige Restabweichungen 0 m, geometry_verified=false.
Jetzt genau einen Lauf für 005 mit dem vorhandenen instrumentierten Release-Reader
und unverändertem 90-Sekunden-Limit durchführen, ohne Wiederholung bei Timeout.
Betroffen: neuer eindeutiger Ordner target/real-probe-005-*, Plan.md und dieser
Arbeitsstand. Keine Quelländerung; vorhandene Änderungen und Daten bleiben erhalten.
Prüfung: fixierte Übergabe, Reader-Hash, Status-/Typzuordnung bei Erfolg bzw.
erhaltene Phasenzeiten bei Timeout. Abschnitt 9 des Plans ist gegenüber dem
neuesten Umsetzungsstand veraltet und wird mit dem neuen Befund aktualisiert.
Offen: reale Prüfung 005/009, Timeout-Ursache, Quantisierung und kalibrierte
Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt: den erhaltenen
Befund zur Festlegung der nächsten Einzelprüfung auswerten, ohne weiteren Scanlauf.

Prüflauf abgeschlossen: Exit 0, Standpunkt 005 in 56,390 s vollständig zugeordnet.
Alle 3.360 fixierten Positionen statusgleich: 1.183 valid, 2.177 missing.
Eingabeprüfung aller 10.080 Positionen vor und nach Übergabe bestanden.
Ergebnis: target/real-probe-005-1796380194097445700/result.json.
XYZ jeweils ScaledInteger, Integergrenzen -2147483647 bis 2147483647,
scale=0,00001 m und offset=0 m. Reader-Hash entspricht dem geprüften Build:
b0c4ef806ccdc9781d7fb5e6abebacadca485d92802c0421bb44f1936f63a561.
Der erfolgreiche Lauf erklärt frühere Timeouts nicht. Der bestehende Prüflauf
speichert stderr bei Erfolg nicht; keine erhaltenen Phasenzeiten für diesen Lauf.
Offen: reale Prüfung 009, Ursache früherer Timeouts, tatsächliche Quantisierung
und kalibrierte Geometrie; keine Exportfreigabe. Genau ein nächster kleiner Schritt:
Standpunkt 009 mit derselben fixierten Auswahl und demselben instrumentierten
Release-Reader zeitlich begrenzt prüfen. Jetzt Ergebnisartefakt lesend verifizieren
und gesicherten Befund in Plan.md einschließlich Abschnitt 9 festhalten.

Planänderung abgeschlossen: bestätigten Lauf 005 und genau einen nächsten Schritt
in Umsetzungsstand und Abschnitt 9 festgehalten; bisherige Stände bleiben historisch
erhalten. Lesende Artefaktprüfung bestanden: Referenz, Eingangs-/Programmhash,
3.360 Positionen, Statuszahlen, XYZ-Typmetadaten, Laufzeit unter 90 s und
geometry_verified=false. Keine Timeout-Datei im neuen Ergebnisordner.
Dieser Lauf änderte nur Plan.md, diesen Arbeitsstand und neue Artefakte unter target.
Keine Quelländerung, Installation oder Zusatzrechte; geschützte Automatikdateien
und automation/runtime unberührt. Offen: reale Prüfung 009, frühere Timeouts,
Quantisierung und kalibrierte Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: Standpunkt 009 mit derselben fixierten Auswahl
und demselben instrumentierten Release-Reader zeitlich begrenzt prüfen.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.

## Instrumentierter Referenzlauf 009 – 04.12.2026 – begonnen

Vor Änderungen: Plan, Projektkonventionen, vorhandenen Diff und letzte Arbeitsstände
geprüft; keine zusätzliche AGENTS.md gefunden. Skill Prog angewendet.
Ausgangsvergleich python scripts/check_window_reports.py bestanden: sechs Berichte /
120 Fenster; maximale Mittelpunktrestabweichung 2,1316282072803006e-14 m,
übrige Restabweichungen 0 m, geometry_verified=false. Kein vorhandener Lauf 009
unter target gefunden. Release-Hash entspricht dem bestätigten Lauf 005.
Jetzt genau einen Lauf 009 mit vorhandener fixierter Auswahl und Release-Reader
bei unverändertem 90-Sekunden-Limit durchführen, keine Wiederholung bei Timeout.
Betroffen: neuer Ordner target/real-probe-009-*, Plan.md und dieser Arbeitsstand.
Keine Quelländerung; vorhandene Änderungen und Daten bleiben erhalten.
Prüfung: Übergabe, Referenz, Eingangs-/Programmhash, Status und XYZ-Typmetadaten;
bei Timeout ausschließlich erhaltene Diagnose prüfen. Offen: reale Prüfung 009,
frühere Timeouts, tatsächliche Quantisierung und Geometrie; keine Exportfreigabe.
Genau ein nächster kleiner Schritt: anhand des erhaltenen Befunds die nächste
begrenzte Prüfung festlegen, ohne einen weiteren Scanlauf zu starten.

Prüflauf abgeschlossen: Exit 0, Standpunkt 009 in 55,172 s vollständig zugeordnet.
Alle 3.360 fixierten Positionen statusgleich: 1.198 valid, 2.162 missing.
Eingabeprüfung aller 10.080 Positionen vor und nach Übergabe bestanden.
Ergebnis: target/real-probe-009-1796380492427245500/result.json.
XYZ jeweils ScaledInteger, scale=0,00001 m, offset=0 m, Integergrenzen
-2147483647 bis 2147483647. Keine Quelländerung, keine Geometrie-/Exportfreigabe.
Jetzt Artefakt lesend verifizieren und gesicherten Befund in Plan.md festhalten.
Offen: tatsächliches Koordinatenraster, frühere Timeouts und kalibrierte Geometrie;
der erfolgreiche Lauf erhält keine stderr-Phasenzeiten.
Genau ein nächster kleiner Schritt: anhand der gespeicherten Ergebnisse 001/005/009
den reproduzierbaren Prüfvertrag für Quantisierung nach Entfernung und Elevation
festlegen, ohne weitere E57-Lesung.

Planänderung abgeschlossen: bestätigten Lauf 009 und genau einen nächsten Schritt
in Umsetzungsstand und Abschnitt 9 festgehalten. Lesende Artefaktprüfung bestanden:
Referenz, Eingangs-/Programmhash, 3.360 Positionen, Statuszahlen, XYZ-Typmetadaten,
Laufzeit unter 90 s, geometry_verified=false und keine Timeout-Datei.
Dieser Lauf änderte nur Plan.md, diesen Arbeitsstand und neue Artefakte unter target.
Vorhandene Änderungen erhalten; keine Quelländerung, Installation oder Zusatzrechte.
Geschützte Automatikdateien und automation/runtime unberührt.
Offen: tatsächliches Koordinatenraster, frühere Timeouts und kalibrierte Geometrie;
keine Exportfreigabe. Genau ein nächster kleiner Schritt: anhand der gespeicherten
Ergebnisse 001/005/009 den reproduzierbaren Prüfvertrag für Quantisierung nach
Entfernung und Elevation festlegen, ohne weitere E57-Lesung.
Lauf beendet; kein zweiter Entwicklungsschritt begonnen.
