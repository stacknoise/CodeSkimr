# Hintergrundprozesse

Manche Arbeit dauert: ein Scan, die Prüfung der Stufe 2, das Laden der Statistik, ein Export, die Prüfung der Regeln, das Löschen alter Snapshots nach einem Scan, die Anfrage an einen KI-Anbieter, der ein Symbol erklärt. Das Panel **Hintergrundprozesse** zeigt alles an einer Stelle, egal wer es gestartet hat: der Browser, die Konsole (`codeskimr scan`), deren Watch-Modus oder ein Agent über MCP.

## Das Panel

Das Panel zeigt, was gerade läuft oder wartet und was beendet ist, und lässt Sie Prozesse abbrechen und erneut starten.

![Das Panel mit zwei laufenden Prozessen](../../screenshots/background-jobs/running-petrol.png)

### So öffnen

Klicken Sie in der Kopfzeile auf den Knopf mit dem drehenden Symbol oder in der Statuszeile auf die Meldung zu den Hintergrundprozessen.

- Der Knopf mit dem drehenden Symbol sitzt in der Kopfzeile, links von der Glocke. Seine Zahl sagt, wie viele Prozesse laufen oder warten.
- Ist einer fehlgeschlagen und Sie haben noch nicht hingesehen, wird die Zahl rot (ein rotes `!`, wenn sonst nichts läuft).
- Die Statuszeile sagt dasselbe („2 Hintergrundprozesse laufen“) und öffnet das Panel per Klick.
- `Esc`, der Knopf „Schließen“ oder ein Klick auf den abgedunkelten Bereich schließen es. Panel und Meldungen schließen sich gegenseitig: Wer das eine öffnet, schließt das andere.

### Aufbau

Drei Reiter:

- **Laufend** enthält, was gerade arbeitet. Jede Zeile zeigt die Art der Arbeit, den Zustand, das Projekt, die aktuelle Stufe, einen Balken (ein wandernder Streifen, solange die Gesamtmenge noch nicht bekannt ist), wie lange es läuft und wie weit es ist.
- **Wartend** enthält die Scans und Läufe der Stufe 2, die in der Warteschlange auf ihren Platz warten: weil das Projekt gerade gescannt wird (auch in der Konsole), weil schon so viele Scans wie erlaubt laufen oder weil schon `level2.max_parallel_runs` Läufe der Stufe 2 arbeiten. Sie laufen nacheinander in der Reihenfolge, in der sie gestartet wurden, und starten von selbst, sobald sie an der Reihe sind. „Abbrechen“ nimmt einen wartenden Scan aus der Schlange.
- **Beendet** enthält, was fertig ist: abgeschlossen, übersprungen, fehlgeschlagen, abgebrochen oder verloren (ein Programm, das sang- und klanglos beendet wurde). Bei einem Fehler steht der Fehlercode in der Zeile; siehe [Fehlercodes](fehler.md).

![Der Reiter „Beendet“](../../screenshots/background-jobs/ended-petrol.png)

- „Übersprungen“ erscheint bei der Prüfung der Stufe 2, wenn sie nicht gestartet wurde, zum Beispiel wegen der Pause nach dem letzten Lauf; die Zeile nennt den Grund. Ist Stufe 2 für ein Projekt nicht aktiv (aus oder nicht bestätigt), erscheint gar keine Zeile.
- Das Löschen alter Snapshots läuft nach einem Scan im Hintergrund und hält die Projektdatei beschäftigt; andere Schreibvorgänge auf das Projekt können in dieser Zeit mit dem Fehler `STO-302` abgewiesen werden und lassen sich danach wiederholen.
- Den Verlauf der Scans eines Projekts (was gescannt wurde, mit welchem Ergebnis) finden Sie weiterhin im Reiter „Scan“ des Projekts.

### Bedienung

**Abbrechen.** „Abbrechen“ bittet einen Prozess aufzuhören. Er endet am nächsten sicheren Punkt; was schon gespeichert ist, bleibt unberührt.

- Der Knopf ist immer da. Er ist ausgegraut, und der Tooltip nennt den Grund, wenn der Prozess von hier aus nicht gestoppt werden kann: ein Scan, den ein Agent über MCP gestartet hat, oder ein Prozess, der schon stoppt.
- Die Prüfung der Regeln lässt sich nicht abbrechen, sie hat keine Stelle, an der sie einen Stopp prüfen könnte; sie zeigt einen wandernden Streifen, bis sie fertig ist.
- Eine abgebrochene Statistik-Abfrage oder ein abgebrochener Export liefert kein Ergebnis; das Programm, das gefragt hat, sieht den stillen Code `JOB-102`, der kein Fehler ist.

**Erneut.** Ein Prozess, der ohne Ergebnis endete (fehlgeschlagen, abgebrochen oder verloren), hat den Knopf **Erneut**.

- Ein Scan startet noch einmal (ein vollständiger Scan bleibt ein vollständiger Scan).
- Die Prüfung einer Sprache läuft für diese Sprache noch einmal, ein Export wird erneut erstellt.
- Bei der Statistik oder der Prüfung der Regeln öffnet sich die jeweilige Seite („Statistik“ oder „Regeln“) des Projekts.
- Solange dieselbe Arbeit schon läuft, ist der Knopf ausgegraut.

**Liste leeren.** „Liste leeren“ im Reiter Beendet blendet die geschlossenen Prozesse aus; die letzten 20 bleiben stehen. Was läuft, bleibt unberührt, und der Verlauf der Scans wird nicht gelöscht.

### Was Sie ablesen können

| Frage                                       | Antwort                                                                                                            |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Was läuft gerade, und wer hat es gestartet? | Der Reiter „Laufend“; die Zahl am Knopf in der Kopfzeile zählt die laufenden und wartenden Prozesse.               |
| Wie weit ist ein Prozess?                   | Der Balken und die Angabe, wie weit er ist; ein wandernder Streifen heißt: Die Gesamtmenge ist noch nicht bekannt. |
| Ist etwas fehlgeschlagen?                   | Eine rote Zahl am Knopf; im Reiter „Beendet“ steht der Fehlercode in der Zeile.                                    |
| Warum wurde etwas übersprungen?             | Die Zeile nennt den Grund, zum Beispiel die Pause nach dem letzten Lauf der Stufe 2.                               |

### Beispiel

Sie starten einen Scan und öffnen währenddessen die Statistik. Das Panel zeigt zwei Zeilen unter „Laufend“: den Scan mit Balken und die Statistik, die noch wartet. Sie merken, dass Sie den falschen Ordner gewählt haben, und wählen bei dem Scan „Abbrechen“. Er endet am nächsten sicheren Punkt und steht danach unter „Beendet“ als abgebrochen; mit **Erneut** starten Sie ihn später noch einmal.
