# Notizen, Aufgaben und kritische Markierungen

An einem Symbol (einem Typ oder einem Member) können drei Arten von **Anmerkungen** hängen. Sie liegen auf Ihrem Rechner neben dem Projekt und überstehen einen Scan: Gibt es das Symbol noch, bleiben seine Anmerkungen daran.

| Art                      | Wofür                                                                                                                                     |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| **Kritische Markierung** | „dieses Symbol ist systemkritisch“; eine Änderung daran löst nach dem nächsten Scan eine Meldung aus                                      |
| **Notiz**                | eine Bemerkung in einfachem Text                                                                                                          |
| **Aufgabe**              | Arbeit an einem Symbol verfolgen: Titel, optionaler Text, Status (offen, in Arbeit, erledigt), Fälligkeit und Zuständige oder Zuständiger |

Notizen werden als einfacher Text gespeichert. Schreiben Sie keine Passwörter oder Schlüssel hinein.

Kurz gesagt: Mit Anmerkungen merken Sie sich, was am Code wichtig ist, und CodeSkimr sagt Ihnen Bescheid, wenn sich das ändert.

## Im Explorer

Im Explorer markieren, kommentieren und planen Sie am gewählten Symbol: kritisch markieren, Notizen schreiben, Aufgaben anlegen.

![Das Seitenfenster mit den Notizen und Aufgaben eines Symbols](../../screenshots/visual/annotations-petrol.png)

### So öffnen

Wählen Sie im Explorer einen Typ oder ein Member. Das Seitenfeld hat die Reiter **Info**, **Kritisch**, **Notizen**, **Aufgaben** und **Anweisungen** (mit den Pfeiltasten wechseln).

### Aufbau

- Kritische Symbole haben in der Member-Tabelle einen Streifen und die Beschriftung „Kritisch“, im Baum ein Schild (eine zugeklappte Schicht, ein zugeklappter Ordner, Typ oder eine Gruppe zeigt, wie viele kritische Symbole darunter liegen) und in den Details Schild und Beschriftung. Kritisch wird nie nur über die Farbe gezeigt.
- Der Schalter „Anmerkungen einblenden“ setzt die Texte von Notizen und Aufgaben unter die Zeilen.
- Die [Abhängigkeitskarte](abhaengigkeitskarte.md) hat die Schalter „Kritische hervorheben“ und „nur Kritische und ihre Nachbarn“.

### Bedienung

Drei Tasten wirken auf die Auswahl und sind auch Einträge der Schnellsuche (`Strg+K`):

- `K` markiert die Auswahl als kritisch oder nimmt die Markierung weg (mit einer optionalen Begründung).
- `N` legt eine Notiz an.
- `T` legt eine Aufgabe an.

### Was Sie ablesen können

| Frage                                                              | Antwort                                                                                                             |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- |
| Welche Symbole sind kritisch?                                      | Ein Streifen und die Beschriftung „Kritisch“ in der Member-Tabelle, ein Schild im Baum und in den Details.          |
| Wie viele kritische Symbole liegen unter einer zugeklappten Zeile? | Die Zahl an der Zeile im Baum.                                                                                      |
| Was steht zu einem Symbol?                                         | Die Reiter **Notizen** und **Aufgaben** des Seitenfelds; „Anmerkungen einblenden“ zeigt die Texte unter den Zeilen. |
| Welche Aufgaben hat eine KI geschrieben?                           | Der Hinweis „Aus KI Codereview“ an der Aufgabe; ihre Worte stehen als reiner Text da, niemand hat sie bestätigt.    |

### Beispiel

Die Methode `PriceCalculator.Total` rechnet die Rechnungssumme aus. Sie wählen sie im Explorer und markieren sie mit `K` als kritisch, Begründung „Rechnungssumme, Steuerlogik“. In der Member-Tabelle trägt sie jetzt einen Streifen und die Beschriftung „Kritisch“. Mit `T` legen Sie die Aufgabe „Rundung prüfen“ an.

## Meldungen über Änderungen

Nach einem Scan vergleicht CodeSkimr jedes kritische Symbol mit seinem zuletzt bestätigten Zustand und meldet, was sich geändert hat.

![Die Schublade mit den Meldungen](../../screenshots/visual/alerts-petrol.png)

### So öffnen

Die Glocke in der oberen Leiste zeigt, wie viele Meldungen offen sind; ein Klick öffnet die Schublade mit den Meldungen.

