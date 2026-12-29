# Projekte und Scan

Ein **Projekt** ist eine Quelle, die CodeSkimr kennt: ein Ordner auf Ihrem Rechner oder ein Git-Repository. Ein **Scan** liest die Quelle und speichert das Ergebnis als **Snapshot**. Durchsehen, Suche, Verwendungen und MCP antworten immer aus dem neuesten Snapshot. CodeSkimr behält alle Snapshots, bis Sie sie löschen; wer es begrenzen will, stellt eine Zahl ein (dann behält CodeSkimr die letzten N Snapshots je Projekt).

## Ein Beispiel von Anfang bis Ende

Sie haben einen Ordner `D:\Projekte\shop` mit C#-Code und möchten ihn verstehen.

1. Drücken Sie `N`, fügen Sie Ihren Ordner ein und wählen „Hinzufügen & scannen“. Der Anzeigename ist schon ausgefüllt (`shop`).
2. Im Reiter „Scan“ sehen Sie die Schritte und die Sprachen. Nach dem Scan steht in der Übersicht, wie viele Typen, Zeilen und Dateien es gibt und mit welcher Genauigkeit die Sprachen gelesen wurden.
3. Fehlen Dateien? Der Reiter „Scan“ nennt, was der Scan übersprungen hat und warum, zum Beispiel ein Ordner `bin` oder eine zu große Datei.
4. Nach Änderungen im Code öffnet `R` den Reiter „Scan“, und dort scannen Sie mit „Neu scannen“ neu. Der zweite Scan liest nur, was sich geändert hat, und ist deshalb viel schneller.
5. Dasselbe auf der Konsole: `codeskimr scan D:\Projekte\shop --name "Mein Shop"`.

Die folgenden Abschnitte erklären jeden Teil im Einzelnen.

## Im Browser

![Das Fenster „Neues Projekt“](../../screenshots/new-project-popup/new-project-petrol.png)

Der erste Bildschirm hat zwei Teile:

- **Links** die Liste Ihrer Projekte: Zustandspunkt, Name, Hauptsprache und letzter Scan, ein dünner Balken, solange ein Scan läuft, und ein Filterfeld.
- **Rechts** die Seite des gewählten Projekts mit sechs Reitern.

| Reiter                       | Zeigt                                                                                                                                              |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Übersicht**                | Typen, Zeilen und Dateien, die Sprachen mit ihrer Genauigkeit in Worten, den letzten Scan, die Werkzeuge und die Datenbankdatei mit Pfad und Größe |
| **Scan**                     | Fortschritt, Schritte, Sprachen und ausgelassene Dateien                                                                                           |
| **Umfang**                   | welche Sprachen und Ordner erfasst werden                                                                                                          |
| **Genaue Prüfung (Stufe 2)** | die Prüfung mit den Werkzeugen der Sprachen                                                                                                        |
| **Werkzeuge**                | welche Indexer-Werkzeuge fehlen oder zu alt sind                                                                                                   |
| **Git-Verlauf**              | ob der Git-Verlauf gelesen wird, wie tief, wie Autoren angezeigt werden und was gespeichert ist                                                    |

Im Reiter „Genaue Prüfung (Stufe 2)“ steht je Sprache, wie viele Dateien geprüft wurden. Teilen sich Sprachen einen Indexer-Lauf (etwa TypeScript, JavaScript und TSX), zählt jede Sprache nur ihre eigenen Dateien. Stammt das Ergebnis einer Sprache aus einem Lauf, der älter ist als der letzte Scan, zeigt der Chip zusätzlich „Ergebnis von <Zeit>, älter als der letzte Scan“.

### Projekt hinzufügen

1. Öffnen Sie das Formular mit dem Knopf „Neu“ oder der Taste `N`.
2. Tippen oder fügen Sie einen absoluten Ordner oder eine Git-Adresse in das Quellfeld ein. Ein Ordner oder Text, den Sie auf das Fenster ziehen, landet im Feld. Manche Browser verraten nicht, wo ein gezogener Ordner liegt; dann bittet der Bildschirm, ihn einzufügen.
3. Unter Windows und macOS öffnet „Durchsuchen“ neben dem Feld den Ordner-Dialog Ihres Systems, und der gewählte Ordner erscheint im Feld. Wo es keinen Dialog gibt (zum Beispiel unter Linux), tippen oder fügen Sie den Ordner ein.
4. Bestätigen Sie mit „Hinzufügen & scannen“.

Dieselbe Quelle wird nur einmal eingetragen. Ein relativer Ordner wird abgelehnt (`PRJ-101`); der Ordner, in dem der Server zufällig läuft, entscheidet also nie, was gescannt wird.

### Ein Ordner mit mehreren Unterprojekten

Liegen in einem Ordner mehrere Teile, die für sich gelesen werden sollen (zum Beispiel `backend`, `web` und `mobile`), legen Sie ein **Hauptprojekt** mit **Unterprojekten** an.

1. Das Fenster „Neues Projekt“ fragt nach dem Quellfeld „Was liegt in diesem Ordner?“. „Ein Projekt“ scannt den ganzen Ordner wie bisher, „Mehrere Unterprojekte“ legt ein Hauptprojekt an. „Weiter: Ordner wählen“ geht zum nächsten Schritt.
2. CodeSkimr durchsucht den Ordner, ohne etwas zu scannen, und zeigt links einen Baum. Ordner, in denen eine Projektdatei wie `package.json`, `Cargo.toml`, `go.mod` oder eine `.csproj` liegt, stehen als Vorschläge oben; „Alle Vorschläge“ wählt sie auf einmal, „Ordner filtern“ engt den Baum ein. Bei einer Git-Adresse liest CodeSkimr den Baum aus einer Kopie, die es danach behält.
3. Rechts steht unter „Wird angelegt“, welche Projekte entstehen. Jeder Name lässt sich ändern. Ein gewählter Ordner sperrt alle Ordner darüber und darunter: sie sind grau und sagen „gewählt“, „liegt in …“ oder „enthält …“.
4. „Anlegen und scannen (n)“ legt das Hauptprojekt und alle Unterprojekte an und scannt jedes. „Zurück“ geht einen Schritt zurück, ohne etwas anzulegen.

