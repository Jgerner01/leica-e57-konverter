<!-- Zweck: Verbleibende Rohdistanzabweichungen gegen Leica-E57 eingrenzen.
Hardware: Leica RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Distanzfehler an drei weiteren Standpunkten

Die erneut ausgeführte Vergleichsprüfung ergänzt eine unabhängige Rangliste der 20 größten absoluten Distanzabweichungen und eine Verteilung nach Fehlergröße. Die bisherigen geometrischen Vergleiche bleiben unverändert. Untersucht wurden erneut 168.232 geeignete Stichprobenpunkte aus 172.294.382 vollständig gelesenen E57-Datensätzen der Standpunkte 001, 005 und 009 des Jobs 006.

Der Distanzfehler ist `Norm(vorhergesagte XYZ) − Norm(Referenz-XYZ)`. Eine reine Richtungsänderung bei unveränderter Rohdistanz kann diesen Unterschied nicht beseitigen. Sein Quadrat bildet eine Untergrenze für den quadratischen räumlichen Fehler desselben Punkts. Die folgenden Fehleranteile beziehen sich auf die Summen der **quadrierten** Fehler; sie sind keine Anteile der Punkte.

| Standpunkt | Distanz-RMS [mm] | Mittlerer vorzeichenbehafteter Fehler [mm] | Distanzanteil am verbleibenden quadratischen XYZ-Fehler mit externem Profil |
|---|---:|---:|---:|
| 001 | 3,850 | +0,044 | 86,52 % |
| 005 | 3,135 | +0,060 | 78,52 % |
| 009 | 3,701 | +0,052 | 83,02 % |

Eine optimal gewählte konstante Distanzverschiebung würde die Summe der quadrierten Distanzfehler lediglich um 0,013 / 0,037 / 0,020 % reduzieren. Dies folgt aus `Anzahl × Mittelwert² / Summe(Fehler²)`. Ein allgemeiner Offset erklärt die dominierenden Abweichungen daher nicht; es wurde keiner angewendet.

## Konzentration auf wenige große Abweichungen

| Standpunkt | Verglichene Punkte | Distanzfehler unter 1 mm | Punkte mit mindestens 10 mm Fehler | Deren Anteil an den quadrierten Distanzfehlern |
|---|---:|---:|---:|---:|
| 001 | 52.369 | 47.357 (90,43 %) | 704 (1,34 %) | 92,28 % |
| 005 | 58.798 | 54.766 (93,14 %) | 542 (0,92 %) | 92,56 % |
| 009 | 57.065 | 53.191 (93,21 %) | 709 (1,24 %) | 94,03 % |

Die Fehlerverteilung verwendet Untergrenzen 0, 1, 2, 5, 10, 50 und 100 mm. Untergrenzen sind inklusive, Obergrenzen exklusiv. Jeder geeignete Punkt wird genau einmal gezählt. Es wurde kein Punkt aufgrund seines Fehlers entfernt. Die Werte sind Stichprobenergebnisse; „unter 1 mm Distanzfehler“ bedeutet insbesondere nicht „unter 1 mm XYZ-Fehler“.

## Lokale Prüfung der jeweils 20 größten Distanzfehler

Der neue CLI-Befehl `inspect-range-outliers` liest dieselben unveränderten Rohdaten und untersucht 5×5-Fenster um die gesondert ausgewählten Distanzextreme. Im Gegensatz zu einer Rangliste nach XYZ-Fehler werden große Richtungsfehler nicht bevorzugt. Die bereits vorhandene XYZ-Rangliste und ihr Befehl bleiben verfügbar.

Für alle 60 untersuchten Extremfälle liegt die Referenzdistanz innerhalb der positiven Min-/Max-Spanne des Fensters. Die Spannweiten reichen von 0,139 m bis 64,672 m. Manche Umgebungen enthalten große Tiefensprünge, andere deutlich kleinere Schwankungen. Das ist kein Beweis für eine bestimmte Filterung, Mischmessung oder Nachbarzuordnung durch Leica.

Zusätzlich werden Median und mediane absolute Abweichung (MAD) der positiven endlichen Nachbardistanzen berechnet. Der Mittelpunkt ist dabei ausgeschlossen, damit sein Fehler die Vergleichsstatistik nicht selbst bestimmt. Negative und nicht endliche Werte werden aus dieser Statistik ausgeschlossen, bleiben aber wie bisher im Rohdatenfenster sichtbar beziehungsweise als `null` gekennzeichnet.

Ein Ersatz des Mittelpunktes durch diesen Nachbarschaftsmedian wäre nur in **8 / 7 / 3 von jeweils 20 Fällen** näher an der Referenzdistanz. In den übrigen 42 Fällen wäre er nicht besser. Eine pauschale Medianglättung ist durch diese Untersuchung somit nicht begründet und wurde nicht implementiert. Für Steigungen und Tiefensprünge ist der Nachbarschaftsmedian ohnehin kein unabhängiger Sollwert des Mittelpunkts.

Alle 60 Mittelpunkte haben den RLE-Rohwert 0; 46 haben den Nibble-Rohwert 4, die übrigen 14 den Wert 6. Diese Codes wurden nicht als Qualitätskennzeichnung interpretiert. Ohne Vergleich mit der gesamten Population und ohne bestätigte Semantik erlauben sie keinen Filter.

## Ergebnis und nächste Untersuchung

Der verbleibende RMS nach der Richtungsdiagnose wird überwiegend von wenigen großen Distanzabweichungen bestimmt. Die Mehrzahl der Distanzen liegt nahe am Leica-Export. Globale Distanzverschiebung und pauschaler Nachbarschaftsmedian sind keine ausreichende Erklärung beziehungsweise Verbesserung. Offen bleiben die Bedeutung der zusätzlichen Zeilenblöcke, mögliche Leica-Nachverarbeitung und die genaue Rekonstruktion der Rohdistanzen. Parallel ist die physikalische Zuordnung der Winkelkalibrierung weiterhin erforderlich.

Maschinenlesbare Ergebnisse: [Zusammenfassung](range-analysis/range-summary.json), [Vergleichsübersicht](range-analysis/transfer-comparison.json). Die vollständigen Vergleichsberichte und Umgebungsfenster liegen gemeinsam unter `docs/range-analysis/`; ältere Berichte wurden erhalten. Reproduktionsbefehle stehen in der README.

36 Kern-/Integrationstests, Clippy für Kern/CLI, Release-Build und Formatprüfung erfolgreich. Die zusätzlichen Tests sichern die unabhängige Distanzrangfolge, die einmalige Fehlerzählung, Klassengrenzen und die Nachbarstatistik ohne Mittelpunkt ab. Keine Filterung, Distanzkorrektur oder Exportfreigabe wurde daraus abgeleitet.