### Aufbau

Es gibt drei Arten:

- **Geändert:** Inhalt, Signatur, Komplexität oder Zeilenzahl haben sich geändert.
- **Entfernt:** Das Symbol gibt es nicht mehr; die Meldung sagt, wie viele Stellen noch darauf verweisen.
- **Verwaist:** Das Ziel wurde nicht gefunden; die Meldung nennt das nächstliegende Symbol.

Die Schublade hat die Reiter Offen, Geändert, Entfernt (verwaiste Ziele stehen hier) und Erledigt.

### Bedienung

- Der Titel einer Meldung ist der Symbolname, der Pfad steht grau darunter. Ein Klick auf den Symbolnamen springt zum Symbol im Explorer.
- Das Kreuz entfernt eine Meldung, „Alle offenen Meldungen entfernen“ entfernt nach einer Rückfrage alle eines Reiters.
- Bei einer verwaisten Meldung verschiebt „Neu zuordnen“ die Anmerkung zum nächstliegenden Symbol, „Markierung entfernen“ nimmt die Markierung weg.
- Unter „Offen“ steht für jeden Vorschlag eines Agenten für eine Anweisung, der noch auf Ihre Entscheidung wartet, eine eigene Zeile mit dem Titel (als reiner Text, gekürzt), nie mit dem Text des Vorschlags. „Prüfen“ öffnet die Seite „Anweisungen“ mit genau diesem Vorschlag. Die Glocke zählt diese Zeilen mit; sie aktualisieren sich alle paar Sekunden von selbst und verschwinden nach Freigabe oder Ablehnung.
- Warten in einem anderen Projekt Vorschläge, steht dafür unter „Offen“ eine Zeile mit dem Namen des Projekts und der Zahl (nie mit einem Titel oder Text). „Öffnen“ wechselt in dieses Projekt auf die Vorschläge. Die Glocke zählt sie mit.
- Wenn Sie einen solchen Vorschlag freigeben oder ablehnen, erscheint er im Reiter „Erledigt“ mit dem Ergebnis und der Zeit. Diese Liste wird in diesem Browser gemerkt (die letzten 50 je Projekt), nicht auf dem Server.
- Über den Reitern hat die Schublade einen Abschnitt **KI Codereview**, sobald ein KI-Codereview eines Symbols läuft, fertig ist, fehlschlug oder abgebrochen wurde. Ein laufender Review hat „Abbrechen“. Ein fertiger nennt die Zahl seiner Befunde und hat „Ansehen“: das springt zum Symbol und öffnet sein Ergebnis. Ein fehlgeschlagener zeigt seinen Code mit „Details kopieren“. Ein Kreuz schließt einen beendeten Eintrag. Die Glocke zählt diese Einträge mit. Sie sind weg, wenn Sie das Programm schließen, wie das Ergebnis selbst. Ein Review, der fertig wird, während Sie den Reiter seines Symbols ansehen, bekommt keinen Eintrag.
- `Esc` schließt die Schublade.

### Was Sie ablesen können

| Frage                                         | Antwort                                                               |
| --------------------------------------------- | --------------------------------------------------------------------- |
| Wie viele Meldungen sind offen?               | Die Zahl an der Glocke.                                               |
| Was ist mit einem kritischen Symbol passiert? | Die Art der Meldung: geändert, entfernt oder verwaist.                |
| Wer hängt noch an einem entfernten Symbol?    | Die Meldung „Entfernt“ sagt, wie viele Stellen noch darauf verweisen. |
| Wohin ist ein Symbol gewandert?               | Die Meldung „Verwaist“ nennt das nächstliegende Symbol.               |

### Beispiel

Zwei Wochen später ändert ein Kollege die Rundung in `PriceCalculator.Total`, und Sie scannen neu. Die Glocke zeigt eine Meldung „Geändert“. Ein Klick springt zur Methode, und Sie sehen, was sich geändert hat.

## Das Brett

Das Brett zeigt alle Aufgaben des Projekts, je Status eine Spalte.

![Das Brett mit den Aufgaben](../../screenshots/visual/board-petrol.png)

### So öffnen

Öffnen Sie den Bildschirm **Anmerkungen**.

### Aufbau

