<!-- Zweck: Lokale Windows-Automatik bedienen und ihre Grenzen dokumentieren.
Hardware: Windows-PC. Autor: Codex für Johann Gerner. -->
# Lokale Kontingentautomatik

Die Windows-Aufgabe `leica-e57-konverter-kontingentautomatik` prüft alle fünf Minuten
die aktuellen Kontingente über `codex app-server`, Methode `account/rateLimits/read`.
Geprüfte Schnittstelle: lokal installiertes Codex 0.173.0-alpha.4.1.
Es werden keine Zugangsdaten kopiert oder im Projekt gespeichert.

Nur eine frische Antwort mit beiden Fenstern (300 und 10.080 Minuten), gültigen
Prozentwerten und zukünftigen Resetzeitpunkten sowie bestätigtem
`ordinaryUsageAllowed=true` erlaubt einen Start. Ab **80 %** wird pausiert.
Ein gemeldeter Reset wird als Sperrzeit gespeichert: sinkende Prozentwerte vor
diesem Zeitpunkt geben die Arbeit nicht frei. Nach Ablauf muss eine neue
Serverantwort beide Kontingente unter 80 % bestätigen. Fehlende Daten,
Verbindungsfehler und unklare Antworten führen immer zur Pause.
Die Automatik löst keine Resets aus und kauft/verwendet keine Reset-Credits.

Jeder Lauf startet höchstens einen kleinen Codex-Arbeitsschritt mit
`workspace-write` und ohne interaktive Rechtefreigaben. Der erste Auftrag ist
der Rohdaten-/E57-Rasterfenstervergleich aus Plan.md, unter Berücksichtigung
bereits abgeschlossener Analysen. Nach jedem erfolgreichen Schritt wird erst
beim nächsten Aufgabentermin mit erneuter Kontingentprüfung fortgesetzt.

Während der Arbeit wird zusätzlich alle 30 Sekunden abgefragt. Sobald eine
Abfrage eine Grenze oder fehlende Daten meldet, wird der gestartete Prozessbaum
beendet. Bereits geschriebene Dateien bleiben erhalten. Die nächste Ausführung
liest den Arbeitsstand und prüft unterbrochene Änderungen. Eine einzelne
Modellanfrage und parallele manuelle Nutzung können das Kontingent zwischen
Abfragen über 80 % anheben; ein mathematisch exakter Verbrauchsdeckel ist damit
nicht garantiert. Zielzeit je Schritt: fünf Minuten; nach zehn Minuten wird
beendet und auf manuelle Prüfung gestellt.

## Dateien und Bedienung

- `Arbeitsstand.md`: fachlicher Fortsetzungsstand, vor Änderungen und nach Teilergebnissen aktualisiert.
- `runtime/state.json`: Status, letzte Messung, Reset-Sperren und Protokollpfade.
- `runtime/dry-run.json`: separate Probelaufausgabe; startet keinen Worker.
- `runtime/step-*.jsonl` und `*-result.txt`: lokale Laufprotokolle und Ergebnisse.
- `runtime/runner.lock`: Betriebssystem-Dateisperre gegen parallele Läufe.

`paused` wird bei wieder verfügbaren Kontingenten automatisch erneut geprüft.
`needs_review` (Fehler, Zeitüberschreitung, fehlende Rechte oder unerwarteter
Abbruch) und `complete` starten keine weitere Arbeit. Nach manueller Klärung
kann der Status in `runtime/state.json` auf `waiting` gesetzt werden;
Reset-Sperren dabei erhalten. Vorher die Windows-Aufgabe deaktivieren.
Die Steuerungsdateien darf der Worker nicht selbst ändern.

```powershell
# Tests, echte Kontingentabfrage und Task-XML-Vorschau ohne Registrierung:
powershell.exe -NoProfile -File tools/Install-LocalAutomation.ps1 -Probelauf

# Installation, erneut mit Tests und Probelauf vor Registrierung:
powershell.exe -NoProfile -File tools/Install-LocalAutomation.ps1

# Bedienung der eingerichteten Aufgabe:
Get-ScheduledTaskInfo -TaskName 'leica-e57-konverter-kontingentautomatik'
Disable-ScheduledTask -TaskName 'leica-e57-konverter-kontingentautomatik'
Enable-ScheduledTask -TaskName 'leica-e57-konverter-kontingentautomatik'
```

Die Aufgabe läuft verborgen über `pythonw.exe`, mit normalen Rechten und nur
bei angemeldetem Windows-Benutzer. Der Rechner muss eingeschaltet sein;
nach verpassten Terminen wird bei Verfügbarkeit nachgeholt. Der Installer
speichert absolute Python-/Codex-Pfade. Nach Verschieben des Projekts oder
Entfernen der verwendeten Codex-Version muss die Aufgabe neu eingerichtet werden.
Eine bestehende gleichnamige Aufgabe wird nicht ungeprüft überschrieben.

Runtime-Dateien und das zur Schnittstellenprüfung erzeugte Protokollschema sind
von Git ausgeschlossen. Vorhandene uncommittete Projektänderungen bleiben erhalten.
