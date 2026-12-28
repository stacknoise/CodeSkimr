# Stacktrace

Sie können einen Stacktrace aus einem Log, der Konsole oder einem fehlgeschlagenen Lauf einfügen, und CodeSkimr zeigt den Weg des Fehlers durch Ihren Code: welche Frames Code Ihres Projekts sind, wo jeder liegt und welche Zeile fehlgeschlagen ist. Es arbeitet mit dem, was der Scan gefunden hat. Es wird nichts gebaut und nichts ausgeführt.

CodeSkimr liest Stacktraces von .NET (C#) und von Java.

## Der Bildschirm „Stacktrace“

![Der Weg eines Fehlers durch die Frames eines Stacktrace, mit dem Code des Frames, der fehlgeschlagen ist](../../screenshots/trace/trace-petrol.png)

Der Bildschirm ordnet den Text einem Scan Ihres Projekts zu. Frames, die zu Ihrem Projekt gehören, werden ihren Symbolen zugeordnet und zeigen ihren Code; Frames des Frameworks oder von Bibliotheken bleiben in der Liste, ausgegraut. Der eingefügte Text ist fremde Eingabe: Er bleibt im Fenster, wird nicht gespeichert, nicht in die Adresse geschrieben und nicht protokolliert, und er ist vergessen, sobald Sie den Bildschirm verlassen oder ein anderes Projekt öffnen.

### So öffnen

Der Eintrag **Stacktrace** in der linken Leiste öffnet den Bildschirm für das aktive Projekt. Er braucht ein gescanntes Projekt; vor dem ersten Scan ist er ausgegraut.

### Aufbau

Zuerst sehen Sie die Eingabe: ein Feld für den Text, die Wahl der Sprache (CodeSkimr erkennt sie standardmäßig am Text) und die Wahl des Stands, des neuesten Scans oder eines gespeicherten Snapshots. Die Zeilennummern eines Stacktrace gehören zu dem Stand, der gebaut wurde; bei einem Fehler eines älteren Release wählen Sie also dieses Release.

Nach **Weg zeigen** hat das Ergebnis zwei Seiten. Links laufen die Frames vom Einstieg (oben) zur Fehlerstelle (unten), nummeriert, wie der Stacktrace sie zählt. Jeder Frame hat einen Zustand:

- **sicher**: Datei und Zeile des Frames liegen in einem Symbol des Scans.
- **wahrscheinlich**: Der Name passt, aber die Zeile liegt nicht im Symbol, oder der Frame ist eine Hilfsmethode, die der Compiler gebaut hat.
- **Auswahl**: Mehrere Überladungen tragen diesen Namen, und der Stacktrace nennt keine Parameter.
- **nicht gefunden**: Der Scan hat kein Symbol mit diesem Namen.
- **außerhalb**: Code eines Frameworks oder einer Bibliothek.

Der Frame, aus dem der Fehler in Ihrem Projekt kommt, ist zuerst gewählt. Rechts sehen Sie sein Symbol, den Code mit der markierten Fehlerzeile und darunter die Fakten zum Symbol: seine **Schicht**, wer es **aufruft**, wie viele **Tests** es erreichen und wann und von wem es **zuletzt geändert** wurde (die letzten beiden brauchen den Git-Verlauf des Projekts).

Der Schalter **Liste / Diagramm** wechselt die linke Seite. Das Diagramm sortiert dieselben Schritte nach Schicht in Spalten, in der Reihenfolge, in der der Weg sie trifft, eine Zeile je Schritt. Die Herkunft des Fehlers ist rot, Code außerhalb des Projekts grau.

![Derselbe Weg als Diagramm mit einer Spalte je Schicht](../../screenshots/trace/trace-diagram-petrol.png)

### Bedienung

- **Weg zeigen** liest den Text; **Leeren** leert das Feld. **Anderer Stacktrace** geht zurück zur Eingabe und behält den Text.
- Mit den Pfeiltasten wechseln Sie den Frame in der Liste. Ein Klick auf einen Frame in der Liste oder auf einen Schritt im Diagramm zeigt seinen Code.
- **Im Explorer öffnen** springt zum Symbol, an die Fehlerzeile.
- Der Name neben **Aufgerufen von** öffnet den Aufrufer im Explorer.
- Bei **Auswahl** werden die Überladungen aufgelistet, und **Dieses zeigen** zeigt den Code der gewählten. Verwendet der aufrufende Frame genau eine der Überladungen, nimmt CodeSkimr diese und sagt, warum; verwendet er keine oder mehrere, bleibt die Wahl bei Ihnen.
- Bei einer Zeile, die nicht im Symbol liegt, führt **Anderen Stand wählen** zurück zur Eingabe, wo Sie den Stand wählen, in dem der Fehler auftrat.
- An der Kommandozeile geht dasselbe mit `codeskimr trace`, mit dem Text aus einer Datei oder von der Standardeingabe.

### Was Sie ablesen können

| Frage                                          | Antwort                                                                                                             |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Woher kommt der Fehler in meinem Code?         | Der zuerst gewählte Frame, mit seinem Code und der markierten Fehlerzeile.                                          |
| Welche Schichten durchquert der Fehler?        | Das Diagramm: die Spalten vom Einstieg zur Fehlerstelle und die Zeile „Schichten“ darüber.                          |
| Wie sicher ist ein Frame?                      | Der Zustand: **sicher** nur, wo Datei und Zeile passen; alles andere sagt, was fehlt.                               |
| Wer ruft diesen Code auf, und ist er getestet? | Die Fakten unter dem Code: Aufrufer, die Zahl der Tests, die ihn erreichen, die letzte Änderung.                    |
| Stammt der Stacktrace aus einem anderen Stand? | Ein Frame, der **wahrscheinlich** ist, mit einer Zeile außerhalb des Symbols: Anderen Stand wählen und neu starten. |

### Beispiel

Eine Bestellung schlägt mit „Sequence contains no matching element“ fehl. Sie fügen den Text ein. Der Bildschirm öffnet auf `Shop.Domain.Order.Run`, Zeile 20 ist markiert, und die Fakten sagen, die Schicht ist Domain und die Methode wird von `Shop.Application.OrderService.Run` und zwei weiteren Stellen aufgerufen. Im Diagramm sehen Sie, dass der Fehler im Framework einstieg, Presentation und Application durchquerte und in Domain fehlschlug.

### Grenzen

- Gelesen werden nur Stacktraces von .NET (C#) und Java.
- Der Text darf bis zu 256 KiB, 4.000 Zeilen und 200 Frames haben; ein längerer Text wird abgeschnitten, und der Bildschirm sagt das.
- CodeSkimr öffnet nie eine Datei, die im Text steht. Der Code kommt aus dem Scan und aus Ihrem Projektordner.
- Ohne Datei und Zeile wird ein Frame nur über den Namen gefunden, und das ganze Symbol wird gezeigt, mit dem Hinweis „Zeile unbekannt“.
- Das Diagramm liest die Schicht der ersten 40 Frames vom Einstieg.
