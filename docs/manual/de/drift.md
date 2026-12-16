# Architektur-Drift

Die Seite „Architektur-Drift“ zeigt, wie sich Schichtverstöße, Zyklen zwischen Modulen und die Kopplung eines Projekts von Scan zu Scan entwickeln. So sehen Sie, ob die Architektur erodiert, bevor die Reparatur teuer wird.

## Architektur-Drift

Die Diagramme und die Tabelle lesen die Kennzahlen, die jeder Scan des Projekts speichert. Die Reihe beginnt mit dem ersten Scan nach dem Update auf eine Version, die diese Seite kennt; ältere Scans haben keine Kennzahlen.

### So öffnen

Öffnen Sie **Architektur-Drift** in der linken Leiste (verfügbar, sobald ein Projekt geöffnet ist). Dieselbe Antwort gibt es in der Konsole als `codeskimr drift [Projekt] [--window TAGE] [--group scan|day|week] [--json]`, über REST als Befehl `stats.drift` und für Agenten als MCP-Werkzeug `get_drift`.

### Aufbau

Drei Diagramme stehen nebeneinander (in einem schmalen Fenster brechen sie in Zeilen um): Schichtverstöße, Zyklen zwischen Modulen und Kopplung (die Summe der ausgehenden Abhängigkeiten). Darunter listet eine Tabelle jede Kennzahl jetzt, vor 30 Tagen und vor 6 Monaten, mit einem Urteil. Ein Hinweis unter der Tabelle erklärt, wie die Reihe zu lesen ist.

- Eine gestrichelte senkrechte Linie ist eine Markierung: „Version …“ dort, wo eine neue Programmversion den Scan gemacht hat, „Regeln geändert“ dort, wo Schichten, Regeln oder Baseline sich geändert haben. An einer solchen Linie kann eine Kennzahl springen, ohne dass sich der Code geändert hat.
- Eine Lücke in einer Linie ist ein Scan ohne Kennzahl; die Linie fällt dort nie auf null.
- Die Legende steht unter jedem Diagramm.

### Bedienung

- **Zeitraum** begrenzt die Diagramme auf die letzten 30 Tage, 3 Monate, 6 Monate, ein Jahr oder alle Scans.
- **Zusammenfassen** zeigt einen Punkt je Scan oder den letzten Scan je Tag oder je Woche.
- **Markierungen** zeigt Versionen und Regeln, nur eine der beiden Arten oder keine.
- **Bekannte getrennt zeigen** zeichnet die Schichtverstöße, die die Baseline verdeckt, als eigene Linie neben den neuen. Ausgeschaltet zeigt das Diagramm eine Linie für alle.
- Das Mausrad zoomt die Zeitachse um den Zeiger, Ziehen mit der Maus verschiebt sie, der Knopf **Einpassen** zeigt wieder alles.
- Ein Klick auf einen Spaltenkopf der Tabelle sortiert sie; die Spalten lassen sich am Griff des Kopfes verbreitern.
- Ein Punkt zeigt Zeit und Wert als Tooltip.

### Was Sie ablesen können

| Frage                                                | Antwort                                                                                                                                       |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Erodiert die Architektur?                            | Die Spalte „Verlauf“: „besser“, „schlechter“ oder „gleich“ gegenüber vor 30 Tagen, oder vor 6 Monaten, wenn das Projekt jünger ist.           |
| Kommt ein Sprung von meinem Code?                    | Suchen Sie eine gestrichelte Linie am Sprung. Eine neue Programmversion oder geänderte Regeln können eine Kennzahl ohne Codeänderung bewegen. |
| Schrumpfen die bekannten Verstöße oder nur das Neue? | Schalten Sie „Bekannte getrennt zeigen“ ein.                                                                                                  |
| Welche Kennzahlen wurden nicht gemessen?             | Eine Lücke in der Linie und „–“ in der Tabelle.                                                                                               |

### Beispiel

Die neuen Schichtverstöße steigen in drei Wochen von 4 auf 12 und bleiben an einer gestrichelten Linie „Regeln geändert“ stehen. Dort wurde eine Regel verschärft, ein Teil des Anstiegs ist also ein strengeres Maß und kein neuer schlechter Code. Die Tabelle sagt „schlechter“ bei den Schichtverstößen und „besser“ bei den Zyklen; Sie schauen zuerst in die Schichten.

### Grenzen

- CodeSkimr liest keinen Git-Verlauf: Die Markierungen kommen aus der Programmversion und den Regeln, nicht aus Release-Tags.
- Kennzahlen gibt es nur für Scans nach dem Update; ein Projekt mit einem einzigen Scan zeigt einen Punkt.
- Ein Vollscan nach einem Programm-Update kann eine Kennzahl bewegen; die Markierung sagt es.