Das Hauptprojekt ist nur die Klammer. Es hat keine eigenen Symbole und keine eigenen Schichten; die übrigen Dateien des Ordners werden nicht gescannt. Suche, Explorer, Statistik, Schichten und Regeln arbeiten je Unterprojekt. Über Unterprojekte hinweg gibt es nur die [Brücken](bruecken.md#brücken-eines-hauptprojekts). Ist ein Hauptprojekt geöffnet, sind in der linken Leiste alle Einträge ausgegraut, die Daten brauchen (Explorer, Abhängigkeiten, Statistiken und so weiter); nutzbar bleiben Brücken und Anweisungen. Öffnen Sie dafür ein Unterprojekt.

In der Projektliste klappt das Hauptprojekt auf und zeigt seine Unterprojekte, jedes ein Projekt für sich. Die Seite des Hauptprojekts hat eine Tabelle der Unterprojekte (Ordner, Sprachen, Zeilen, letzter Scan, Zustand) mit den Knöpfen „Scannen“ je Zeile, „Alle scannen“ und „Unterprojekt hinzufügen“. Beim Entfernen eines Hauptprojekts fragt das Fenster „Was geschieht mit den Unterprojekten?“: „Als eigene Projekte behalten“ (die Vorgabe, nichts geht verloren) oder „Mit entfernen“.

### Projekt benennen

Das Formular hat das Feld „Anzeigename“, schon ausgefüllt. Ein Ordner `src` heißt nach dem übergeordneten Ordner `shop/src`, so bleiben viele Projekte „src“ unterscheidbar. Sie können einen anderen Namen eintippen.

- Später ändert das Stiftsymbol auf der Seite des Projekts den Namen; leer bedeutet: zurück zum vorgeschlagenen Namen.
- Auf der Konsole geben Sie den Namen beim Scan an:

```
codeskimr scan <Ordner> --name "Mein Shop"
```

Der Name ist nur eine Beschriftung: Ordner, Scans und Notizen bleiben. Er hat höchstens 80 Zeichen, sonst meldet CodeSkimr `PRJ-102`.

### Projekt öffnen

Wählen Sie ein Projekt mit den Pfeiltasten oder der Maus und drücken `Enter`. Es wird das aktive Projekt, das Explorer, Abhängigkeitskarte und Verwendungen zeigen.

### Neu scannen und abbrechen

Die Knöpfe zum Scannen stehen im Reiter „Scan“ der Projektseite. Die Taste `R` öffnet diesen Reiter für das gewählte Projekt.

- Während ein Scan läuft, steht dort „Scan läuft“, die Seite zeigt den Reiter „Scan“, und oben rechts steht „Abbrechen“ (`Esc`).
- Ist eine Namensänderung oder die Rückfrage vor dem Entfernen offen, schließt `Esc` zuerst diese.
- Ein Scan, der in einer Konsole läuft (`codeskimr scan`, auch die Neuscans mit `--watch`), erscheint mit seinem Fortschritt auf der Seite des Projekts. **Abbrechen** beendet ihn von dort; die Konsole beendet den Scan dann an der nächsten sicheren Stelle.
- Ein Scan, den ein Agent über MCP gestartet hat, lässt sich von der Seite aus nicht abbrechen. Die Schaltfläche ist ausgegraut und sagt warum.
- Zwei Scans desselben Projekts können nicht gleichzeitig laufen (`PRJ-302`), auch nicht, wenn der zweite in einem anderen Programm startet (zum Beispiel im Terminal, während die App scannt).

Im Reiter „Scan“ sind die Abschnitte eingeklappt. Jeder einklappbare Bereich hat einen Pfeil (▶ zu, ▼ offen). Er klappt von selbst auf, solange ein Scan läuft; ein Klick klappt ihn auf oder zu, und Ihre Wahl bleibt. Die Liste „Scans anderer Programme“ (Konsole, Watch-Modus, Agent der letzten 24 Stunden) ist immer offen und sieht aus wie „Letzte Scans“.

### Projekt entfernen

Das Papierkorb-Symbol auf der Seite des Projekts entfernt es, nicht aber, solange ein Scan des Projekts läuft. Ein Fenster nennt, was gelöscht wird und was bleibt, und fragt einmal nach („Endgültig entfernen“ oder „Abbrechen“; `Esc` bricht ab).

- **Gelöscht** werden das Projekt, alle seine Scans und Ergebnisse, die Ebene-2-Freigabe, die Werkzeugprüfung, Ihre Notizen und Markierungen sowie die Anweisungen und offenen Vorschläge des Projekts. Hat das Projekt welche, nennt das Fenster ihre Zahl; sie sind von Menschen geschrieben und nicht aus dem Code ableitbar. Wer sie behalten will, exportiert sie vorher in der Ansicht „Anweisungen“.
- **Ihre Dateien bleiben unberührt.** Bei einem Ordner-Projekt wird nichts im Ordner gelöscht, bei einem Git-Projekt nur die Kopie, die CodeSkimr in seinem eigenen Datenordner angelegt hat.
- Lässt sich die Kopie eines Git-Projekts nicht löschen, weil ein anderes Programm eine Datei darin offen hält, ist das Projekt trotzdem entfernt. Eine Warnung nennt dann den Ordner (unter `%LOCALAPPDATA%\codeskimr\git`). Schließen Sie das Programm und löschen Sie den Ordner von Hand.
- Gespeicherte Zugangsdaten bleiben erhalten, weil andere Projekte sie nutzen können ([Quellen und Zugangsdaten](quellen-und-zugangsdaten.md)).
- War es das aktive Projekt, ist danach keines aktiv.
- Dieselbe Quelle können Sie später wieder hinzufügen; sie wird dann vollständig neu gescannt.
- Läuft gerade ein Scan des Projekts, lehnt CodeSkimr das Entfernen mit `PRJ-302` ab. Brechen Sie den Scan ab oder warten Sie.

### Werkzeuge und Bericht für Stufe 2

- **Werkzeuge:** Der Reiter „Werkzeuge“ nennt jedes fehlende oder zu alte Indexer-Werkzeug, wofür es gebraucht wird und wie man es installiert. Der Knopf „Erneut prüfen“ prüft noch einmal ([Sprach-Indexer](indexer.md)). Die Prüfung blockiert nie einen Scan.
- **Bericht:** Der Reiter „Scan“ zeigt, was der letzte Lauf von Stufe 2 getan hat, gruppiert nach fehlgeschlagen, übersprungen und geprüft. Der Knopf „Erneut prüfen“ in einer Zeile prüft nur diese Sprache.
- Ist Stufe 2 für das Projekt aus oder nicht bestätigt, nennt ein Hinweis die Sprachen, die geprüft würden, ohne Knopf je Sprache.
- Sprachen, für die es keinen Indexer gibt (zum Beispiel C, C++ und Ruby), stehen in der Gruppe „Keine Stufe 2 verfügbar“. Ihre Verweise bleiben Näherungen aus Stufe 1.

### Git-Verlauf

Der Reiter „Git-Verlauf“ ist standardmäßig aus und wird je Projekt eingestellt. Schalten Sie ihn ein, liest CodeSkimr die Commits des Projektordners (Autor, Zeit, Nachricht und geänderte Dateien). CodeSkimr liest nur und schreibt nie ins Repository; Quelltext wird nicht kopiert.

- **Verlauf:** wie weit zurück gelesen wird (3, 6, 12, 24 oder 60 Monate, oder alles). Standard sind 12 Monate.
- **Autoren anzeigen als:** Aus, Pseudonym, Kürzel oder Name. Die Einstellung gilt nur in der Oberfläche. Exporte, REST, MCP und Berichte tragen Namen nur, wenn Sie es mit der nächsten Einstellung erlauben. Eine Anzeige ohne Namen (Aus oder Pseudonym) löscht die gespeicherten Namen nach einer Rückfrage endgültig. Zeigen Sie später wieder Namen an und lesen den Verlauf erneut, werden die Namen noch einmal aus dem Repository übernommen.
- **Namen in Exporten und MCP erlauben:** standardmäßig aus. Das Einschalten fragt einmal nach, weil Namen von Personen dann das Programm verlassen.
- **Jetzt lesen:** startet das Lesen als Hintergrundprozess, den Sie in der Liste der Hintergrundprozesse abbrechen können ([Hintergrundprozesse](hintergrundprozesse.md)). Jedes Lesen geht über die ganze Tiefe und speichert nur neue Commits. Stoppt es an einer Grenze (Zeit, Zahl der Commits oder ein zu großer Commit), endet es mit dem Code `PRJ-116`: Was gelesen wurde, bleibt gespeichert, der ältere Teil fehlt.
- **Bots:** Commits von Bots (zum Beispiel `dependabot[bot]` oder ein Autor, dessen Name auf `[bot]` endet) bleiben im Verlauf, nennen aber keine geänderten Dateien; sie zählen also für keinen Hotspot, keine Kopplung und keine Symbole eines Tickets. Der Name eines Autors ist frei wählbar; wer sich Bot nennt, taucht dort ebenfalls nicht auf. Schon gespeicherte Commits behalten ihre Dateien, bis Sie den Verlauf löschen und neu lesen.
- **Was der Verlauf nicht beweist:** Autor und Datum eines Commits lassen sich im Repository fälschen: Ein Commit mit einem erfundenen alten Datum beendet das Lesen an dieser Stelle und verdeckt die älteren Commits dahinter. Bei „Kürzel“ speichert CodeSkimr den vollen Namen und bildet die Initialen erst bei der Anzeige. Ist das Repository beschädigt oder ein Commit zu groß, endet das Lesen mit einem Hinweis, dass ältere Commits fehlen; ein flacher Klon dagegen gilt an seiner Kante als vollständig gelesen.
- **Verlauf löschen:** löscht alle gespeicherten Commits, Änderungen und Autoren. Die Einstellungen bleiben, ein neues Lesen ergibt also dieselben Pseudonyme. Das Ausschalten des Lesens löscht nichts.
- **Tickets:** CodeSkimr erkennt Ticketnummern in den Commit-Nachrichten (`#123` und `KEY-123`). Eigene Muster stehen als Chips in der Karte „Tickets“: Tragen Sie einen regulären Ausdruck ein und wählen Sie „Muster hinzufügen“, mit dem Papierkorb am Chip nehmen Sie ihn wieder weg. Es sind höchstens 5 Muster. Eine Gruppe in Klammern ist die Ticketnummer, ohne Gruppe der ganze Treffer. Eigene Muster ersetzen die eingebaute Regel; wollen Sie beides, tragen Sie auch `#(\d+)` ein. Jede Änderung liest alle gespeicherten Betreffzeilen neu. Die **Link-Vorlage** (zum Beispiel `https://tracker.example/browse/{id}`) baut aus der Nummer die Adresse im Ticketsystem. Sie darf nur `https` oder `http` nennen, und `{id}` steht erst nach dem Rechnernamen. CodeSkimr fragt das Ticketsystem nie ab.

![Der Reiter „Git-Verlauf“ mit Schalter, Verlauf, Anzeige der Autoren, Ticketmustern und den gespeicherten Zahlen](../../screenshots/git-history/git-history-tab-petrol.png)

Ist der Verlauf noch aus, zeigt der Reiter nur den Schalter und die Einstellungen; die Zahlen darunter stehen auf 0.

![Der Reiter „Git-Verlauf“, solange das Lesen aus ist](../../screenshots/git-history/git-history-off-petrol.png)

Geheimnisse in einer Commit-Nachricht oder einem Pfad werden geschwärzt, bevor etwas gespeichert wird. Autoren werden als gesalzene Hashes der E-Mail-Adresse gespeichert, die E-Mail-Adresse eines Autors wird also nie gespeichert. Eine Adresse, die jemand in eine Commit-Nachricht oder einen Dateinamen schreibt, wird so gespeichert, wie sie dasteht. Commits ohne E-Mail-Adresse zählen als eine Person. Das Lesen funktioniert für einen Ordner mit `.git`-Ordner; bei einem Git-Projekt liest es den Klon, den CodeSkimr aufbewahrt, und der enthält nur, was der Klon geladen hat.

### Was während eines Scans gesperrt ist

Solange ein Scan eines Projekts läuft (in diesem Fenster, in einer Konsole, im Watch-Modus oder durch einen Agenten), ist alles ausgegraut, was in die Datenbank des Projekts schreibt. Der Tooltip sagt „Während des Scans nicht möglich.“ Das betrifft:

- Notizen und Aufgaben anlegen, ändern, löschen und abhaken,
- ein Symbol als kritisch markieren, auch mit den Tasten `K`, `N` und `T`,
- Hinweise verwerfen und umbenennen,
- bei einem Scan eines anderen Programms das Projekt entfernen.

Lesen geht weiter; die Knöpfe gehen wieder, sobald der Scan endet.

In der Navigationsleiste links gilt:

- „Statistik“ ist ausgegraut, solange ein Scan des geöffneten Projekts läuft. Die Statistik zeigt den Hinweis „Während des Scans nicht möglich. Die Statistik wird geladen, sobald er beendet ist.“ und lädt von selbst, wenn der Scan zu Ende ist.
- Die Ansichten mit Scan-Daten (Explorer, Abhängigkeiten, Änderung, Schichten, Regeln, Brücken, Syntaxfehler, „Gibt es das schon?“) sind während des allerersten Scans eines Projekts ausgegraut, weil es noch nichts anzuzeigen gibt. Der Tooltip nennt den Grund.
- Projekte, Anmerkungen, Konventionen, MCP-Log und Einstellungen bleiben aktiv, ebenso die Ansichten, die den älteren Scan lesen, während ein neuer läuft.

Die Größen der Tabellen im Dialog der Projektdatenbank sagen „Während ein Scan läuft nicht möglich: Die Datei wird gerade geschrieben.“, ebenso das Verkleinern der Datei. Beides geht nach dem Scan wieder.

![Die Statistik, solange ein Scan läuft](../../screenshots/scan-progress/scan-locked-petrol.png)

## Ordner oder Git: welche Projektart wofür

Ein Projekt kommt aus einem Ordner oder aus einer Git-Adresse. Beide lassen sich scannen und durchsehen. Für einen Agenten, der Code ändert, ist der Ordner die richtige Wahl.

| Frage                                                           | Ordner-Projekt                                                         | Git-Projekt                                                                                       |
| --------------------------------------------------------------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Was liest CodeSkimr?                                            | den Ordner, wie er jetzt ist, auch Ungespeichertes und nicht Gepushtes | den eigenen Klon des Remote-Stands im Datenordner von CodeSkimr                                   |
| Sieht der Agent seine eigenen, noch nicht gepushten Änderungen? | ja, nach `rescan` oder mit `refresh: "if_stale"`                       | nein, erst nach Commit und Push und einem neuen Scan                                              |
| `snapshot.stale`                                                | `true` oder `false`                                                    | immer `null`                                                                                      |
| Wo liegen Schichten, Regeln und Baseline?                       | in der `.codeskimr.toml` des Ordners                                   | in einer lokalen Projektdatei im Datenordner; eine Datei im Repository wird ignoriert             |
| Anweisungen als `CLAUDE.md` oder `AGENTS.md` exportieren        | ja, in den Hauptordner des Projekts                                    | nein, es gibt keinen Arbeitsordner, in den geschrieben werden könnte                              |
| Wofür eignet es sich?                                           | Code, an dem Sie oder ein Agent gerade arbeiten                        | ein Repository ansehen, das Sie nicht lokal haben; ein fester Branch; Dokumentation fremden Codes |

Der Git-Verlauf und die Spalten Zweig und Commit der Snapshots gibt es bei beiden, sofern der Ordner einen `.git`-Ordner hat.

**Ein Git-Projekt in ein Ordner-Projekt überführen.** CodeSkimr kann die Quelle eines Projekts nicht ändern. Sie legen den Ordner als neues Projekt an. Das Git-Projekt können Sie daneben bestehen lassen, solange Sie noch Dinge übernehmen. Was dabei am Projekt hängt und nicht von selbst mitkommt:

- **Scan-Verlauf und Trends** (Drift, Hotspots, Änderungen im Zeitverlauf) fangen mit dem ersten Scan des neuen Projekts neu an.
- **Schichten, Regeln, Baseline und Konventionen** liegen bei einem Git-Projekt in der lokalen Projektdatei unter `project-files/<Projektnummer>` im Datenordner. Kopieren Sie `.codeskimr.toml` und `.codeskimr-baseline.toml` von dort in den Ordner, bevor Sie das Git-Projekt entfernen; beim Entfernen werden sie gelöscht.
- **Notizen, Aufgaben und Markierungen** gehören zum Projekt. Sichern Sie sie vorher mit `codeskimr annotations list <Projekt> --json` und legen Sie sie im neuen Projekt mit `codeskimr annotations add` an.
- **Anweisungen für Agenten** gehören ebenfalls zum Projekt und werden mit ihm gelöscht. Legen Sie sie im neuen Projekt neu an oder importieren Sie sie aus einer `CLAUDE.md`.
- **Die Freigabe für Stufe 2 und die Werkzeugprüfung** müssen Sie für das neue Projekt noch einmal geben.
- **Zugangsdaten** bleiben erhalten und werden nicht gebraucht.

## Der Reiter „Scan“ und die Leistungsziele

![Ein laufender Scan mit seinen Stufen](../../screenshots/scan-progress/scan-progress-parse-petrol.png)

Der Reiter „Scan“ eines Projekts zeigt die Pipeline direkt unter der Prozentzahl. Prozentzahl und Balken gehören zum aktuellen Schritt („Schritt 3 von 6: Parsen“): Jeder Schritt läuft von 0 bis 100, dann beginnt der nächste wieder bei 0; ein fertiger Scan zeigt 100. Unter „Parsen“ stehen die Parsezeiten der Sprachen als Unterschritte (langsamste zuerst, sobald der Schritt fertig ist; es sind die Zeiten des letzten Voll-Scans). Der Reiter zeigt den laufenden oder zuletzt gelaufenen Scan: die Stufe, in der er steht (Quelle holen, Dateien finden, Parsen, Abhängigkeiten auflösen, Metriken, Speichern und Stufe 2), Dateien und Zeilen pro Sekunde, genutzte Kerne und Speicher. Stufe (voll oder Basis), Dateien, Zeilen und Symbole je Sprache zeigt die Übersicht des Projekts. Sie können den Scan jedes Projekts der Liste verfolgen, auch wenn mehrere laufen. Die Seite springt in den Reiter, sobald ein Scan des gewählten Projekts startet. Der frühere Bildschirm „Scan und Leistung“ entfällt; seine Adresse führt zu diesem Reiter. Der Eintrag **„Leistung“** in der Statusleiste öffnet die Liste der Leistungsziele: Sie vergleicht gemessene Werte des Programms mit seinen Budgets (Programmstart, Suche je Tastendruck, Typwechsel, Verwendungsabfrage, Kartenlayout). Die Ziele gelten für das ganze Programm, nicht für ein Projekt.

Der erste Scan eines Projekts ist vollständig. Spätere Scans sind **inkrementell**: Dateien werden über einen Inhalts-Hash verglichen, und nur geänderte Dateien werden neu gelesen; ein Scan nach einer kleinen Änderung ist in einem Bruchteil einer Sekunde fertig. Kommt eine Datei hinzu oder fällt weg, werden nur die Dateien neu analysiert, die sie importieren könnten, nicht das ganze Projekt. Der Knopf **„Vollständig neu scannen“** im Abschnitt „Scan“ des ausgewählten Projekts liest stattdessen alle Dateien neu ein, wie `codeskimr scan` in der Kommandozeile. Die Oberfläche bleibt während eines Scans bedienbar, und Sie können einen laufenden Scan mit dem Knopf „Abbrechen“ oder `Esc` **abbrechen**; er endet, ohne einen Snapshot zu schreiben.

## Auf der Kommandozeile

```
codeskimr scan <Pfad|Git-Adresse> [--branch <Name>] [--json] [--watch] [--credential <Name>] [--base tag:<Name>|branch:<Name>|commit:<Hash>]
```

- Das Argument ist ein vorhandener Ordner oder eine Git-Adresse (`https://`, `http://`, `ssh://`, `git://`, `file://` (ein lokales Repository), `git@host:org/repo` oder mit der Endung `.git`). Ein Ordner wird absolut gemacht. `--branch` gilt nur für Git-Quellen und ist `main`, wenn nichts angegeben ist.
- Der Befehl trägt die Quelle (einmalig) als Projekt ein und führt einen vollständigen Scan aus. Ergebnis ist eine Zusammenfassung in zwei Zeilen, danach eine Zeile je fehlendem oder zu altem Indexer-Werkzeug und, falls Sie es eingeschaltet haben, eine Zeile je Sprache für Ebene 2 („geprüft“ oder „übersprungen (Grund)“). Mit `--json` ist es eine JSON-Zeile: `{project, snapshot, files, symbols, references, seconds, tools}`.
- **`--watch`** lässt den Befehl nach dem ersten Scan weiterlaufen. Ändern sich Dateien im Ordner, werden sie einen kurzen Moment gesammelt und inkrementell neu gescannt; jeder Neuscan gibt eine Zeile aus. Nur Ordner lassen sich beobachten (`CLI-102` bei einer Git-Adresse). Beenden mit Strg+C. Ein fehlgeschlagener Neuscan gibt seinen Fehler aus, das Beobachten geht weiter.
- **`--base`** scannt statt des Projekts einen früheren Stand als Basis für einen Vergleich: `tag:<Name>`, `branch:<Name>` oder `commit:<Hash>` (7 bis 40 Zeichen). Der Stand muss im Git-Verlauf des Projekts liegen; Fehlt der Stand im lokalen Klon eines Git-Projekts, holt CodeSkimr ihn zuerst nach (nur diesen einen Stand, mit der Zugangsberechtigung des Projekts und innerhalb von `compare.base_fetch_seconds` und `compare.base_fetch_max_bytes`; bei Überschreitung `CMP-407`; ein Hash-Anfang lässt sich nicht holen, dafür ist der volle Hash nötig). Eine Quelle ohne Git-Verlauf oder ein Stand, den der Ordner nicht hat, endet mit `CMP-405`, ein Name ohne Treffer mit `CMP-403`. Der Scan läuft in einem Arbeitsordner im Datenordner, der danach wieder gelöscht wird, und landet **nicht** im Verlauf: Letzter Scan, Trends, Explorer und Statistik bleiben unverändert. Es gibt keine Ebene 2 und keine Warnungen. Aufbewahrt werden so viele Basis-Scans, wie `compare.base_snapshots_kept` sagt. Mehr Starts pro Stunde, als `compare.base_scan_per_hour` erlaubt, enden mit `CMP-406`; warten Sie, oder wählen Sie eine Basis, die schon gescannt ist. Ein Unterprojekt eines Ordner-Projekts nimmt den Verlauf des nächsten Ordners darüber, der ein `.git` hat (höchstens bis zum Ordner des Hauptprojekts), und scannt nur seinen Unterordner. Mit `--watch` ist `--base` nicht kombinierbar.
- **Geheimnisse in einer Git-Adresse** (Benutzername und Passwort, ein Token, eine Query oder ein Fragment) werden mit `PRJ-101` abgelehnt. Den richtigen Weg zeigt [Quellen und Zugangsdaten](quellen-und-zugangsdaten.md) (`--credential`).

Das bloße `codeskimr` startet den Server und öffnet den Browser. Unter Windows und macOS läuft es im Infobereich (Tray): Das Konsolenfenster lässt sich schließen, und das Symbol hat ein Rechtsklick-Menü, um den Browser erneut zu öffnen, das Log zu zeigen (`codeskimr.log` im Datenordner) und das Programm zu beenden. `codeskimr --console` bleibt im Fenster; unter Linux ist es ebenso.

Weitere Befehle:

| Befehl                                      | Wofür                                                                                                                                    |
| ------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `codeskimr level2 confirm\|revoke`          | erlaubt oder verbietet Indexer für ein Projekt ([Sprach-Indexer](indexer.md))                                                            |
| `codeskimr credential`                      | verwaltet Git-Anmeldungen ([Quellen und Zugangsdaten](quellen-und-zugangsdaten.md))                                                      |
| `codeskimr annotations`, `codeskimr alerts` | verwalten Notizen, Aufgaben, kritische Markierungen und deren Meldungen ([Notizen, Aufgaben und kritische Markierungen](anmerkungen.md)) |
| `codeskimr serve`                           | startet den lokalen Server                                                                                                               |
| `codeskimr open`                            | öffnet den Browser                                                                                                                       |
| `codeskimr mcp`                             | startet den MCP-Server über Standardeingabe und -ausgabe ([MCP einrichten](mcp.md))                                                      |
| `codeskimr export`                          | schreibt ein Projekt als eine HTML-Datei ([HTML-Export](export.md))                                                                      |
| `codeskimr check`                           | führt die Konventionsprüfungen über einen Ordner aus, ohne Scan                                                                          |

`codeskimr open --no-browser` schreibt nur die Startdatei und gibt ihren Pfad aus. `--no-browser --print-url` gibt stattdessen eine Adresse mit einmaligem Code aus, für ferngesteuerte Browser-Tests, die keine `file://`-Seiten öffnen können. Der Code gilt einmal und nur kurz, steht aber im Terminal oder Protokoll: Verwenden Sie ihn nur dort, wo niemand mitliest.

Globale Optionen für alle Befehle: `--data-dir`, `--languages`, `--config` und `--set key=value` (siehe [Installation](installation.md)).

Exit-Codes: `0` Erfolg, `1` ein Befehl ist fehlgeschlagen (`error[CODE]: Text` auf der Standardfehlerausgabe) oder `check` hat Verstöße gefunden, `2` ungültige Argumente (`CLI-101`).

## Was ein Scan überspringt

CodeSkimr liest nicht alles, was im Ordner liegt. Der Scan lässt aus:

- Dateien, die `.gitignore` ausschließt (auch außerhalb von Git-Repositories),
- die Ordner in `scan.excluded_folders` und den Ordner `.git`,
- Dateien unbekannter Sprachen (sie zählen nicht gegen die Größengrenze).

Standardmäßig steht in `scan.excluded_folders` auch `.claude` (Einstellungen und Git-Worktrees von Coding-Agenten; das sind vollständige Kopien des Projekts und würden jedes Symbol und jeden Fund verdoppeln). Soll der Ordner wieder erfasst werden, setzen Sie `scan.excluded_folders` in Ihrer Konfigurationsdatei oder in der `.codeskimr.toml` des Projekts ohne `.claude`.

Eine Datei, die der Scan nicht lesen kann, wird übersprungen, und der Scan läuft weiter.

![Die Dateien, die ein Scan ausgelassen hat](../../screenshots/scan-left-out/scan-left-out-petrol.png)

### Grenzen

| Einstellung                | Vorgabe                             | Was passiert                                                                                                      | Code      |
| -------------------------- | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------- | --------- |
| `scan.max_source_mb`       | 2048 MB                             | Ein Projekt darüber scheitert.                                                                                    | `SRC-501` |
| `scan.parse_timeout_ms`    | 5000 ms                             | Eine Datei, deren Parsen länger dauert, wird übersprungen.                                                        | `PRS-501` |
| `scan.max_signature_chars` | 400 Zeichen                         | Eine längere Signatur wird abgeschnitten und endet mit `…` (bei Konstanten zählt die ganze Deklaration mit Wert). |           |
| `scan.max_candidates`      | 100                                 | Eine Stelle, die nur über ihren Namen auf mehr Symbole passt, wird gezählt statt verteilt (siehe unten).          | `RES-304` |
| `scan.max_memory_mb`       | 16384, höchstens 70 % des Speichers | Belegt der Scan mehr, wird er angehalten und speichert nichts.                                                    | `PRJ-503` |
| `scan.max_tsconfig_depth`  | 5, höchstens 32                     | Eine längere `extends`-Kette liefert keine Aliase; die Importe bleiben einfache Namen.                            |           |
| `scan.max_workers`         | 0 (alle Kerne)                      | Ein Thread je Kern; ein niedrigerer Wert lässt Kerne frei, etwa für einen parallelen Build.                       |           |
| `scan.max_left_out_listed` | 20                                  | So viele ausgelassene Dateien nennt die Zusammenfassung mit Pfad und Code, die übrigen als Anzahl.                |           |

Eine `.codeskimr.toml` in einem gescannten Projekt darf `scan.max_source_mb`, `scan.parse_timeout_ms`, `scan.max_candidates` und `scan.max_memory_mb` senken, aber nicht anheben. Das können nur Ihre eigene Konfigurationsdatei und Befehlszeilen-Flags. Die Speichergrenze wirkt mit dem Wert der Konfiguration beim Programmstart; ein Wert in `.codeskimr.toml` (nur senkbar) gilt für Scans im Terminal und über den MCP-Server, nicht in der App.

**Mehrdeutige Namen (`scan.max_candidates`).** Bei sehr großen Projekten wird eine Stelle wie `x.id` oder `.dispose()` an einem Wert mit unbekanntem Typ nicht an alle passenden Symbole verteilt, sondern gezählt und als Warnung `RES-304` gemeldet. Stellen, die Gültigkeitsbereich, Typ oder Importe eingrenzen, sind nie betroffen, und Stufe 2 liefert dort exakte Treffer. Ein kleinerer Wert macht den Scan großer Projekte schneller und kleiner.

**Arbeitsspeicher.** Damit ein zu großes Projekt nicht das ganze Programm beendet, prüft CodeSkimr während eines Scans den Arbeitsspeicher (`scan.max_memory_mb`, `PRJ-503`).

**TypeScript und JavaScript.** Die Aliase der Importe stammen aus der nächsten `tsconfig.json`. Eine Kette von `extends` darf `scan.max_tsconfig_depth` Dateien durchlaufen.

### Dateien, die nicht gelesen werden können

| Fall                                                                      | Code      | Was das Ergebnis zeigt                                                                                                                                  |
| ------------------------------------------------------------------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| kein Text in einer unterstützten Kodierung (zum Beispiel eine Binärdatei) | `PRS-101` | Die Datei fehlt im Ergebnis. War sie im vorigen Scan noch gültiger Text, gelten ihre Symbole als entfernt, und kritische Markierungen darin melden das. |
| Datei verschwindet oder ist gesperrt                                      | `PRS-102` | Der Scan behält die Daten des vorigen Snapshots.                                                                                                        |
| Zeitüberschreitung beim Parsen                                            | `PRS-501` | Der Scan behält die Daten des vorigen Snapshots.                                                                                                        |

Bei Zeitüberschreitung oder nicht lesbarer Datei behält jeder Scan, auch ein Vollscan, die Daten des vorigen Snapshots, damit Symbole, Anmerkungen und kritische Markierungen nicht wegen einer kurzen Störung verschwinden. Der nächste Scan versucht die Datei erneut. Ein Vollscan, der so eine Datei behält, wird als inkrementeller Scan gespeichert und gezählt (`mode` ist dann `incremental`).

Gibt es keinen vorigen Scan oder haben sich seither die Namensregeln der Sprachpakete geändert, fehlt die Datei im Ergebnis. Bleibt keine einzige Datei übrig (zum Beispiel ein Projekt, das nur aus Binärdateien besteht), scheitert der Scan mit dem Code der ersten ausgelassenen Datei, statt ein leeres Ergebnis zu speichern.

### Dateien in Windows-1252

CodeSkimr liest UTF-8 und UTF-16 (mit Byte-Order-Mark). Eine Datei, die keins von beiden ist, aber keine Binärdaten enthält, wird als Windows-1252 gelesen, die Kodierung vieler älterer ABAP-, Java- und C#-Bestände. Eine solche Datei wird **nicht** ausgelassen: Ihre Symbole und Verwendungen werden gefunden wie bei jeder anderen Datei. Der Scan zählt diese Dateien als eine Warnung `PRS-105` (Zusammenfassung von `codeskimr scan`, `--json` unter `warnings`, Projektliste). Prüfen Sie, ob Windows-1252 wirklich die Kodierung dieser Dateien ist; Zeichen außerhalb davon würden falsch angezeigt. Die Dateien selbst werden nie verändert.

### Wo Sie die ausgelassenen Dateien sehen

- Die Zusammenfassung von `codeskimr scan` und die Antwort des MCP-Werkzeugs `rescan` nennen die ausgelassenen Dateien mit Pfad und Code (höchstens `scan.max_left_out_listed`), die übrigen als Anzahl.
- Der Bildschirm „Scans und Leistung“ listet dieselben Dateien des neuesten Scans, jede mit ihrem Code und dem Vermerk, ob sie im Ergebnis fehlt oder so bleibt, wie der vorige Scan sie sah. Die Meldung eines Codes steht einmal, bei seiner ersten Datei; darunter steht, wie viele weitere es gab. Die Liste gehört zum Scan und wird vom nächsten ersetzt.
- Das Protokoll nennt jede Datei (`scan_file_skipped`).

### Dateien mit Syntaxfehlern

Eine Datei, die der Parser mit Syntaxfehlern liest, bleibt mit dem im Ergebnis, was der Parser gefunden hat; Symbole und Verwendungen nach dem Fehler können fehlen. Der Scan zählt solche Dateien als eine Warnung `PRS-103` (Zusammenfassung von `codeskimr scan`, `--json` unter `warnings`, Projektliste), auch für Dateien, die ein inkrementeller Scan nicht angesehen hat.

Der Reiter „Scan“ listet diese Dateien des neuesten Scans (Datei, Sprache, Zeilen und erstes Symbol) in einer Tabelle, die sich nach jeder Spalte sortieren lässt und deren Spaltenbreiten man ziehen kann. Ein Klick auf das Symbol öffnet es im Explorer; hat der Parser in der Datei kein Symbol gefunden, ist die Schaltfläche ausgegraut und sagt im Tooltip warum. Dieselbe Liste gibt `codeskimr syntax-errors` aus (`--json` für Skripte). Ein Snapshot, der vor dieser Warnung geschrieben wurde, zeigt sie erst, nachdem seine Dateien neu gelesen wurden (ein Vollscan genügt).

### Mehrdeutige Treffer in der Zusammenfassung

Passen Stellen auf mehrere Symbole (Warnung `RES-301`), ergänzt die Zusammenfassung eine zweite Zeile mit ihrem Anteil an allen Stellen mit Symbolbezug und den fünf Namen, die am häufigsten mehrdeutig sind; `--json` hat `share_per_mille` und `names` an der Warnung. Ein Scan, der die Zahl der unveränderten Dateien übernimmt (`--watch`, kleine Änderungen), liest diese Stellen nicht und zeigt dann nur die Zahl.

Der Reiter „Scan“ nennt die Zahl dieser Stellen in einer Hinweiszeile unter dem Ergebnis. Die Schaltfläche „Stellen anzeigen“ öffnet eine Liste mit Datei, Zeile, dem Symbol, in dem die Stelle liegt, und den möglichen Zielen. Die Liste wird beim Öffnen aus den gespeicherten Verweisen erstellt, lässt sich nach jeder Spalte sortieren und zeigt höchstens 500 Stellen; sind es mehr, steht darunter, wie viele es insgesamt sind. Während eines Scans ist die Schaltfläche ausgegraut.

### Laufzeit in der Ausgabe

`scan --json` nennt neben `seconds` auch `cpu_seconds` (CPU-Zeit aller Threads) und `pack_load_seconds` (Zeit für das Laden der Sprachpakete, die in `seconds` nicht enthalten ist).

## Schichten

CodeSkimr zeigt Ihre Architektur als **Schichten**. Sie legen sie in der Datei `.codeskimr.toml` im Wurzelordner des gescannten Ordners fest:

```toml
[[layers]]
name = "Domain"
namespaces = ["Shop.Domain"]

[[layers]]
name = "Application"
namespaces = ["Shop.Application"]

[[layers]]
name = "Infrastructure"
namespaces = ["Shop.Infrastructure", "Shop.Data"]
```

`namespaces` sind Präfixe qualifizierter Namen; Trenner ist `.` oder `::`. Ein Name gehört zur ersten Schicht, deren Präfix passt. Derselbe Namensraum darf nur in einer Schicht stehen: Beim Speichern (Editor, `layers.set`, `edit_architecture`) lehnt CodeSkimr zwei Schichten mit demselben Namensraum mit `CFG-101` ab; eine Datei, die das schon hat, wird weiter gelesen (die erste Schicht besitzt den Namen), der Editor lässt sie erst speichern, wenn der Doppelte entfernt ist. Ein Namensraum unter dem einer anderen Schicht (`Shop` in der einen, `Shop.Data` in der anderen) bleibt als Ausnahme erlaubt. Nennen Sie äußere Schichten zuerst: Die Abhängigkeitskarte zeichnet sie oben, eine Zeile je Schicht. Schichten gelten ab dem nächsten Scan. Eine Schicht kann außerdem angeben, von welchen Schichten sie abhängen darf: `may_use = ["Domain"]`. Eine Abhängigkeit von einer nicht genannten Schicht zählt auf der [Abhängigkeitskarte](abhaengigkeitskarte.md) als Verstoß. Ohne `may_use` gilt keine Einschränkung; eine leere Liste heißt, dass die Schicht keine andere nutzen darf; ein unbekannter Schichtname wird mit `CFG-101` abgelehnt. Ohne Schichten gruppiert der Explorer alles unter einer leeren Schicht, und die Karte bleibt leer.

**Rust:** Die Namen von Rust-Symbolen beginnen mit dem Namen ihres Pakets (Cargo `name`, `-` als `_`) und nicht mit den Ordnern darüber: `packages/domain/src/access.rs` im Paket `shop_domain` liefert `shop_domain::access::Permission`, ein Test in `packages/domain/tests/glob.rs` `shop_domain::tests::glob`. Eine Schicht nennt deshalb die Pakete (`namespaces = ["shop_domain", "shop_application"]`), nicht ihre Ordner. Das Präfix endet an einem Trenner: `shop` besitzt `shop::x`, aber nicht `shop_domain`, jedes Paket muss also genannt sein. Dateien außerhalb jedes Pakets (ohne `Cargo.toml`) behalten die Namen aus ihren Ordnern. **Nach dem Update auf diese Version:** der erste Scan eines Rust-Projekts ist ein vollständiger Scan (die Namensregeln haben sich geändert). Schichten und Regeln, die Ordner nennen (`crates::domain`), besitzen danach nichts mehr und müssen auf die Paketnamen umgeschrieben werden; bis dahin zeigt die Schichtenseite die Namen als „ohne Besitzer“. Anmerkungen und Anweisungen zu Symbolen und Modulen werden beim ersten Scan selbst auf die neuen Namen umgestellt; der gehaltene Zustand der Regeln (`.codeskimr-baseline.toml`) wird beim Beurteilen mit den neuen Namen gelesen, die Datei bleibt unverändert. Ein Vergleich mit einem Snapshot aus der Zeit davor bricht mit `CMP-301` ab.

### Wenn die Namen von einer älteren Version stammen

Nach einem Update kann das Programm Code anders benennen als die Version, die den letzten Scan gemacht hat (zum Beispiel Rust-Code nach dem Namen seines Pakets). Bis zum nächsten Vollscan sind die gespeicherten Namen die alten, deshalb können Schichten und Regeln viele Namen ohne Schicht zeigen. Dann zeigen der Explorer und die Seite „Schichten“ einen Hinweis mit der Schaltfläche „Vollscan starten“. Sie startet einen Vollscan; danach verschwindet der Hinweis. Ein älteres Programm mit demselben Schema scannt ein Projekt nicht, das zuletzt eine neuere Version gescannt hat (Fehler `STO-303`).

### Schichten in der Oberfläche festlegen

![Die Seite „Schichten“](../../screenshots/rules-editor/ui-layers-screen-petrol.png)

Sie müssen die Datei nicht von Hand schreiben. Die Seite **Schichten** (linke Leiste; auch über den Hinweis im Explorer und auf der leeren Abhängigkeitskarte) zeigt die Namensräume des letzten Scans als Baum.

1. Haken Sie die Namensräume an, die zusammengehören. Ein Haken gilt samt allem darunter. Ein Namensraum, den schon eine Schicht hat, ist ausgegraut und gesperrt; nehmen Sie ihn erst aus dieser Schicht heraus, wenn er in eine andere soll.
2. Geben Sie der Schicht einen Namen und legen Sie sie an.
3. Reihenfolge ändern, umbenennen und Namensräume herausnehmen geht in der Liste rechts.
4. **Speichern und neu scannen** schreibt die `[[layers]]`-Blöcke in die `.codeskimr.toml` Ihres Projektordners und scannt das Projekt neu. Danach gelten die Schichten.

Was dabei geschieht und was Sie wissen sollten:

- Nur die `[[layers]]`-Blöcke werden ersetzt. Alles andere in der Datei bleibt, ebenso `may_use` bei gleichnamigen Schichten. Kommentare innerhalb der alten Blöcke gehen verloren.
- Bei einem Git-Projekt speichert CodeSkimr die Schichten in einer lokalen Projektdatei im eigenen Datenordner. Eine `.codeskimr.toml` im Repository wird ignoriert; die Projektseite weist darauf hin, wenn das Repository eine hat, und bietet den Knopf „Repo-Datei übernehmen“ an. Er kopiert die Datei einmalig in die lokale Projektdatei und scannt das Projekt neu; hat das Projekt schon eine lokale Datei, übernimmt er nichts.
- Was jede Schicht nutzen darf (`may_use`), stellen Sie auf der Seite **Regeln** ein, siehe [Regeln](regeln.md).
- Verlassen Sie die Seite mit einem ungespeicherten Entwurf, bleibt er erhalten: Kommen Sie zum selben Projekt zurück und die Datei hat sich nicht geändert, ist er wieder da (mit einem Hinweis). Ein anderes Projekt, eine geänderte Datei oder das Neuladen der Seite verwirft ihn.
- Stehen die Schichten in der Datei als Inline-Array (`layers = [ ... ]`), kann der Editor sie nicht ersetzen und meldet `CFG-109`. Schreiben Sie sie dann als `[[layers]]`-Blöcke.

### Schichten von CodeSkimr vorschlagen lassen

![Das Fenster „Schichten vorschlagen“](../../screenshots/layers-suggest/layers-suggest-petrol.png)

Wenn Sie nicht wissen, wo Sie anfangen sollen, drücken Sie auf der Seite **Schichten** auf **Vorschlag aus Abhängigkeiten**. CodeSkimr schaut, welche Namensräume welche nutzen, und bildet daraus Schichten:

- Ein Namensraum, der nichts nutzt, kommt in die unterste Schicht, einer, der nur diese nutzt, in die nächste, und so weiter.
- Abhängigkeiten, die im Kreis laufen, werden zuerst beiseitegelegt.
- Gibt es zu viele Schichten, werden die mit den wenigsten Verweisen dazwischen zusammengelegt (höchstens sechs, Einstellung `graph.suggest_max_layers`).
- Die Schichten heißen `layer-1` (die unterste, von den meisten genutzt), `layer-2` und so weiter. Was sie bedeuten, kann CodeSkimr nicht wissen; benennen Sie sie also um.

Das Fenster zeigt die Schichten mit dem, was jede nutzen darf, und den Text, der in die Datei käme.

- Zeilen mit einer Warnung sind Schichten, die auf eine _höhere_ Schicht verweisen. Nach dem Speichern würde die Abhängigkeitskarte das als Verstoß melden; prüfen Sie sie also (meist ist der beiseitegelegte Kreis die Ursache).
- Namensräume, die nichts berührt, bekommen keine Schicht.
- **Zum Ansehen wird nichts gespeichert.**
- **In den Editor übernehmen** legt die Schichten in den Editor der Seite, wo Sie sie umbenennen und korrigieren, bevor Sie **Speichern und neu scannen**.
- **In .codeskimr.toml schreiben** ersetzt die Schichten der Datei sofort (mit `may_use`) und scannt neu.

Die Konsole kann dasselbe: `codeskimr layers suggest` gibt den Vorschlag aus, `--write` schreibt ihn (`codeskimr layers suggest --help` listet die Optionen).

## Umfang eines Projekts

Ein Projekt kann Sprachen und Ordner auslassen. Ohne Einträge gilt alles; neue Sprachen und Ordner sind automatisch dabei. Ein ausgelassener Ordner schließt alles darunter ein. Die Änderung gilt ab dem nächsten Scan; Dateien, die aus dem Umfang fallen, zählen dann wie entfernte Dateien. Ordner, die `.gitignore` oder `excluded_folders` schon verbergen, bietet die Übersicht nicht an. Ein ungültiger Umfang wird mit `PRJ-103` abgelehnt.

### Umfang im Browser einstellen

Im Reiter **Umfang** sehen Sie die Sprachen als Chips und die Ordner als Baum, mit Dateizahlen.

- Das Suchfeld über dem Baum zeigt nur die Ordner, deren Pfad zu allen eingegebenen Wörtern passt. Die Treffer sind markiert, die Ordner darüber bleiben sichtbar.
- Mit dem Pfeil vor einem Ordner klappen Sie ihn zu und wieder auf; „Alle zuklappen“ und „Alle aufklappen“ erledigen das für den ganzen Baum.
- Ein Ordner mit einer Projektdatei (`package.json`, `Cargo.toml`, `.sln`) trägt den Hinweis „Stufe 2“. Er nutzt die genaue Prüfung im selben Projekt, ein eigenes Projekt ist dafür nicht nötig.
- Sobald Sie etwas ändern, zeigt ein Kasten, was beim nächsten Scan verschwindet. „Speichern & neu scannen“ speichert und startet den Scan.
- Eine nicht gespeicherte Auswahl bleibt je Projekt erhalten, auch wenn Sie den Reiter wechseln. Der Reiter „Umfang“ zeigt dann einen Punkt mit dem Tooltip „Ungespeicherte Änderungen“.
- Ein Scan nutzt immer den gespeicherten Umfang. Darum fragt „Neuer Scan“ vorher: **Speichern und scannen**, **Ohne die Änderungen scannen** oder **Abbrechen**.
- Geben Sie im Fenster „Neues Projekt“ einen Ordner ein, der schon in einem Projekt liegt, weist ein Hinweis darauf hin. Sie können ihn im Projekt erfassen (Standard) oder trotzdem als eigenes Projekt anlegen. Denselben Code zweimal in zwei Projekten zu laden bleibt erlaubt.

### Umfang auf der Konsole

`codeskimr scope <projekt>` zeigt den Umfang mit den Dateizahlen. Diese Optionen ändern ihn:

| Option                                  | Wirkung                                     |
| --------------------------------------- | ------------------------------------------- |
| `--without-language`, `--with-language` | eine Sprache auslassen oder wieder erfassen |
| `--without-folder`, `--with-folder`     | einen Ordner auslassen oder wieder erfassen |
| `--reset`                               | den Umfang zurücksetzen                     |

### Header-Dateien (`.h`)

Dateien mit der Endung `.h` gehören zu C, außer das Projekt hat C++-Dateien (`.cpp`, `.cc`, `.cxx`, `.hpp`, `.hh`, `.hxx`) und keine `.c`-Dateien: Dann liest der Scan sie als C++. Ein Projekt mit beiden Sprachen liest `.h` weiter als C. Schließt der Umfang die Sprache aus, die `.h` nach dieser Regel bekommt, fehlen die Header im Ergebnis.

Wer es selbst festlegen will, setzt in der `.codeskimr.toml` des Projekts unter `[scan]` die Einstellung `header_language`:

```toml
[scan]
header_language = "cpp"
```

Möglich sind `"c"`, `"cpp"` und der Standard `"auto"` (die Regel oben). Ein Wert, der keine Sprache nennt, die `.h` lesen kann, wird übergangen und im Protokoll vermerkt. Die Einstellung gilt ab dem nächsten Scan für das ganze Projekt, und die Header werden neu gelesen, wenn sich dadurch ihre Sprache ändert.

In der App steht `scan.header_language` in den Einstellungen unter **Parameter**: **Ändern** öffnet ein Auswahlfeld mit „Automatisch, nach dem Projekt“, „C“ und „C++“. Der Wert aus der App gilt für alle Projekte, die `.codeskimr.toml` eines Projekts hat Vorrang davor.

## Scans und Snapshots ansehen

Der Reiter **Scan** hat zwei Listen.

- **Letzte Scans** zeigt die neuesten Läufe (wie viele, ist eine Einstellung des Projekts) mit Zeitpunkt, Art, Dauer, geänderten Dateien und Ergebnis, dazu mit welcher Version des Programms der Scan gemacht und wer ihn gestartet hat (der Browser, die Konsole, der Beobachtungsmodus oder ein Agent); ein Scan einer älteren Version zeigt einen Strich. Ein Scan, der etwas geändert hat, erzeugt einen neuen Snapshot, ein Scan ohne Änderung bestätigt den neuesten.
- **Gespeicherte Snapshots** zeigt, was aufbewahrt wird. Wie „Letzte Scans“ und „Scans anderer Programme“ zeigt die Liste höchstens fünf Zeilen auf einmal; weitere erreichen Sie mit dem Scrollbalken der Tabelle, die Kopfzeile bleibt stehen. Mit den Haken vor den Zeilen wählen Sie Snapshots aus: Zwei oder mehr lassen sich mit „Gewählte vergleichen“ vergleichen: der älteste ist die Basis, alle neueren bilden gemeinsam ein Ziel, so sehen Sie auch Symbole, die nur zwischendurch da waren (alle drei Ansichten arbeiten damit; im Kopf der Ansicht „Änderung“ zeigt eine Zeitleiste alle gewählten Snapshots in zeitlicher Reihenfolge mit ihrer Anzahl, „Auswahl ändern“ führt zurück zu dieser Liste). Beliebig viele löschen Sie mit „Ausgewählte löschen“ nach einer Rückfrage in einem eigenen Fenster. Der neueste Snapshot lässt sich nicht löschen, und ein Agent kann Snapshots nicht löschen. Die Datei wird erst durch „Datei verkleinern“ kleiner. Ist die Datei eines Projekts größer als die Warngrenze (Parameter `snapshots.warn_size_mb`, standardmäßig 2048 MB), warnt der Reiter „Scan“ mit der Größe und der Grenze. Die Spalten Zweig, Commit und Tag sagen, an welcher Stelle im Verlauf des Repositorys der Snapshot entstanden ist; ein Projekt aus einem Ordner zeigt sie auch, wenn der Ordner einen `.git`-Ordner hat. Sie bleiben leer bei einem Ordner ohne Git, bei losgelöstem `HEAD` (kein Zweig) und bei einem Commit ohne Tag. CodeSkimr liest diese Namen nur und ändert nichts im Repository. Eine Zeile klappt auf zu den Sprachen, den Scans, die den Snapshot erzeugt und bestätigt haben, und der Zeit je Teilschritt des Speicherns. Die Version des Programms, das den Snapshot gemacht hat, steht dort als gelbes Etikett, wenn es nicht das laufende ist, weil seine Ergebnisse von einem neuen Scan abweichen können. Mit dem Schalter „Nur zwischendurch“ in der Filterzeile der Ansicht „Änderung“ lassen sich bei mehreren neueren Snapshots nur die Symbole zeigen, die allein ein älterer von ihnen hat.

Haken Sie zwei Snapshots an und drücken Sie „Gewählte vergleichen“, um sie in der Ansicht „Änderung“ zu vergleichen; „Mit aktuellem vergleichen“ tut das für einen Snapshot.

Über der Liste benennt **„Änderung seit“** die Basis durch einen Tag, einen Commit (ganz oder den Anfang des Hashes, mindestens sieben Zeichen) oder einen Zweig. Das Feld schlägt die Tags, Commits und Zweige der gespeicherten Snapshots vor; Sie können auch einen Namen eintippen, der nie gescannt wurde. „Änderung anzeigen“ öffnet die Ansicht „Änderung“ mit dem Snapshot des neuesten Scans, der diesen Stand gelesen hat, als Basis und dem aktuellen Snapshot als Ziel. Ein Stand, den kein Scan gelesen hat, wird nicht geraten: Die Meldung sagt das und bietet **„Basis zuerst scannen“** (für Personen, die Scans starten dürfen) oder **„Anderen Stand wählen“** an. Der Scan läuft in einem eigenen Arbeitsordner, dauert etwa so lange wie ein erster Vollscan, zeigt seinen Fortschritt mit der Schaltfläche **„Beenden“** und nennt danach den gelesenen Commit, mit den Schaltflächen **„Änderung anzeigen“** und **„Basis-Scans löschen“**. Ein solcher Basis-Scan erscheint nur im Vergleich und in der Liste **Gespeicherte Snapshots**, mit der Marke **„Basis“**; es bleiben höchstens drei erhalten, und **„Basis-Scans löschen“** über der Liste entfernt alle. Verlauf, Trends und Explorer bleiben, wie sie sind. Passt ein Commit-Anfang auf mehrere Commits, werden mehr Zeichen verlangt. Den Anfang eines Hashs findet CodeSkimr nur, wenn der Klon des Projekts den Commit schon hat; beim Remote kann es einen Commit nicht über den Hash-Anfang erfragen. Für einen Commit, der im Klon fehlt, geben Sie den ganzen Hash, einen Tag oder einen Zweig an. Auf der Kommandozeile tut `codeskimr change --base tag:v1.0` (auch `commit:` und `branch:`) das Gleiche.

## ABAP-Projekte (abapGit)

CodeSkimr liest ABAP aus **abapGit**-Repositories: einem Ordner oder Git-Repository, das im Wurzelordner die Datei `.abapgit.xml` hat und die Objekte als Dateien unterhalb seines Startordners. Sie legen es an wie jedes andere Projekt; es muss nichts Zusätzliches eingestellt werden. ABAP gehört zur _Basisstufe_: Klassen, Schnittstellen, Methoden, Funktionen, Formulare und Module mit Position, Größe, Codezeilen und Komplexität sowie Aufrufe über den Namen. Es gibt keine Dokumentationskommentare und keine Sichtbarkeit, und die Verwendungen sind weniger genau als in der vollen Stufe (siehe [Übersicht](index.md)).

![Das Fenster „Neues Projekt“ erkennt ein abapGit-Repository](../../screenshots/abapgit/abapgit-new-project-petrol.png)

- **Vor dem Anlegen.** Hat der Ordner, den Sie im Fenster „Neues Projekt“ eintippen, eine `.abapgit.xml`, sagt ein Hinweis, dass es ein abapGit-Repository ist, wie viele Objekte und Pakete es enthält, unterhalb welches Ordners und mit welcher Ordnerlogik. Der Hinweis sperrt nichts; bei einer Git-Adresse erscheint er nicht.
- **Was aus `.abapgit.xml` gelesen wird.** `STARTING_FOLDER` (Standard `/src/`) ist der Ordner, unter dem die Objekte liegen, und `FOLDER_LOGIC` (`PREFIX` oder `FULL`) bestimmt, wie sich das Paket eines Objekts aus seinem Ordner ergibt. Ohne lesbare Einstellungen gelten die Standardwerte, und die Karte sagt es.
- **Welche Dateien zählen.** Ein Dateiname hat die Form `<Objekt>.<Typ>.<Teil>.abap`, etwa `zcl_a.clas.abap`, `zif_a.intf.abap` oder `zlog.fugr.saplzlog.abap`. Die `.abap`-Dateien sind Code. Die `.xml`-Dateien sind Metadaten und werden nicht als Sprache gelesen. `*.testclasses.abap` sind die lokalen Testklassen und zählen als Testdateien.
- **Namen in Kleinbuchstaben.** ABAP unterscheidet Groß- und Kleinschreibung nicht, darum schreibt CodeSkimr alle Namen klein, so wie abapGit es in den Dateinamen tut. Methoden stehen als `zcl_box=>run`.

![Der Reiter „Umfang“ mit der Karte des abapGit-Repositorys](../../screenshots/abapgit/abapgit-scope-petrol.png)

Die Karte oben im Reiter **Umfang** nennt den Startordner, die Ordnerlogik, die Zahl der Pakete und der Dateien mit Quelltext sowie die Objekte je Typ (`CLAS`, `INTF`, `PROG` und so weiter) mit ihrer Anzahl. Sie sagt auch, was ABAP noch nicht kann.

![Der Explorer zeigt die Pakete des Repositorys](../../screenshots/abapgit/abapgit-explorer-petrol.png)

Im Explorer sind die erste Ebene des Baums die **Pakete** (die Ordner der Dateien unterhalb des Startordners, also ist `src/zfoo/zbar` das Paket `zfoo.zbar`), darunter Klasse oder Schnittstelle, dann Methode. Eine Datei direkt im Startordner gehört zu einem Paket ohne Namen. Nur der Explorer zeigt die Ordner als Pakete; Abhängigkeitskarte, Schichten und Regeln benutzen weiter die qualifizierten Namen.

**Was noch nicht gefunden wird.** Verweise werden nur über den Namen gefunden: `PERFORM name`, `CALL METHOD x=>name` und `name( ... )`. `CALL FUNCTION 'NAME'`, `SUBMIT` und `INCLUDE` werden nicht gefunden, und über Typen wird nichts aufgelöst. Die Verwendungsliste eines ABAP-Symbols kann deshalb unvollständig sein.

![Ein Ordner mit ABAP-Dateien, aber ohne .abapgit.xml](../../screenshots/abapgit/abapgit-missed-petrol.png)

Hat ein Ordner ABAP-Dateien, aber keine `.abapgit.xml` (und keine Objekte unter `src/`), sagt der Reiter **Umfang**, dass kein abapGit-Aufbau erkannt wurde. Die Dateien werden wie gewohnt gelesen und der Explorer zeigt den Ordner jeder Datei als ihr Paket, aber Startordner und Ordnerlogik werden nicht angewendet.

## Snapshots und die Größe der Datei

Jeder volle Scan schreibt eine ganze Kopie der Fakten in die Datei des Projekts. Die Datei wächst also mit der Zahl der Snapshots (bei einem großen Projekt mehrere Gigabyte je Kopie).

### Wer Snapshots löscht

Keine Zahl begrenzt die Snapshots: CodeSkimr löscht nie von selbst einen Snapshot. Jeder Snapshot bleibt, bis Sie ihn in der Liste **Gespeicherte Snapshots** im Reiter **Scan** löschen (Zeilen anhaken, dann **Ausgewählte löschen**). Der neueste Snapshot lässt sich nicht löschen. Eine Zahl, die eine ältere Version gespeichert hat (`snapshots.retention_count`, `snapshots.retention_max` oder die Zahl eines Projekts), wird ignoriert und löscht nichts.

- Ist die Datei eines Projekts größer als `snapshots.warn_size_mb` (standardmäßig 2048 MB), warnt der Reiter **Scan** mit der Größe und der Grenze.
- Im Reiter **Scan** öffnet der Knopf **Einstellungen** (neben **Neuer Scan**) ein Fenster mit dem Abschnitt **Letzte Scans und Snapshots**. Auf der Konsole geht es mit `codeskimr retention`.
- Die Liste **Letzte Scans** behält die neuesten Scans des Projekts, `scans.recent_count` davon (standardmäßig 5), und nie mehr, auch wenn ein Scan etwas geändert hat. Die Snapshots sind davon unabhängig. Die Zahl stellen Sie im selben Fenster ein (**So viele letzte Scans in der Liste behalten**) oder mit `codeskimr retention --recent N`. Sie wird sofort gespeichert, und der nächste Scan kürzt die Liste.

### Releases

Ein Release ist ein Snapshot mit einem Namen, zum Beispiel `v2.3.0`. Sie legen ihn an, wenn eine Version fertig ist, und können ihn später mit einem anderen Release, mit einem Snapshot oder mit mehreren Snapshots vergleichen. Ein Release ist keine Kopie: Es ist der ganze Stand des Projekts bei diesem Scan, und es bleibt, bis Sie es von Hand löschen.

![Die Liste der Releases im Reiter Scan](../../screenshots/release-scans/releases-petrol.png)

- **Release aus einem Snapshot machen.** In der Liste **Gespeicherte Snapshots** in der Zeile **Release machen** drücken, den Namen und, wenn Sie möchten, eine Notiz eintippen. Das geht schnell, ist aber nur richtig, wenn der Snapshot ein voller Scan des gemeinten Stands war; der Dialog warnt, wenn es ein inkrementeller war.
- **Release scannen.** **Release-Scan erstellen** im Reiter **Scan** scannt den ganzen aktuellen Stand neu und benennt das Ergebnis. Das ist der empfohlene Weg. Ist Ihr Projekt ein Git-Repository, schlägt der Dialog das Tag des gescannten Commits als Namen vor.
- **Namen sind eindeutig** in einem Projekt. Ein Name, den ein anderer Snapshot hat, wird abgelehnt, bevor ein Scan beginnt.
- **Vergleichen.** In der Liste **Releases** öffnet **Vergleichen** die Ansicht **Änderung** mit dem Release als Ziel und dem Release davor als Basis. In der Ansicht **Änderung** zeigen die Auswahlfelder für Basis und Ziel eine Gruppe **Releases** über der Gruppe **Snapshots**, und ein Release ist in der Zeitleiste eine Raute. Bei mehreren Snapshots gegen ein Release ist der älteste angehakte Stand die Basis, wie bei Snapshots.
- **Namen abnehmen** macht aus dem Release wieder einen gewöhnlichen Snapshot; der Snapshot bleibt.
- **Löschen** fragt nach dem Namen: Tippen Sie ihn genau ein, dann wird der Knopf aktiv. Die Liste **Gespeicherte Snapshots** löscht nie ein Release. Der neueste Snapshot lässt sich nicht löschen, auch nicht als Release; nehmen Sie stattdessen den Namen ab.
- **Auf der Konsole** nimmt `codeskimr change --base release:v2.3.0` (und `compare`) ein Release als älteren Stand, wie `tag:`, `commit:` und `branch:`. Agenten geben `since: "release:v2.3.0"` an `impact_of_diff`. Releases benennen und löschen können Agenten nicht.

### Die Datei verkleinern

Gelöschte Snapshots lassen freien Platz in der Datei, den die nächsten Scans wieder nutzen. Die Datei selbst wird aber nicht kleiner.

**Datei verkleinern** in der Speicherbelegung der Datenbank (Projektseite, Karte **Datenbank**) oder `codeskimr compact` schreibt die Datei ohne den freien Platz neu. Dafür brauchen Sie freien Plattenplatz von etwa dem Doppelten des belegten Platzes plus 1 GiB, und es geht nicht, solange ein Scan des Projekts läuft.

Nach jedem Scan schneidet CodeSkimr außerdem das Schreibprotokoll neben der Datei (die `-wal`-Datei) ab, damit es nicht groß bleibt.

### Auf der Konsole ansehen

| Befehl                          | Zeigt                                                                                                                                                                                                                                                                                                                                                             |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `codeskimr snapshots [Projekt]` | die behaltenen Snapshots, neueste zuerst, mit der Nummer (die `codeskimr change --base` und `--target` nehmen), der Zeit, der Art, den Dateien und Symbolen, der Zahl der bestätigenden Scans, dem Commit, dem Zweig und dem Tag, darunter je Snapshot die Sprachen und die Zeit je Speicherschritt. `--json` gibt dasselbe wie der REST-Befehl `snapshots.list`. |
| `codeskimr db-sizes [Projekt]`  | was der Dialog „Speicherbelegung“ zeigt: wie viel der Datei belegt und frei ist, dann jede Tabelle und jeden Index mit Größe, ungenutztem Platz und Zellen, die größten zuerst. Der Befehl liest jede Seite und braucht bei einer großen Datei Minuten.                                                                                                           |

## Dateien mit Syntaxfehlern

Die Seite **Syntaxfehler** (Punkt in der linken Leiste) listet die Dateien, die der Parser des neuesten Snapshots mit Fehlern gelesen hat (`PRS-103`). Symbole und Verwendungen nach dem Fehler können fehlen; der Rest des Projekts wird vollständig gescannt.

Eine bekannte Grenze der TypeScript- und TSX-Grammatik: Sie liest `import(...)` in den Typargumenten eines Aufrufs nicht (`f<typeof import("./c")>()`, `f<import("./c").T>()`) und meldet dort einen Syntaxfehler, obwohl der Code gültig ist. Die Datei bleibt im Ergebnis, nur Symbole nach der Stelle können fehlen. Abhilfe: einen Typ-Alias bilden (`type C = typeof import("./c");`) und ihn als Typargument verwenden.

Jede Zeile zeigt:

- Datei, Sprache, Zeilen und das erste Symbol,
- das **Problem**: die Zeile, den Text „Erwartet `x`“ oder „Unerwartet `x`“ (der Tooltip nennt die Spalte) und die Codezeile mit Syntax-Farben.

Weitere Hinweise zur Seite:

- Eine Datei mit weiteren Problemen hat einen Chip „+n“, der die übrigen zeigt oder verbirgt, die der Scan behalten hat.
- Bei einem Scan von vor dieser Aufzeichnung sagt die Zeile, dass die Stelle nicht gespeichert ist; ein neuer Scan der Datei zeigt sie.
- Der Knopf am Zeilenende (eine schmale Spalte) öffnet die Datei im Editor der Einstellungen an der Zeile des ersten Problems. Der Name des ersten Symbols öffnet es im Explorer.
- Auf der Konsole zeigt `codeskimr syntax-errors` dasselbe.

## Während ein Scan läuft

Ein Scan eines Projekts, ob im Browser, in einer Konsole, im Watch-Modus oder durch einen Agenten, hält die Datenbank des Projekts eine Weile besetzt. Solange sind die Knöpfe, die dort schreiben, ausgegraut, und der Tooltip sagt „Während des Scans nicht möglich.“: Notizen und Aufgaben anlegen, ändern, löschen und abhaken, ein Symbol als kritisch markieren, Hinweise verwerfen und das Projekt umbenennen. Ein Projekt entfernen geht nicht, solange ein Scan eines anderen Programms läuft. Die Statistik lädt in dieser Zeit nicht; der Bildschirm sagt das und lädt von selbst, sobald der Scan endet. Alles, was nur liest, etwa Explorer, Suche und Verwendungen, funktioniert weiter.

## Wenn ein Scan endet, während eine Ansicht offen ist

Die Ansichten, die Sie offen haben, folgen einem Scan von selbst, egal ob er im Browser, auf der Konsole oder über einen Agenten lief. Was sich geändert hat, leuchtet kurz auf, damit Sie auf einen Blick sehen, was der Scan getan hat. Dabei bewegt sich nichts: Kein Abstand, keine Ausrichtung und keine Spaltenbreite ändert sich.

### So öffnen

Es gibt nichts zu öffnen. Es wirkt im Explorer, in der Änderungsansicht, im Symbolvergleich, in der Statistik, in der Abhängigkeitskarte, bei den Brücken, im Drift, bei den Regeln und bei den Verwendungen. Der Schalter steht unter „Einstellungen“, Reiter „Aussehen“, im Feld „Änderungen nach einem Scan“.

### Bedienung

- **Schalter „Änderungen eines Scans markieren“**: standardmäßig an. Aus lesen die Ansichten trotzdem neu, sie malen nur keine Markierungen. Die Wahl bleibt in diesem Browser gespeichert, wie das Farbschema.
- **Ein Klick auf einen markierten Eintrag** nimmt seine Markierung weg.
- **Die Ansicht verlassen** nimmt alle Markierungen dieser Ansicht weg, damit keine andere Ansicht den Scan verpasst zu haben scheint.
- **Offene Fenster**: Solange ein Fenster offen ist, zum Beispiel zum Bearbeiten einer Regel, wartet die Ansicht und liest erst nach dem Schließen neu.

### Was Sie ablesen können

| Frage                                                    | Antwort                                                                                                                               |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Was bedeutet eine grüne Markierung?                      | Der Eintrag ist neu: ein Typ, eine Codezeile, ein Kasten, eine Verbindung oder eine Zeile einer Rangliste.                            |
| Was bedeutet eine gelbe Markierung?                      | Der Eintrag hat sich geändert: andere Kennzahlen, anderer Text.                                                                       |
| Was bedeutet eine rote, blasse Markierung?               | Der Eintrag ist weg. Der Explorer lässt entfernte Typen an ihrem Platz, bis Sie die Ansicht verlassen.                                |
| Warum leuchtet nichts einzeln, obwohl viel geändert ist? | Ein Scan, der sehr viel geändert hat, markiert nichts einzeln, damit Markierungen aussagekräftig bleiben.                             |
| Warum liest die Seite Konventionen nicht von selbst neu? | Ihre Prüfung ist aufwendig. Die Seite sagt „Geprüft um …, vor dem letzten Scan“, wenn sich die Dateien seither geändert haben können. |

### Beispiel

Sie arbeiten im Explorer, während ein Agent das Projekt über MCP scannt. Wenn der Scan endet, lesen der Baum und der offene Code ohne Aufblitzen neu. Eine neue Klasse und die geänderten Zeilen der offenen Methode leuchten kurz, ein Balken am Rand bleibt, bis Sie die Klasse anklicken oder die Ansicht verlassen.