- Je Status eine Spalte; eine zweite Ansicht listet die Notizen, eine dritte die kritisch markierten Symbole mit ihrer Begründung.
- Die Filter sind „Meine“, „Nur kritische“ und „Fällig“.
- „Meine“ zeigt die Aufgaben, die Ihrem Namen zugewiesen sind, dem Namen des Benutzers am Rechner, der auch als Autor bei dem steht, was Sie schreiben.

### Bedienung

- Eine Aufgabe wechselt die Spalte über die Statusliste ihrer Karte.
- Die Filter schränken die Karten ein.
- Eine Karte zeigt nur den Namen des Symbols; der ganze Pfad steht als Tooltip. Ein Klick auf den Namen zeigt das Symbol im Explorer.
- Unter dem Namen steht der Text der Aufgabe oder Notiz, immer ganz.
- Das Papierkorb-Symbol rechts oben in der Karte löscht sie, nach einer Rückfrage.

### Was Sie ablesen können

| Frage                                        | Antwort                     |
| -------------------------------------------- | --------------------------- |
| Was ist offen?                               | Die Spalte „offen“.         |
| Was ist mir zugewiesen?                      | Der Filter „Meine“.         |
| Was ist fällig?                              | Der Filter „Fällig“.        |
| Welche Aufgaben betreffen kritische Symbole? | Der Filter „Nur kritische“. |
| Welche Symbole sind kritisch markiert?       | Die Ansicht „Kritisch“.     |

### Beispiel

Die Aufgabe „Rundung prüfen“ aus dem Explorer finden Sie im Brett in der Spalte „offen“. Mit dem Filter „Meine“ sehen Sie nur die, die Ihnen zugewiesen sind.

## Auf der Kommandozeile

Alle Befehle nehmen das Projekt als Id oder als Ordner bzw. Git-Adresse, aus der es gescannt wurde. `--json` gibt die Antwort als JSON aus; ohne gibt es eine Zeile je Eintrag. Listen sind seitenweise: `--limit` und `--offset`, und der Text sagt, wie es weitergeht.

```
codeskimr annotations list <Projekt> [--kind critical|note|task] [--status open|in_progress|done] [--symbol <Name> --symbol-kind <Art> [--param <Typ>]...] [--limit N] [--offset N] [--json]
codeskimr annotations add <Projekt> --kind critical|note|task --symbol <Name> --symbol-kind <Art> [--param <Typ>]... [--title <Titel>] [--text <Text>] [--status <Status>] [--due <Sekunden>] [--assignee <Name>] [--json]
codeskimr annotations update <Projekt> <Id> [--symbol <Name> --symbol-kind <Art>] [--title ...] [--text ...] [--status ...] [--due ...] [--assignee ...] [--clear-text] [--clear-due] [--clear-assignee] [--json]
codeskimr annotations remove <Projekt> <Id> [--json]
codeskimr alerts list <Projekt> [--state open|dismissed] [--kind changed|removed|orphaned]... [--limit N] [--offset N] [--json]
codeskimr alerts dismiss <Projekt> <Id> [--json]
codeskimr alerts dismiss-all <Projekt> [--kind changed|removed|orphaned]... --yes [--json]
```

- `--symbol` ist der qualifizierte Name, `--symbol-kind` seine Art (`class`, `method`, `namespace` und so weiter). Bei Überladungen wiederholen Sie `--param` je Parametertyp.
- `--title` gehört zu Aufgaben. `--due` ist ein Zeitpunkt in Sekunden seit dem Unix-Beginn (1.1.1970).
- `alerts list` zeigt die offenen Meldungen, außer Sie fragen mit `--state dismissed` nach den entfernten. `alerts dismiss-all` tut ohne `--yes` nichts.
- Exit-Code `0`, oder `1` mit dem Fehlercode auf der Standardfehlerausgabe ([Fehlercodes](fehler.md)).

Beispiel:

```
codeskimr annotations add . --kind task --symbol Shop.Orders.OrderService.Place --symbol-kind method --title "Rundung prüfen" --assignee anna
codeskimr alerts list . --kind changed
```

## Für Code-Agenten

Die MCP-Werkzeuge `list_annotations` und `get_alerts` lesen dieselben Daten ([MCP einrichten](mcp.md)). Agenten können Anmerkungen und Meldungen lesen, aber nicht ändern oder entfernen.

## Wenn ein Projekt entfernt wird

Mit dem Projekt werden auch seine Anmerkungen und Meldungen gelöscht ([Projekte und Scan](projekte-und-scan.md)). Der [HTML-Export](export.md) enthält sie nicht.
