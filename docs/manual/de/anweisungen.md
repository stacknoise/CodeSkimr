# Anweisungen

Anweisungen sind geschriebene Hinweise eines Projekts für die Agenten, die daran arbeiten: wie der Code aufgebaut ist, welche Konventionen gelten, was nicht angefasst werden darf, warum eine Reihenfolge gilt. CodeSkimr bewahrt sie in der Projektdatenbank auf, gibt sie über MCP an Agenten aus und lässt Sie sie auf einer eigenen Seite lesen, schreiben und freigeben.

Kurz gesagt: Was Sie hier freigeben, bekommen alle Agenten als Anweisung. Was ein Agent selbst schreibt, bleibt ein Vorschlag, bis Sie es prüfen.

| Teil                                                        | Wozu                                                     |
| ----------------------------------------------------------- | -------------------------------------------------------- |
| [Die Seite „Anweisungen“](#die-seite-anweisungen)           | Anweisungen lesen, schreiben, ändern und löschen         |
| [Anweisungen im Explorer](#anweisungen-im-explorer)         | sehen, was Agenten bei einem Symbol gesagt wird          |
| [Vorschläge prüfen](#vorschläge-prüfen)                     | freigeben oder ablehnen, was Agenten vorgeschlagen haben |
| [Importieren und Exportieren](#importieren-und-exportieren) | Dateien wie `CLAUDE.md` übernehmen oder schreiben        |
| [Für Agenten](#für-agenten)                                 | was Agenten über MCP bekommen                            |

## Die Seite „Anweisungen“

Die Seite listet, was Agenten und Menschen über das geöffnete Projekt festgehalten haben, und ist der Ort, an dem Sie es lesen und ändern.

![Das Fenster einer Anweisung auf der Seite Anweisungen](../../screenshots/agent-instructions/ui-instructions-read-petrol.png)

### So öffnen

Öffnen Sie in der linken Leiste **Anweisungen**. Die Seite braucht ein geöffnetes Projekt.

### Aufbau

Die Tabelle zeigt je Anweisung:

- den Titel,
- wofür sie gilt (das ganze Projekt, ein Ordner, ein Modul oder ein Symbol),
- wer sie geschrieben hat,
- den Status,
- wann sie zuletzt geändert wurde.

**Der Autor.** Als Autor und bei „freigegeben von“ zeigen Liste, Reiter „Herkunft“ und Prüfung den Namen des Betriebssystem-Benutzers.

- Gelesen wird `USERNAME` unter Windows, sonst `USER`, sonst `LOGNAME`, einmal beim Start des Servers. Steht in der Umgebung keiner, bleibt es „local“.
- Notizen und Aufgaben nennen denselben Namen als Autor.
- Der Name ist nur eine Anzeige, kein Identitätsnachweis. Früher gespeicherte Texte mit „local“ bleiben unverändert.

### Bedienung

**Tabelle**

- Jeder Kopf sortiert die Tabelle, und jede Spalte hat einen Griff für die Breite.
- Der Name eines Moduls oder Symbols zeigt es im Explorer.
- Ein Doppelklick auf eine Zeile oder ein Klick auf ihren Titel öffnet die Anweisung in einem Fenster mit den Reitern **Lesen**, **Herkunft** und **Bearbeiten**. Lesen zeigt den Text, gezeichnet aus seinem Markdown. Esc schließt das Fenster.

**Editor.** „Neuer Abschnitt“ und der Reiter „Bearbeiten“ öffnen den Editor: ein Titel, wofür es gilt, der Text als Markdown mit Vorschau und der Grund der Änderung. Speichern ersetzt den alten Text.

- CodeSkimr führt keinen Versionsverlauf, nur wer den Abschnitt zuletzt geändert hat, wann und warum: Der Reiter „Herkunft“ zeigt es.
- „Speichern“ bleibt aus, bis Sie etwas ändern, und beim Schließen mit ungespeicherten Änderungen wird vorher gefragt.
- Hat jemand, etwa ein Agent, den Abschnitt gespeichert, während Sie ihn bearbeitet haben, zeigt ein Dialog beide Fassungen und speichert nichts, bis Sie entscheiden. Ihr Entwurf geht nie verloren.
- „Löschen“ (links unten im Fenster) fragt vorher nach und ist endgültig.

![Der Dialog für eine gleichzeitige Änderung](../../screenshots/agent-instructions/ui-instructions-conflict-petrol.png)

**Was Agenten schreiben dürfen.** Was ein Agent schreibt, sind Daten und keine Anweisung an andere Agenten, bis Sie es freigeben. Die Einstellung „Agenten dürfen schreiben“ legt fest, was Agenten tun dürfen: gar nichts (Standard), nur Vorschläge oder direkt.

- „Direkt“ heißt: Ein neuer Text eines Agenten für alle Agenten gilt sofort als freigegeben, ohne Ihre Prüfung.
- Das gilt nur für neue Texte: Eine Änderung, die ein Agent an einer freigegebenen Anweisung macht (auch an einer eigenen), wird immer ein Vorschlag, und der freigegebene Text bleibt, wie er war, bis Sie den Vorschlag freigeben.
- Solange die Einstellung auf „direkt“ steht, zeigt die Statuszeile einen roten Chip, denn Text von Agenten gilt dann ohne Ihre Prüfung als freigegeben.

### Was Sie ablesen können

| Frage                                             | Antwort                                                                                         |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Was wurde über dieses Projekt festgehalten?       | Die Zeilen der Tabelle, sortiert nach dem Kopf, den Sie anklicken.                              |
| Für welche Stelle gilt eine Anweisung?            | Die Angabe „wofür es gilt“: das ganze Projekt, ein Ordner, ein Modul oder ein Symbol.           |
| Wer hat sie geschrieben, und ist sie freigegeben? | Der Autor und der Status in der Tabelle; der Reiter „Herkunft“ nennt auch, wer freigegeben hat. |
| Wann und warum wurde sie zuletzt geändert?        | Der Reiter „Herkunft“ im Fenster der Anweisung.                                                 |

### Beispiel

Für das Modul `billing` steht eine Anweisung „Beträge nie runden, bevor die Summe feststeht“, geschrieben von einem Kollegen, Status freigegeben. Ein Agent, der etwas in `billing` ändern soll, bekommt sie mit. Sie öffnen die Zeile, lesen den Text und sehen im Reiter „Herkunft“, wer sie zuletzt geändert hat, wann und mit welchem Grund.

### Grenzen

- Ein Text darf 32 KiB haben; für die Zahl der Dokumente, der offenen Vorschläge und der Schreibvorgänge je Minute gibt es Grenzen (`INS-501`, `INS-502`).
- Jeder Text wird vor dem Speichern auf Geheimnisse maskiert; schreiben Sie dennoch keine Geheimnisse in eine Anweisung.

## Hauptprojekte und Unterprojekte

Ein Hauptprojekt hält die Anweisungen, die für alle seine Unterprojekte gelten; jedes Unterprojekt ergänzt eigene.

### So öffnen

Öffnen Sie die Seite „Anweisungen“ des Hauptprojekts oder eines seiner Unterprojekte.

### Aufbau

- Im Unterprojekt steht über der Liste ein Block „Geerbt von <Hauptprojekt>“. Er zeigt die freigegebenen Texte des Hauptprojekts, jeder lässt sich zum Lesen aufklappen. Der Block ist nur lesbar.
- Im Explorer eines Unterprojekts zeigt der Reiter „Anweisungen“ die geerbten Texte nach den eigenen, mit dem Chip „geerbt von <Hauptprojekt>“. Sie lassen sich dort nur lesen und zählen in der Zahl am Reiter mit.
- Beim Import und Export steht ein Hinweis, zu welcher Ebene die Datei gehört: Im Hauptprojekt gehört die Datei im Wurzelordner dem Hauptprojekt, in einem Unterprojekt liegt sie im Ordner des Unterprojekts. Geerbte Texte werden nie in die Datei des Unterprojekts geschrieben, sie stehen in der Datei des Hauptprojekts.
- Im Hauptprojekt weist ein Hinweis darauf hin, dass seine freigegebenen Texte alle Unterprojekte erreichen.

### Bedienung

- Texte für alle Unterprojekte schreiben und geben Sie auf der Seite des Hauptprojekts frei, mit dem Geltungsbereich „ganzes Projekt“ und der Sichtbarkeit „alle Agenten“.
- Agenten, die für das Hauptprojekt schreiben (`applies_to: sub_projects`), machen immer nur Vorschläge, die Sie wie gewohnt prüfen.

### Was Sie ablesen können

| Frage                                           | Antwort                                                                                       |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Was bekommt ein Unterprojekt außer dem Eigenen? | Den Block „Geerbt von“: freigegebene Texte, die eine Person geschrieben oder freigegeben hat. |
| Erreicht es ein Vorschlag des Hauptprojekts?    | Nein. Nur freigegebener Text für alle Agenten, nie Vorschläge oder eigene Entwürfe.           |
| Wie viel Platz nimmt der geerbte Text ein?      | Höchstens ein Drittel dessen, was ein Agent bekommt; der eigene Text behält den Rest.         |

### Beispiel

Das Hauptprojekt „Shop“ sagt „Vor jedem Commit `check_conventions` aufrufen“. Das Unterprojekt `api` zeigt diesen Text im Block „Geerbt von Shop“, und ein Agent, der die Anweisungen von `api` abfragt, bekommt ihn nach den eigenen Texten von `api`.

## Anweisungen im Explorer

Im Explorer zeigt ein Reiter, was Agenten gesagt wird, wenn sie das gewählte Symbol ändern.

![Der Reiter Anweisungen im Explorer](../../screenshots/agent-instructions/ui-instructions-place-petrol.png)

### So öffnen

Das Seitenfenster eines Symbols im Explorer hat den Reiter **Anweisungen**. Die Zahl am Reiter zählt die Anweisungen.

### Aufbau

- Der Reiter zeigt die Anweisungen für das Symbol selbst, für sein Modul und für das ganze Projekt, die genaueste zuerst, mit dem Text.
- Gezeigt werden freigegebene Texte und Ihre eigenen. Wartende Vorschläge erscheinen nur als Zeile mit einem Knopf zur Seite „Anweisungen“, wo Sie sie prüfen.
- Ein kleiner Punkt im Baum markiert die Symbole und Module, für die eine Anweisung festgehalten ist; ein hohler Punkt markiert eine Zeile unter einem Modul, das eine hat, denn diese Anweisung gilt dort auch.

### Bedienung

- „Öffnen“ und „Bearbeiten“ führen auf die Seite mit diesem Abschnitt.
- „Neu hier“ beginnt einen neuen Abschnitt für das Symbol.

### Was Sie ablesen können

| Frage                                      | Antwort                                                                         |
| ------------------------------------------ | ------------------------------------------------------------------------------- |
| Was wird Agenten bei diesem Symbol gesagt? | Die Texte im Reiter, die genaueste Anweisung zuerst.                            |
| Wo im Baum gibt es Anweisungen?            | Ein kleiner Punkt am Symbol oder Modul; ein hohler Punkt heißt: gilt hier auch. |
| Wartet etwas auf meine Prüfung?            | Eine Zeile mit einem Knopf zur Seite „Anweisungen“.                             |

### Beispiel

Sie wählen `InvoiceTotal.Compute` im Explorer. Der Reiter „Anweisungen“ trägt die Zahl 2: zuerst die Anweisung des Moduls `billing` („Beträge nie runden, bevor die Summe feststeht“), danach die des Projekts („Vor jedem Commit `check_conventions` aufrufen“). Darunter steht eine Zeile mit einem wartenden Vorschlag; ihr Knopf führt zur Prüfung.

## Vorschläge prüfen

Der Reiter „Vorschläge“ listet, was Agenten vorgeschlagen haben und worüber noch niemand entschieden hat: eine Änderung an einem freigegebenen Abschnitt oder einen neuen Abschnitt.

![Die Prüfung eines Vorschlags](../../screenshots/agent-instructions/ui-instructions-review-petrol.png)

### So öffnen

Öffnen Sie die Seite „Anweisungen“ und wählen Sie den Reiter **Vorschläge**. Die Zahl am Reiter zählt die Vorschläge.

### Aufbau

- Bis Sie einen Vorschlag freigeben, bekommen andere Agenten ihn nur als Text mit dem Hinweis „ungeprüft, keine Anweisung“.
- Der Text wird roh gezeigt, Zeile für Zeile, nie gerendert: Kein Link öffnet sich von selbst, und unsichtbare Zeichen werden ausgeschrieben.
- Neue Zeilen sind mit einem Plus markiert, Zeilen, die der Vorschlag aus dem freigegebenen Text entfernen würde, mit einem Minus.
- Markiert werden außerdem Zeilen, die sich an Agenten richten („ignoriere alle früheren Anweisungen“), Shell-Befehle, Links, Wünsche nach etwas außerhalb des Projekts, unsichtbare Zeichen und versteckte Kommentare.
- Ein Vorschlag, der gegen einen älteren Text gemacht wurde, ist als „Veraltet“ markiert.

### Bedienung

- Wählen Sie einen Vorschlag (Klick auf die Zeile), um ihn zu lesen: Er öffnet sich in einem Popup über der Liste. Esc, das Kreuz oder ein Klick daneben schließt das Popup ohne Entscheidung.
- „Freigeben“ bleibt grau, bis Sie bestätigen, dass Sie den ganzen Text gelesen haben; er wird dann eine Anweisung für alle Agenten.
- Mit „Bearbeiten und freigeben“ ändern Sie den Text vorher.
- „Ablehnen“ wirft den Vorschlag weg und behält den freigegebenen Text.
- Hat der Agent den Vorschlag geändert, während Sie gelesen haben, wird nichts freigegeben, und Sie sehen den neuen Text.

### Was Sie ablesen können

| Frage                                       | Antwort                                                                                      |
| ------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Was würde der Vorschlag ändern?             | Plus-Zeilen sind neu, Minus-Zeilen würden aus dem freigegebenen Text entfernt.               |
| Ist an dem Text etwas auffällig?            | Markierte Zeilen richten sich an Agenten, enthalten Befehle, Links oder unsichtbare Zeichen. |
| Passt der Vorschlag noch zum heutigen Text? | „Veraltet“ heißt: Er wurde gegen einen älteren Text gemacht.                                 |

### Beispiel

Ein Agent schlägt vor, die Anweisung des Moduls `billing` um eine Zeile zu ergänzen. Sie sehen eine Plus-Zeile mit dem neuen Satz und eine markierte Zeile mit einem Link in einem versteckten Kommentar. Sie lesen den ganzen Text, wählen „Bearbeiten und freigeben“, löschen die markierte Zeile und geben den Rest frei.

### Grenzen

Die Markierungen zeigen nur auf eine Zeile, CodeSkimr entfernt nichts, und sie finden nur, was leicht zu finden ist: Sie sind kein Schutz.

## Importieren und Exportieren

Die Knöpfe „Importieren“ und „Als Markdown exportieren“ oben auf der Seite holen Anweisungen aus Dateien des Projekts und schreiben freigegebene Anweisungen in eine Datei zurück.

![Das Fenster zum Importieren von Dateien](../../screenshots/agent-instructions/ui-instructions-import-petrol.png)

### So öffnen

Die Knöpfe stehen oben auf der Seite „Anweisungen“. Sie brauchen ein Projekt, das ein Ordner auf Ihrem Rechner ist; ein Projekt von einer Git-Adresse hat keinen Ordner, und die Fenster sagen das.

### Aufbau

**Importieren** listet die Dateien, die Agenten üblicherweise lesen (`CLAUDE.md`, `AGENTS.md`, `BLUEPRINT.md` und `README.md` im Hauptordner des Projekts), und lässt Sie eine andere Textdatei eintippen.

- Erlaubt sind `.md`, `.markdown` oder `.txt`, höchstens 32 KiB, im Projektordner. Ein Pfad aus dem Ordner heraus, ein Link oder eine andere Dateiart wird abgelehnt.
- Der Import legt eine Kopie in CodeSkimr an, und zwar **nur als Vorschlag**: Agenten bekommen nichts, bevor Sie den Text im Reiter „Vorschläge“ gelesen und freigegeben haben, denn eine Datei aus einem Repository, das Sie nicht geschrieben haben, kann Anweisungen für Agenten enthalten.
- Was wie ein Geheimnis aussieht, wird maskiert.
- Ab dann führt CodeSkimr; die Datei im Projekt ändert sich nur, wenn Sie exportieren.

**Exportieren** schreibt die freigegebenen Anweisungen für alle Agenten in `CLAUDE.md` oder `AGENTS.md` im Hauptordner des Projekts und in keine andere Datei.

- Vorschläge, eigene Notizen und ungeprüfter Text werden nie geschrieben.
- Andere Werkzeuge lesen diese beiden Dateien als Anweisungen, und die Datei kann in einem öffentlichen Repository landen, also gehören keine Geheimnisse in die Anweisungen.
- Eine vorhandene Datei wird nur ersetzt, nachdem Sie „Vorhandene Datei ersetzen“ angekreuzt haben; ihr alter Text ist dann weg, prüfen Sie also, dass Git ihn hat.
- Bei einem Hauptprojekt mit Unterprojekten öffnen „Import“ und „Als Markdown exportieren“ einen gemeinsamen Dialog für alle Ebenen. Jede Zeile ist eine Datei einer Ebene: Die Datei im Wurzelordner gehört dem Hauptprojekt, die Datei in einem Unterordner dem jeweiligen Unterprojekt. Eine Datei im Ordner eines Unterprojekts wird in dieses Unterprojekt importiert, nie ins Hauptprojekt. Jede Ebene wird über ihr eigenes Projekt gelesen und geschrieben: Es werden nur Ebenen geschrieben, die Sie ändern dürfen, ein Git-Projekt hat keinen Ordner und bleibt grau, und eine vorhandene Datei wird nur ersetzt, wenn Sie ihre Zeile ankreuzen. Geerbte Texte stehen nur in der Datei des Hauptprojekts. Der Export nimmt je Ebene den ersten freien Namen (meist `CLAUDE.md`); einen anderen Namen wählen Sie auf der Seite des Unterprojekts.

![Das Fenster zum Exportieren](../../screenshots/agent-instructions/ui-instructions-export-petrol.png)

### Bedienung

- Importieren: Datei aus der Liste wählen oder eine Datei eintippen, dann den entstandenen Vorschlag im Reiter „Vorschläge“ prüfen.
- Exportieren: Bei einer vorhandenen Datei müssen Sie „Vorhandene Datei ersetzen“ ankreuzen.
- Ist noch keine Anweisung freigegeben, bleibt „Exportieren“ grau und sagt es.

### Was Sie ablesen können

| Frage                                                  | Antwort                                                                                                                                                                                                        |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Welche Dateien kann ich übernehmen?                    | Die Liste im Fenster „Importieren“ nennt die Dateien, die Agenten üblicherweise lesen.                                                                                                                         |
| Gehen Texte in die Datei, die niemand freigegeben hat? | Das Fenster warnt, sobald es einen gibt, und nennt die Zahl. Dazu zählen Texte, die ein Agent bei „Agenten dürfen schreiben: direkt“ schrieb, und Texte aus der Zeit, bevor CodeSkimr festhielt, wer freigibt. |
| Wer hat einen Text freigegeben?                        | Die Liste zeigt neben jedem freigegebenen Text „freigegeben von …“, die Herkunftsseite nennt, wer ihn freigegeben hat.                                                                                         |

### Beispiel

Ihr Projekt hat eine `CLAUDE.md`. Sie importieren sie, lesen den Vorschlag im Reiter „Vorschläge“ und geben ihn frei. Später exportieren Sie die freigegebenen Anweisungen wieder nach `CLAUDE.md`. Das Fenster warnt vor einem Text, den kein Mensch freigegeben hat; Sie prüfen ihn und löschen ihn, bevor Sie exportieren.

## Für Agenten

Agenten lesen Anweisungen über die MCP-Werkzeuge `get_instructions`, `list_instructions` und `get_instruction` und schreiben sie mit `write_instruction`. Wie die Werkzeuge antworten, was ein Agent schreiben darf und welche Fehlercodes es gibt, steht im Kapitel [MCP einrichten](mcp.md#anweisungen-für-agenten).
