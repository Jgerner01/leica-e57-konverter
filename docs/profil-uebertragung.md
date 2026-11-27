<!-- Zweck: Standpunktübergreifende Prüfung des diagnostischen Richtungsmodells.
Hardware: Leica RTC360 / Windows-PC. Autor: Codex für Johann Gerner. -->
# Übertragung des Richtungsprofils auf weitere Standpunkte

Die sechs Koeffizienten aus `D:\E57-Test` werden unverändert auf weitere Standpunkte des Projekts Blaubeurer Tor angewendet. Das ist eine Diagnose innerhalb des Referenzvergleichs, keine Änderung am Export. Die Koeffizienten werden weder am Zielstandpunkt nachgeschätzt noch anhand seiner Ergebnisse ausgewählt.

Quelle ist der [vollständige erste Diagnosebericht](e57-test-direction-comparison.json). Verwendet wird ausschließlich das dort angepasste Modell `profile_tangents_1_sin_el_cos_el`. Die Reihenfolge der Koeffizienten lautet quer `[1, sin(e), cos(e)]`, längs `[1, sin(e), cos(e)]`. Der neue Ausgabeblock heißt `frozen_external_profile`; `fitted_on_current_setup` ist dort `false`. Ein optionaler Profilbericht muss von einem anderen Standpunkt stammen. Ein fehlendes, mehrdeutiges oder unvollständiges Modell wird zurückgewiesen.

Zusätzlich bleibt die getrennte lokale Anpassung erhalten: Gerade Slice-Indizes bestimmen ein eigenes Profil, ungerade prüfen dieses. Diese lokale Variante dient dem Vergleich und ist von der unveränderten Übertragung klar getrennt. Bei der externen Variante sind dagegen sämtliche Ziel-Slices Prüfdaten; ihre Unterteilung in gerade und ungerade Indizes dient nur der Auswertung.

## Metadaten

Der Ausgangsstandpunkt stammt vom 10.11.2026, die zusätzlichen Standpunkte vom 03.07.2026. Alle stammen vom selben Gerät `RTC360-2985738` und melden die XML-API-Version `5.10.228`. Es sind andere Aufnahmen und Umgebungen, aber kein geräteübergreifender Test.

Die vollständigen `KinematicParameters` sind für den Ausgangsstandpunkt und alle neun ursprünglichen Standpunkte inhaltlich identisch. Verglichen wurde die kanonische JSON-Darstellung mit sortierten Schlüsseln, nicht die ursprüngliche XML-Formatierung. Parameter einschließlich Temperaturgradienten und Aufwärmfaktoren sind im [Inventar](transfer-kinematic-inventory.json) erhalten.

| Standpunkt | Temperatur laut XML [°C] | WarmUpState laut XML |
|---|---:|---:|
| E57-Test, Quelle | 22,00 | 0,045793 |
| Job 006 / 001 | 32,75 | 0,227150 |
| Job 006 / 005 | 35,75 | 0,593569 |
| Job 006 / 009 | 37,00 | 0,760962 |

Identische gespeicherte Parameter bedeuten nicht identische wirksame Geometrie: Das XML enthält ausdrücklich Temperaturgradienten und Aufwärmterme. Deren vollständige Anwendung und Zuordnung zur Spiegelgeometrie sind weiterhin ungeklärt. Temperatur, Umgebung, Entfernungsverteilung und Aufwärmzustand ändern sich gemeinsam; eine Ursache lässt sich daraus nicht isolieren.

## Ergebnisse

In den drei zusätzlich geprüften Standpunkten wurden zusammen **172.294.382 E57-Datensätze** gelesen und **168.232 geeignete Stichprobenpunkte** verglichen. Pro Standpunkt sind alle 21 Slices und beide Hemisphären enthalten.

| Standpunkt | Vergleichspunkte | XYZ-RMS vorher [mm] | XYZ-RMS mit unverändertem Profil [mm] | Größter verbleibender XYZ-Fehler [mm] |
|---|---:|---:|---:|---:|
| Job 006 / 001 | 52.369 | 22,891 | 4,139 | 210,331 |
| Job 006 / 005 | 58.798 | 18,140 | 3,538 | 173,086 |
| Job 006 / 009 | 57.065 | 16,738 | 4,062 | 209,284 |

Das Fehlermuster überträgt sich auf alle drei weiteren Aufnahmen: Die unveränderten Koeffizienten reduzieren den RMS deutlich. Das Ergebnis des ersten Referenzfalls ist damit nicht ausschließlich eine Anpassung an dessen Szene. Die dort erreichten rund 0,80 mm werden in diesen anderen Umgebungen jedoch nicht erreicht. Insbesondere bleiben Einzelfehler bis rund 21 cm bestehen.

Die zusätzlich lokal angepassten Profile erreichen auf ihren jeweils ungeraden Prüfslices 3,554 / 3,403 / 3,602 mm XYZ-RMS. Auch eine standpunktspezifische Anpassung der sechs Richtungskoeffizienten beseitigt die Restfehler somit nicht. Die vollständige Kalibrierformel, die Distanzabweichungen und unbekannte Zusatzdaten müssen weiterhin geprüft werden. Es wird keine allgemeine Messgenauigkeit aus diesen Stichproben abgeleitet.

## Grenzen und Reproduktion

Jede E57 wird vollständig gelesen; geometrisch verglichen wird jeder 1.024. Datensatz mit der direkten Rasterzuordnung. Wie beim bisherigen `compare-grid` müssen alle fünf untersuchten Nachbarspalten positive endliche Rohdistanzen besitzen. Daher kann die tatsächlich verglichene Zahl geringfügig unter der Stichprobenzahl liegen. Der Bericht weist beide Zahlen aus. Es gibt keine zusätzliche Ausreißerbereinigung durch das Profilmodell, und die Rohdistanzen bleiben unverändert.

Die unveränderte Übertragung und die lokale Anpassung verwenden für ihre Gesamtkennzahlen unterschiedliche Teilmengen: alle geeigneten Slices gegenüber ausschließlich ungeraden Prüfslices. Sie dürfen nicht als punktidentischer Modellvergleich ausgegeben werden. Die Einzelberichte enthalten die getrennten Slice-Paritätsgruppen für einen solchen Vergleich.

```powershell
cargo build -p rtc360-cli --release --target-dir C:/rust-target/leica-e57-konverter
python scripts/compare_transfer.py 'D:\3D-Scann Blaubeurer Tor\03.07.2026\Job 006-akPg' 'D:\3D-Scann Blaubeurer Tor\E57' docs/e57-test-direction-comparison.json --setups 001 005 009
```

Die Zusammenfassung liegt in [transfer-comparison.json](transfer-comparison.json); vollständige Einzelergebnisse liegen in `transfer-setup-001.json`, `transfer-setup-005.json` und `transfer-setup-009.json`. Die Metadatenprüfung aller neun Standpunkte ist von der geometrischen Prüfung der drei ausgewählten Standpunkte zu unterscheiden.

34 Kern-/Integrationstests und Clippy für Kern/CLI erfolgreich; Release-Build, Formatprüfung und Python-Syntaxprüfung erfolgreich. Geprüft wurden insbesondere unveränderte externe Koeffizienten trotz abweichender Zielbeobachtungen, fehlerhafte Profilberichte und die Zurückweisung desselben Quell-/Zielstandpunkts. `geometry_verified` und `production_correction` bleiben `false`.
