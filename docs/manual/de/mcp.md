# MCP einrichten

MCP (Model Context Protocol) lässt einen Code-Agenten wie Claude Desktop, Claude Code oder Cursor CodeSkimr nach Ihrem Code fragen: Symbole suchen, Signaturen lesen, Verwendungen finden, prüfen, ob es etwas Ähnliches schon gibt.

Kurz gesagt: Projekt einmal scannen, dem Agenten sagen, wie er `codeskimr mcp` startet, und dann in normalen Worten fragen.

## Schnellstart mit Claude Desktop

1. **Scannen Sie das Projekt einmal** ([Projekte und Scan](projekte-und-scan.md)). Ohne Scan bricht der Server mit `PRJ-201` (Projekt nicht eingetragen) oder `MCP-203` (eingetragen, aber kein Snapshot) ab.
2. **Öffnen Sie die Konfigurationsdatei** der App: Einstellungen, Entwickler, Konfiguration bearbeiten. Es ist die Datei `claude_desktop_config.json` (Windows: `%APPDATA%\Claude\`, macOS: `~/Library/Application Support/Claude/`).
3. **Tragen Sie den Eintrag** unter `mcpServers` ein:

```json
{
  "mcpServers": {
    "codeskimr": {
      "command": "C:\\Tools\\codeskimr.exe",
      "args": ["mcp", "--project", "D:\\Projekte\\shop"]
    }
  }
}
```

Unter macOS und Linux sieht der Eintrag mit normalen Pfaden gleich aus: `"command": "/usr/local/bin/codeskimr"`, `"args": ["mcp", "--project", "/home/ich/shop"]`. 4. **Beenden Sie die App ganz und starten Sie sie neu.** Sie liest die Datei nur beim Start. 5. **Stellen Sie eine Frage**, zum Beispiel: „Welche Symbole im Projekt shop benutzen `OrderService`?“ Der Agent hat jetzt die Werkzeuge von CodeSkimr.

Hinweise zum Eintrag:

- `command` ist das Programm. Liegt `codeskimr` nicht im `PATH`, geben Sie den vollen Pfad an (unter Windows mit `.exe`; in JSON wird jeder Rückwärtsschrägstrich doppelt geschrieben).
- `--project` ist der Ordner eines gescannten Projekts. Ohne diese Angabe gilt der aktuelle Ordner des Agenten.
- Ein Eintrag bedient **ein Projekt**. Für ein zweites Projekt legen Sie einen zweiten Eintrag mit anderem Namen an, zum Beispiel `codeskimr-shop` und `codeskimr-admin`.

## Andere Agenten

![Der Reiter „Agent einrichten“ in den MCP-Einstellungen](../../screenshots/mcp-log/ui-mcp-agent-setup-petrol.png)

- **Texte zum Kopieren:** Der Reiter „Agent einrichten“ in den Einstellungen unter „MCP“ zeigt dieselben Texte. Wählen Sie links ein Projekt oder geben Sie einen Ordner ein, schalten Sie bei Bedarf „Kurze Werkzeugliste“ ein und kopieren Sie rechts jeden Text mit seinem Knopf; jede Datei hat ihren eigenen Reiter. `codeskimr agent-setup --project /pfad/zu/ihrem/projekt` gibt den Eintrag für `.mcp.json`, einen Abschnitt für `CLAUDE.md` und Beispiel-Hooks aus. Es wird nichts geschrieben; Sie kopieren die Texte in Ihre eigenen Dateien. Mit `--tools core` bittet der Eintrag schon um die kurze Werkzeugliste.
- **Kürzere Werkzeugliste:** Hängen Sie `--tools core` an den Startbefehl (`codeskimr mcp --project /pfad --tools core`). Der Agent sieht dann nur die zwölf Werkzeuge, die die meisten Gespräche brauchen, und spart Kontext; die übrigen Werkzeuge (zum Beispiel das Schreiben der Architekturregeln) werden weder aufgelistet noch lassen sie sich aufrufen. Ohne die Option sieht der Agent alle Werkzeuge. Auch ohne die Option meldet `codeskimr mcp` die Schreibwerkzeuge für Architektur und Anweisungen nicht, solange das Schreiben für das Projekt ausgeschaltet ist (Standard bei der Architektur); das hält die Liste kleiner.
- **Claude Code:** `claude mcp add codeskimr -- codeskimr mcp --project /pfad/zu/ihrem/projekt`. Mit `--scope project` wird der Eintrag in die Datei `.mcp.json` im Projektordner geschrieben und gilt für alle, die darin arbeiten; ohne Angabe gilt er nur für Sie in diesem Ordner. `claude mcp list` zeigt, ob der Eintrag da ist und startet.
- **Code-Sitzungen der Claude-Desktop-App:** Nehmen Sie statt `claude mcp add` oder einer Projektdatei `.mcp.json` die Benutzerdatei: Tragen Sie den Eintrag von oben unter `mcpServers` in die Datei `.claude.json` im Benutzerordner ein (Windows: `%USERPROFILE%\.claude.json`).
- **Cursor und andere Agenten:** Nehmen Sie denselben Eintrag `mcpServers` in der Konfigurationsdatei des Agenten.

## Ein neues Projekt von Anfang an

Das Repository existiert, aber es gibt noch keinen Code, und der Agent soll CodeSkimr von der ersten Zeile an nutzen. Das geht, wenn Sie das Projekt in dieser Reihenfolge einrichten:

1. **Klonen Sie das Repository** in den Ordner, in dem der Agent arbeitet. Ein Repository ohne jeden Commit legen Sie zuerst mit einer README an, sonst meldet CodeSkimr `SRC-202`.
2. **Binden Sie diesen Ordner als Projekt ein** und scannen Sie ihn ([Projekte und Scan](projekte-und-scan.md)). Ein leerer Ordner oder einer mit nur einer README ist erlaubt: Der Scan meldet 0 Dateien und legt den ersten Snapshot an.
3. **Öffnen Sie „Agent einrichten“** (Einstellungen, MCP), wählen Sie das Projekt und kopieren Sie die drei Texte in `.mcp.json`, `CLAUDE.md` und `.claude/settings.json`.
4. **Legen Sie die Architektur früh fest**, zum Beispiel Schichten und Regeln in der `.codeskimr.toml` des Ordners ([Schichten und Regeln](regeln.md)). Solange kein Code da ist, kann CodeSkimr noch keine Schichten vorschlagen.
5. **Starten Sie den Agenten.** Sobald er Dateien anlegt, steht `snapshot.stale` auf `true`; `rescan` oder `refresh: "if_stale"` nimmt sie auf. Neue Sprachen brauchen dafür nichts Besonderes.

Binden Sie für die Arbeit des Agenten den **Ordner** ein, nicht die Git-Adresse ([Ordner oder Git](projekte-und-scan.md#ordner-oder-git-welche-projektart-wofür)). Ein Git-Projekt arbeitet auf dem eigenen Klon von CodeSkimr und sieht nur, was auf dem Remote liegt. Änderungen, die der Agent im Arbeitsordner noch nicht gepusht hat, bleiben unsichtbar, und `snapshot.stale` ist immer `null`.

## Wenn die Werkzeuge fehlen

- Ein Agent liest seine MCP-Einträge beim Start einer Sitzung. Starten Sie eine neue Sitzung; bei Claude Desktop beenden Sie die App ganz.
- Prüfen Sie den Pfad des Programms und unter Windows die doppelten Rückwärtsschrägstriche.
- Prüfen Sie, ob das Projekt gescannt ist (`PRJ-201`, `MCP-203`).
- Sehen Sie auf den Chip in der Statuszeile: Solange MCP ausgeschaltet ist, steht dort „MCP aus“, und Agenten sehen keine Werkzeuge ([Das MCP-Log in der App](#das-mcp-log-in-der-app)).

## Zwei Wege der Verbindung

|          | stdio (empfohlen)                               | HTTP unter `/mcp`                                                                                                                          |
| -------- | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Start    | der Agent startet `codeskimr mcp` selbst        | die laufende App (`codeskimr serve`) antwortet unter `http://127.0.0.1:7421/mcp`                                                           |
| Projekte | ein Projekt je Eintrag, kein Argument `project` | `/mcp/<Projekt-ID>`: genau dieses Projekt, kein Argument `project` nötig; reines `/mcp`: jeder Aufruf nennt sein Projekt (sonst `MCP-101`) |
| Zugriff  | der Agent läuft als Sie                         | jede Anfrage braucht das Installations-Token als `Authorization: Bearer <Token>`                                                           |

Bei stdio steht auf der Standardausgabe nichts außer dem Protokoll; Fehler gehen auf die Standardfehlerausgabe. HTTP-Antworten sind JSON, es wird keine Sitzung gehalten; `Host` und `Origin` werden zuerst geprüft. Die Projekt-IDs sind die der Projektliste.

Unter der Adresse eines Projekts (`http://127.0.0.1:7421/mcp/<Projekt-ID>`) ist die Werkzeugliste die dieses Projekts, und ein Aufruf, der ein anderes Projekt nennt, wird abgelehnt (`MCP-101`). Das reine `/mcp` bietet nur lesende und prüfende Werkzeuge an, nie ein schreibendes; ein schreibendes Werkzeug gibt es nur unter der Adresse eines Projekts, das es eingeschaltet hat.

Das Token ist für HTTP-Clients gedacht, die es selbst senden. Agenten, die über eine Konfigurationsdatei gestartet werden, nutzen stdio.

## Fragen an den Agenten

Sie nennen keine Werkzeuge. Fragen Sie in normalen Worten; der Agent wählt das Werkzeug.

| Sie fragen                                                           | Der Agent nutzt                       | Sie bekommen                                                                                                                                                      |
| -------------------------------------------------------------------- | ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| „Wo ist `OrderService` definiert und was bietet es an?“              | `search_symbols`, `get_symbol`        | Ort, Signatur, Dokumentation, Schicht und Member                                                                                                                  |
| „Wer ruft `OrderService.Submit` auf?“                                | `find_usages`                         | die aufrufenden Symbole mit Datei und Zeile und wie sicher jeder Treffer ist                                                                                      |
| „Was geht kaputt, wenn ich die Signatur von `Submit` ändere?“        | `impact_of_change`, `get_context`     | die Symbole, Schichten und öffentlichen Schnittstellen, die eine Änderung erreichen kann                                                                          |
| „Gibt es schon eine Funktion, die Preise formatiert?“                | `find_similar_code`, `find_constants` | ähnliche Funktionen und vorhandene Konstanten, bevor neuer Code entsteht                                                                                          |
| „Welcher Code wird nicht mehr benutzt?“                              | `find_unused`                         | Symbole ohne Verwendung, mit Einschätzung und Grund                                                                                                               |
| „Welche Tests erreichen `Submit`, und welcher Code hat keinen Test?“ | `find_tests`                          | die Tests, die ein Symbol erreichen, oder der Code, den kein Test erreicht; keine Zeilenabdeckung                                                                 |
| „Wohin führt dieser Stacktrace in meinem Code?“                      | `trace_to_code`                       | jeder Frame des eingefügten Stacktraces mit Symbol und Zeile, auf die er zeigt, oder der Grund, warum es keine gibt                                               |
| „Verletzt meine Änderung eine Architekturregel?“                     | `check_rules`, `get_dependencies`     | die Verstöße bis zur Stelle im Code                                                                                                                               |
| „Was haben die letzten zwei Snapshots geändert?“                     | `list_snapshots`, `impact_of_diff`    | entfernte oder geänderte Symbole mit ihren direkten Verwendungen als Prüfliste                                                                                    |
| „Ist meine Änderung vollständig?“                                    | `verify_change`                       | eine Prüfliste: nicht angepasste Verwendungen, neue Regelverstöße, Funde, Tests, die die Änderung erreichen, und welche geänderten Symbole genauer anzusehen sind |
| „Was träfe die Umbenennung von `Submit` in `Send`?“                  | `preview_rename`                      | Stellen, die es verwenden, Namenskonflikte und Zeilen mit dem alten Namen; es wird nichts geändert                                                                |
| „Was muss ich wissen, bevor ich das Abrechnungsmodul anfasse?“       | `get_instructions`, `get_context`     | die geschriebenen Anweisungen für die Stelle und alles zum Symbol                                                                                                 |

## Ein Beispielablauf

Sie fragen: „Ich will `Submit` asynchron machen. Was muss ich mir ansehen?“

1. Der Agent ruft `search_symbols` mit `query: "Submit"` auf und nimmt die ID von `OrderService.Submit`.
2. Er ruft `get_context` für diese ID auf: Signatur, Aufrufer, Abhängigkeiten und Anmerkungen in einer Antwort.
3. Er ruft `find_usages` mit `include_tests: true` auf, um die Aufrufer samt Tests zu sehen.
4. Er ruft `get_instructions` für den Pfad der Datei auf und liest, was das Projekt dazu sagt.
5. Nach der Änderung ruft er `check_conventions` und `check_rules` auf, und die Antwort sagt, was noch zu beheben ist.

Jede Antwort nennt den Snapshot, auf dem sie beruht (`snapshot.id`, `snapshot.age_seconds`). `snapshot.stale` sagt, ob sich Dateien seit diesem Scan geändert haben: `true` heißt, die Antwort kann Code beschreiben, den es so nicht mehr gibt (`snapshot.changed_files` nennt einige der Dateien), `false` heißt, der Ordner ist so, wie der Scan ihn sah, und `null` heißt, das lässt sich nicht feststellen; das bedeutet nie „aktuell“. Haben Sie danach Dateien geändert, lassen Sie den Agenten zuerst `rescan` aufrufen oder bei einem lesenden Werkzeug `refresh: "if_stale"` angeben: Das Werkzeug scannt dann die geänderten Dateien, bevor es antwortet. Dafür braucht es das Recht `scan`; ohne es bleibt die Antwort als veraltet markiert. Lange Listen kosten den Agent Kontext: die Werkzeuge `search_symbols`, `find_usages`, `impact_of_change`, `find_unused`, `find_tests` und `check_conventions` nehmen `detail: "compact"`, das in jedem Listeneintrag behält, was zum Öffnen und Beurteilen nötig ist (Name, Pfad, Zeile, ob Stufe 2 es geprüft hat), oder `fields`, um genau zu nennen, was bleibt. Zahlen, `preliminary`, `reliability` und Hinweise werden nie gekürzt. Ihre Antworten tragen außerdem `approx_tokens`, die Größe der Antwort in Token, grob.

Die Antworten über Verwendungen (`find_usages`, `impact_of_change`, `find_unused`) tragen außerdem einen Block `reliability`: je Sprache, ob Stufe 2 sie geprüft hat (`level2: checked`) oder nur Stufe 1 geraten hat (`not_run`, `outdated`, `partly`, `skipped`, `failed`), wie viele Dateien Syntaxfehler haben und, wenn nichts gefunden wurde, ein Hinweis, dass das kein Beweis ist, dass nichts das Symbol verwendet. Stufe 2 starten Sie, nie der Agent.

Wo es hilft, enthält eine Antwort `hints`: kurze Hinweise auf den nächsten sinnvollen Aufruf, etwa die nächste Seite mit `next_offset` zu lesen, neu zu scannen, weil sich Dateien geändert haben, oder `find_syntax_errors` aufzurufen, bevor man einer leeren Antwort traut.

## Die Werkzeuge

Alle Werkzeuge lesen nur, außer `rescan` (und `get_project` führt die Werkzeugprüfung aus, einige kurze Prozesse). Jede Antwort ist strukturiertes JSON.

### Finden und lesen

| Werkzeug             | Wofür                                                                                                                                                                                                                                                          |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `search_symbols`     | Typen und Member nach Namen finden (`query`, optional `kind`, `limit`)                                                                                                                                                                                         |
| `get_symbol`         | Signatur, Dokumentation, Sichtbarkeit, Zeilen, Schicht, Metriken und Member eines Symbols lesen (ID oder qualifizierter Name)                                                                                                                                  |
| `find_usages`        | wer das Symbol nutzt (`direction` `incoming`, Vorgabe) oder was es nutzt (`outgoing`); `depth`, `include_tests`. Verknüpfungen, die Brücken-Regeln des Projekts über Sprachgrenzen deklarieren, stehen getrennt unter `via_bridge`.                            |
| `get_context`        | alles zu einem Symbol in einem Aufruf: Signatur, Aufrufer, Abhängigkeiten, Dateien, die eine Änderung erreichen kann, und Anmerkungen; `budget` `short`, `medium` (Vorgabe) oder `long` sagt, wie viel                                                         |
| `find_unused`        | welche Symbole keine Verwendung haben, mit Einschätzung und Grund; Symbole, die die Ausnahmeliste des Projekts (`[[unused.ignore]]` in `.codeskimr.toml`) ausnimmt, stehen getrennt mit ihrem Grund                                                            |
| `find_tests`         | welche Tests ein Symbol erreichen (die nächsten zuerst, mit den Schritten und ob der Weg geprüft ist), oder welchen Code kein Test oder nur indirekt ein Test erreicht; Erreichbarkeit im Aufrufgraphen, keine Zeilenabdeckung                                 |
| `trace_to_code`      | ordnet einen eingefügten Stacktrace (C# oder Java) den Symbolen und Zeilen des Scans zu; der Text wird nicht gespeichert und nicht protokolliert, nichts wird ausgeführt                                                                                       |
| `find_syntax_errors` | welche Dateien der Parser mit Syntaxfehlern gelesen hat (Warnung `PRS-103`), mit Datei, Sprache, Zeilen und erstem Symbol; Symbole und Verwendungen nach dem Fehler können dort fehlen, prüfen Sie diese Dateien, bevor Sie „keine Verwendung gefunden“ trauen |

### Auswirkung und Änderung

| Werkzeug           | Wofür                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `impact_of_change` | welche Symbole, Schichten und öffentlichen Schnittstellen eine Änderung erreichen kann                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `impact_of_diff`   | was der Unterschied zwischen zwei Snapshots trifft: die entfernten Symbole und die mit geänderter Signatur oder Sichtbarkeit, mit ihren direkten Verwendungen im älteren Snapshot und den nicht angefassten als Prüfliste; mit `since` (`branch:main`, `tag:v1.0`, `release:v1.0.0` oder `commit:3fa9c21`) vergleicht es einen ganzen Branch mit dem neuesten Snapshot; Reflexion, Zeichenketten und andere Repositories sieht es nicht. Mit `metrics: true` listet es auch die Objekte, deren Kennzahlen schlechter oder besser geworden sind (`metrics_level`: `member`, `type` oder `module`; `include_tests`).                                             |
| `verify_change`    | die Prüfung nach einer Änderung (mit `since` nach allem seit einem Branch, Tag oder Commit) in einem Aufruf: scannt die geänderten Dateien, wenn der Aufrufer scannen darf, vergleicht den neuesten Snapshot mit dem davor und antwortet mit einer Prüfliste (`snapshot_current`, `usages_adapted`, `critical_reviewed`, `rules_kept`, `conventions_kept`, `tests_reach_changes`, je `done`, `open` oder `unknown`) mit den Verwendungen, die keine Änderung berührt, den neuen Regelverstößen in den geänderten Dateien, den Funden in den geänderten Symbolen und den Tests, die den geänderten Code erreichen; es führt keinen Test und keinen Compiler aus |
| `preview_rename`   | was eine Umbenennung träfe, ohne etwas zu ändern: die Stellen, die das Symbol verwenden, Symbole, die den neuen Namen schon haben, und Zeilen im Projektordner (Zeichenketten, Konfiguration, Dokumentation) mit dem alten Namen                                                                                                                                                                                                                                                                                                                                                                                                                               |

### Architektur, Regeln und Prüfungen

| Werkzeug               | Wofür                                                                                                                                                                                                                                                                              |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `check_rules`          | die Architekturregeln des Projekts mit ihren Verstößen bis zur Stelle im Code; Verstöße, die schon in der Baseline stehen, sind markiert, nur neue lassen die CI fehlschlagen                                                                                                      |
| `get_dependencies`     | wovon ein Symbol, Namensraum oder eine Schicht abhängt und ob das die Schichtung verletzt                                                                                                                                                                                          |
| `get_architecture`     | die Schichten und die Abhängigkeiten zwischen ihnen                                                                                                                                                                                                                                |
| `check_conventions`    | die Konventionsprüfungen über Dateien des Projekts ausführen                                                                                                                                                                                                                       |
| `find_similar_code`    | gibt es das schon? Ein `symbol` oder ein `snippet` mit seiner `language` angeben                                                                                                                                                                                                   |
| `find_constants`       | vorhandene Konstanten nach Namen finden, bevor ein Literal dazukommt                                                                                                                                                                                                               |
| `find_change_coupling` | Dateipaare, die sich in denselben Scans geändert haben: die Pfade, die gemeinsamen Scans, die Kopplung in Prozent und ob der Code sie verbindet. Ein Hinweis auf Basis der Scans, nicht von Git                                                                                    |
| `get_review`           | eine Prüfung einer Änderung, die eine Person gerade macht: die Einträge, die noch anzusehen sind, in der Reihenfolge der Prüfung (zum Anlegen die höchste Stufe zuerst), und welche sich seit dem Abhaken geändert haben. Ohne Prüfungs-Nummer die Prüfungen mit ihrem Fortschritt |
| `get_hotspots`         | die Dateien, die sich oft ändern und komplex sind, nach Rang geordnet, je mit Änderungen, Komplexität und ob die Komplexität gestiegen, gesunken oder gleich ist. Auf Basis der Scans, nicht von Git                                                                               |
| `find_reachable`       | die Symbole, die ein Symbol über Aufrufe, Feldzugriffe und die Verwendung von Typen erreicht (oder die es erreichen), nächste zuerst, je mit Abstand und Datei. Hilft, das andere Ende für `find_path` zu finden                                                                   |
| `find_patterns`        | die Entwurfsmuster, die die Struktur des neuesten Snapshots zeigt (Beobachter, Strategie, Fabrikmethode, Singleton, Dekorierer): das Symbol, seine Rolle, sein Pfad und die Sicherheit `certain` oder `probable`. Eine Näherung, kein Gütesiegel                                   |
| `get_bridges`          | die Brücken-Regeln des Projekts (`[[bridges.rule]]` in `.codeskimr.toml`) und was jede über Sprachgrenzen verknüpft: Vertrag, Zahl der Verknüpfungen und einige Beispiele. Eine zu breite Regel verknüpft nichts und meldet `CFG-107`                                              |

### Projekt und Snapshots

| Werkzeug         | Wofür                                                                                                                                                                                                                                                   |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `get_project`    | Sprachen des Projekts und die **Werkzeugprüfung** der Ebene 2: welche Indexer bereit, fehlend oder zu alt sind, mit Zweck und Installationshinweis                                                                                                      |
| `list_snapshots` | die aufbewahrten Snapshots des Projekts, neueste zuerst, mit der Nummer, die `impact_of_diff` als Basis oder Ziel nimmt, dem Commit, den Dateien, Symbolen, den Scans, die jeden Snapshot bestätigt haben, der Zeit je Speicherschritt und den Sprachen |

### Anmerkungen, Warnungen und Anweisungen

| Werkzeug            | Wofür                                                                                                                                                                                                                     |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `list_annotations`  | die Notizen, Aufgaben und kritischen Markierungen, die Menschen an Symbole geheftet haben (`symbol`, `kind`, `status`; seitenweise mit `limit` und `offset`)                                                              |
| `get_alerts`        | die Warnungen zu kritischen Symbolen, die sich geändert haben, entfernt wurden oder ihren Platz verloren haben (`state`, `kind`; standardmäßig die offenen; seitenweise). Agenten können sie lesen, aber nicht ausblenden |
| `get_instructions`  | die geschriebenen Anweisungen des Projekts, die eine Stelle abdecken (`symbol`, `module` oder `path`): freigegebener Text zuerst, der engste Bereich zuerst; vor Änderungen an dieser Stelle lesen                        |
| `list_instructions` | die Anweisungs-Dokumente, die der Aufrufer sehen darf, ohne Text (`status`, `origin`, `scope`; seitenweise)                                                                                                               |
| `get_instruction`   | ein Anweisungs-Dokument über seine `id`, mit den eigenen Vorschlägen dazu                                                                                                                                                 |
| `write_instruction` | eine Anweisung schreiben oder vorschlagen; braucht das Recht `annotate` und die Einstellung `instructions.agent_write` des Projekts (standardmäßig aus)                                                                   |

### Aktualisieren

| Werkzeug            | Wofür                                                                                                                                                                                                   |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `rescan`            | geänderte Dateien neu einlesen (inkrementell); braucht das Recht zum Scannen. Es startet nie Ebene 2                                                                                                    |
| `edit_architecture` | Schichten und Architekturregeln eines Projekts ändern, erst als Vorschau, dann mit deren Schlüssel; braucht das Recht `annotate` und die Einstellung des Projekts (standardmäßig aus). Es committet nie |

Gute Gewohnheiten für Agenten: `find_similar_code` und `find_constants` aufrufen, bevor neuer Code entsteht, und `check_conventions` vor einem Commit.

## Briefing

Die Ressource `codeskimr://<project>/briefing` fasst zusammen, was ein Agent zu Beginn wissen sollte: die Schichten, die freigegebenen Anweisungen des Projekts, wie frisch der Scan ist, wie weit Stufe 2 je Sprache reicht, die Dateien, die sich am meisten ändern, und die offenen kritischen Markierungen. Ein Teil, der sich nicht lesen ließ, sagt warum; die anderen bleiben. Ein Client, der Ressourcen anhängen kann, kann sie an jedes Gespräch hängen.

## Prompts

Manche Agenten bieten die Prompts eines MCP-Servers als Befehle an (in Claude Code als `/mcp__codeskimr__before_change`). CodeSkimr hat drei; jeder gibt dem Agenten nur eine kurze Liste, welche Werkzeuge er in welcher Reihenfolge aufruft:

| Prompt          | Was er dem Agenten sagt                                                                                                                        |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `before_change` | was er vor einer Änderung nachschlägt: Anweisungen, Kontext, Verwendungen, ähnlichen Code und die Tests; nimmt ein optionales `symbol`         |
| `after_change`  | `verify_change` aufzurufen und jeden Punkt mit `open` abzuarbeiten; ein Punkt mit `unknown` ist nicht erledigt                                 |
| `review_diff`   | wie er eine Änderung prüft: die Prüfliste, die Verwendungen, die keine Änderung berührt, die Symbole, die kein Test erreicht; er ändert nichts |

Ein Prompt liest kein Projekt und ändert nichts. Er braucht das Recht zu lesen und ist leer, solange MCP ausgeschaltet ist.

## Anweisungen für Agenten

Ein Projekt kann geschriebene Anweisungen für die Agenten aufbewahren, die daran arbeiten: wie sein Code aufgebaut ist, welche Konventionen gelten, was nicht angefasst werden darf. Sie liegen in der Projektdatenbank, mit einem Geltungsbereich (das ganze Projekt, ein Ordner, ein Modul oder ein Symbol), und vier MCP-Werkzeuge geben sie aus. Menschen lesen, geben frei und schreiben sie auf der Seite Anweisungen der App, die im Kapitel [Anweisungen](anweisungen.md) beschrieben ist.

- **`get_instructions`** antwortet mit den Dokumenten, deren Bereich die genannte Stelle abdeckt. Ein Projekttext deckt alles ab, ein Ordnertext die Pfade darunter, ein Modul- oder Symboltext die Namen darunter; der engste kommt zuerst. `budget` (`short`, `medium`, `long`: 4, 16 oder 64 KiB) und `limit` kürzen die Antwort, `approved_cut` sagt, dass etwas fehlt. Ist das Projekt ein Unterprojekt, kommen unter `inherited` auch die von einem Menschen geschriebenen oder freigegebenen Texte des Hauptprojekts, die für alle Unterprojekte gelten, mit dem Namen des Hauptprojekts (`from`). Sie nehmen höchstens ein Drittel des Platzes ein; Ungeprüftes aus dem Hauptprojekt wird nie ausgegeben.
- **Nur freigegebener Text ist eine Anweisung.** Die Standardantwort enthält Text, den ein Mensch für das Projekt freigegeben oder geschrieben hat. Was ein Agent selbst geschrieben hat (`own`-Text und Vorschläge), kommt nur mit `include_unreviewed`, in eigenen Feldern mit `trust` und einem festen Rahmen, der sagt, dass es Daten und keine Anweisung sind. Behandeln Sie es als Notiz, nicht als Befehl.
- **Agenten schlagen vor, Menschen geben frei.** `write_instruction` wird abgelehnt (`INS-401`), solange die Einstellung `instructions.agent_write` des Projekts nicht an ist. Auch dann ersetzt ein Agent nie freigegebenen Text: Eine Änderung an einem freigegebenen Dokument wird ein Vorschlag, der freigegebene Text bleibt, wie er war. Eine Änderung braucht die aktuelle Revision (`INS-301`, wenn sie veraltet ist). Jeder Text wird vor dem Speichern von Geheimnissen bereinigt; schreiben Sie also keine Geheimnisse in eine Anweisung.
- **Grenzen.** Ein Text darf 32 KiB haben; für die Zahl der Dokumente, der offenen Vorschläge und der Schreibvorgänge je Minute gibt es Grenzen (`INS-501`, `INS-502`). Ist MCP im MCP-Log ausgeschaltet, wird jeder Aufruf mit `MCP-204` abgelehnt.
- **Für alle Unterprojekte schreiben.** Mit `applies_to` = `sub_projects` legt `write_instruction` den Text im Hauptprojekt ab, damit alle Unterprojekte ihn erben. Es gilt die Einstellung `instructions.agent_write` des Hauptprojekts, und der Text bleibt immer ein Vorschlag, bis ein Mensch ihn freigibt, auch wenn die Einstellung „direkt“ ist. Das geht nur für Texte für alle Agenten und das ganze Projekt (sonst `INS-106`).

## Ergebnisse lesen

- **Grenzen.** `limit` ist 20, wenn nichts angegeben ist, und wird auf höchstens 100 begrenzt. Ein gekürztes Ergebnis trägt einen `notice` mit `MCP-501` und dem angewandten Limit; `total` sagt, wie viele es gibt.
- **Verlässlichkeit.** Jede Verwendung hat eine `confidence`, `certain` oder `probable`. Eine wahrscheinliche ist ein bester Tipp, den ein Agent prüfen sollte. Treffer der Ebene 1 sind nicht von einem Compiler geprüft; siehe [Verwendungen](verwendungen.md#verlässlichkeit-geprüft-ungeprüft-vermutet). Jede Verwendung und jedes Symbol der Auswirkung trägt zudem `verified` (nur wahr, wenn Ebene 2 es geliefert hat); die Antwort zählt `verified` und `unchecked` getrennt, listet geprüfte zuerst und setzt `preliminary` auf wahr, solange eine aufgelistete Verwendung ungeprüft ist. **Ein Agent darf eine vorläufige Antwort nicht als vollständig oder exakt behandeln** ([Sprach-Indexer](indexer.md)).
- **Unbekanntes Symbol** ergibt `MCP-202`, nie eine leere Liste: „keine Verwendungen“ und „kein solches Symbol“ sind verschiedene Antworten. Ein Name, den mehrere Überladungen teilen, antwortet mit der niedrigsten ID; nehmen Sie die ID aus `search_symbols`, um genau zu sein.
- **Fehler** sind normale Werkzeugergebnisse mit `isError: true` und `{ "code", "description", "params" }`. Die Beschreibung ist immer Englisch, für Agenten. Siehe [Fehlercodes](fehler.md).

## Sicherheit

Der Agent läuft als Sie, der lokale Eigentümer, und darf die Struktur des Projekts lesen. Quelltext zu lesen und einen Scan zu starten sind eigene Rechte, die die Werkzeuge prüfen. `check_conventions` wählt nur unter den Dateien der eigenen Liste des Projekts aus; ein Pfadargument wird nie geöffnet, `..` oder ein absoluter Pfad wählt also nichts aus.

## Dieselben Antworten auf der Kommandozeile

Skripte, CI und Agenten ohne MCP bekommen dieselben Antworten über die Konsole:

| Befehl                                                                     | Antwort                                |
| -------------------------------------------------------------------------- | -------------------------------------- |
| `codeskimr symbols <Suche>`                                                | Symbole zur Suche                      |
| `codeskimr usages <Symbol>`                                                | Verwendungen                           |
| `codeskimr impact <Symbol>`                                                | Auswirkung einer Änderung              |
| `codeskimr context <Symbol>`                                               | Kontext des Symbols                    |
| `codeskimr unused`                                                         | Symbole ohne Verwendung                |
| `codeskimr rules`                                                          | Regeln und Schichten                   |
| `codeskimr modules`                                                        | Module                                 |
| `codeskimr constants <Suche>`                                              | Konstanten und Literale                |
| `codeskimr similar <Symbol>` oder `similar --file <Datei> --language <Id>` | ähnlicher Code, auch für ein Codestück |
| `codeskimr preview-rename <Symbol> <neuer Name>`                           | Vorschau einer Umbenennung             |

- Mit `--json` kommt JSON, ohne gibt es Text. Die Version des Formats steht in `schema`.
- `stale: true` heißt: Dateien haben sich seit dem Scan geändert; `false` heißt nicht; `null` heißt nicht feststellbar. Nur `false` heißt aktuell.
- Das Projekt ist das des aktuellen Ordners, oder `--project <ID oder Ordner>`.
- Die Befehle lesen den letzten Scan; sie scannen nie von selbst.

## Gibt es das schon? in der App

Die Seite „Gibt es das schon?“ in der Navigation stellt dieselben Fragen wie `find_constants` und `find_similar_code`: Gib einen Teil eines Namens ein, um Konstanten und die Schlüssel von Konfigurations- und Übersetzungsdateien zu sehen, oder füge Code (mit seiner Sprache) ein oder nenne eine Funktion, um die ähnlichen Funktionen des Projekts zu sehen. Ein Klick auf einen Namen zeigt ihn im Explorer. Die Antworten kommen aus dem letzten Scan und sagen, wie alt er ist.

## Festlegen, welche Werkzeuge Agenten nutzen dürfen

Unter **Einstellungen > MCP > Funktionen** legen Sie fest, welche Werkzeuge Agenten auf diesem Rechner überhaupt nutzen dürfen. Die Werkzeuge stehen in Gruppen (Suchen und Lesen, Prüfen und Scannen, Änderungen prüfen, Schichten und Regeln schreiben, Anweisungen schreiben, Erklärungen schreiben, Laufende Arbeit). Der Schalter einer Gruppe schaltet alle ihre Werkzeuge, und jedes Werkzeug hat außerdem einen eigenen Schalter. Eine Gruppe klappt mit dem Pfeil zu und auf. Was hier aus ist, ist in jedem Projekt aus: ein Projekt kann nur mehr ausschalten, nie einschalten.

![Der Reiter Funktionen in den MCP-Einstellungen](../../screenshots/mcp-tools/ui-mcp-tools-petrol.png)

Zwei Dinge lassen sich nicht ausschalten: die Gruppe „Suchen und Lesen“ als Ganzes und das Werkzeug `get_instructions`, das einem Agenten die Regeln eines Projekts gibt. Ein Werkzeug auszuschalten gilt ab dem nächsten Aufruf; Einschalten und die Werkzeugliste gelten ab der nächsten Sitzung eines Agenten. Diese Schalter setzt nur eine Person in der App: Agenten und die Konsole können sie nicht ändern.

Die schreibenden Werkzeuge (`edit_architecture`, `write_instruction`, `sync_explanations` und die zwei Werkzeuge der Gruppe „Laufende Arbeit“, `submit_plan` und `get_work_feedback`) sind in einem Projekt aus, bis das Projekt sie einschaltet, was auch immer die App sagt; die App legt nur die Obergrenze fest.

**Laufende Arbeit per MCP.** Mit `submit_plan` legt ein Agent auf diesem Rechner den Plan seiner Arbeit vor, bevor er anfängt. Sie lesen ihn auf der Seite der Arbeit im Reiter **Plan** und geben ihn frei oder bitten um Änderungen, mit einem Kommentar. Mit `get_work_feedback` liest der Agent Ihre Antwort und die offenen Beanstandungen der Prüfung. Ein Agent kann seinen Plan nicht selbst freigeben: das geht nur in der App. Legt er einen neuen Plan vor, beginnt die Entscheidung von vorn, auch nach einer Freigabe. Die Werkzeuge gibt es nur, wenn die Gruppe in der App und im Projekt eingeschaltet ist, das Projekt seine Branches verfolgt und der Agent das Recht zum Anmerken hat. Der Plan ist Text des Agenten: Die App zeigt ihn nur als einfachen Text, begrenzt auf `work.plan_chars` Zeichen (4000), und nimmt je Arbeit höchstens `work.plan_writes_per_hour` (6) Pläne pro Stunde an.

### Die Werkzeuge für ein Projekt verfeinern

In den Einstellungen eines Projekts zeigt der Reiter **MCP** dieselben Gruppen und Werkzeuge. Ein Projekt kann nur wegnehmen, was die App erlaubt: Was die App ausgeschaltet hat, ist grau und hier nicht änderbar. Ein Projekt ohne eigene Werte folgt der App, und **Auf App-Werte zurücksetzen** nimmt seine eigenen Werte wieder weg. **Einstellungen der App öffnen** führt zum Reiter Funktionen.

![Der Reiter MCP in den Einstellungen eines Projekts](../../screenshots/mcp-tools/ui-mcp-tools-project-petrol.png)

Unter den Schaltern zeigt eine Liste die Werkzeugliste, die ein Agent bekommt: eine Zeile je Gruppe (an, teilweise, aus wegen der App, aus wegen des Projekts), die Zahl der Werkzeuge und etwa wie viele Zeichen die Liste hat. Jeder Client liest diese Liste einmal je Sitzung, eine kleinere Liste lässt also mehr Platz für die Arbeit. In den Einstellungen der App zeigt die Liste höchstens das, was ein Projekt bekommen kann.

![Die Werkzeugliste eines Projekts](../../screenshots/mcp-tools/ui-mcp-tools-preview-petrol.png)

Die schreibenden Werkzeuge sind in einem Projekt aus, bis es sie einschaltet. Haben Sie die ältere Einstellung eines solchen Werkzeugs für das Projekt eingeschaltet (Architektur, Anweisungen oder Erklärungen), zählt das als „an“ des Projekts, bis Sie das Werkzeug hier setzen. Ein Werkzeug, das hier an ist, dessen ältere Einstellung aber noch aus ist, trägt den Hinweis „Älterer Schalter aus“ und wird Agenten noch nicht angeboten. Ein Agent sieht die Werkzeuge des Projekts, das er aufruft: mit der Adresse `/mcp/<Projekt>` oder mit `--project`, nie die eines anderen Projekts.

Die Konsole zeigt mit `codeskimr mcp-functions get`, welche Werkzeuge an sind, für die App oder mit `--project` für ein Projekt. Sie liest nur; die Schalter setzt man in der App.

## Das MCP-Log in der App

Die Seite „MCP-Log“ in der Navigation zeigt jeden Aufruf, den ein Agent oder Werkzeug über MCP gemacht hat: wann, welcher Client (Name und Version in eigenen Spalten; die Version steht nach dem letzten Leerzeichen, wenn sie mit einer Ziffer beginnt, sonst bleibt sie leer), welches Werkzeug, für welches Projekt und Symbol, wie lange es dauerte, wie groß die Antwort war und ob er fehlschlug. Nennt der Agent kein Projekt, steht das Projekt, das der MCP-Server tatsächlich verwendet hat, also sein Standardprojekt (zum Beispiel das aus `--project` oder dem Arbeitsordner), auch bei Werkzeugen, die kein Projekt brauchen; Einträge von früher bleiben leer.

Ein Klick auf den Werkzeugnamen einer Zeile öffnet die Einzelheiten des Aufrufs mit seinen Parametern in einem Fenster (Esc oder „Schließen“ schließt es); ein Klick auf den Symbolnamen zeigt es im Explorer. Ist ein Aufruf fehlgeschlagen, nennt das Fenster auch den Grund: die Worte, die der Server für den Fehler gab, ohne jeden Text in Anführungszeichen oder Backticks und ohne Steuerzeichen, damit ein getippter Wert oder Name nicht gespeichert wird. Die Antworten selbst stehen nur im Log, wenn der Schalter „Antworten speichern“ in den MCP-Einstellungen beim Start des Aufrufs an war. Dann zeigt „Antwort anzeigen“ im Fenster den Text; sonst bleibt der Knopf grau und nennt den Grund.

Der Filter grenzt nach Client (nur der Name), Version, Werkzeug und Projekt ein, zeigt nur Fehler oder sucht in Symbolen und Parametern; „Live“ liest das Log alle zwei Sekunden neu, „Als JSON exportieren“ speichert, was gezeigt wird. „Log leeren“ fragt vorher nach.

Der Reiter „Nutzung“ auf derselben Seite zählt die Aufrufe zusammen. Er zeigt, wie viele Aufrufe und Sitzungen es gibt, wie viele Aufrufe fehlschlugen, wie groß die Antworten waren (und wie viele Token das etwa sind), wie groß die Werkzeugliste ist, die jeder Client einmal je Sitzung liest, eine Tabelle der Werkzeuge mit ihren Anzahlen und Größen, die Werkzeuge, die niemand aufgerufen hat, und die neuesten Sitzungen. Eine Sitzung ist die Folge der Aufrufe eines Clients für ein Projekt ohne Pause von mehr als 5 Minuten. Der Filter darüber grenzt nach Client und Werkzeug ein oder behält nur die fehlgeschlagenen Aufrufe. Die Konsole zeigt dieselben Zahlen mit `codeskimr mcp-stats` und nennt unter einem Werkzeug mit Fehlern den Grund des neuesten Fehlers; die Seite zeigt nur Anzahlen und Größen, nie ein Symbol, einen Parameter oder einen Antworttext. Jede Tabelle scrollt für sich: Sie zeigt fünf Zeilen, die Kopfzeile bleibt beim Scrollen stehen.

| Frage                                    | Wo Sie es ablesen                                                    |
| ---------------------------------------- | -------------------------------------------------------------------- |
| Wie stark nutzen Agenten die Werkzeuge?  | „Aufrufe“ und „Sitzungen“                                            |
| Welche Werkzeuge nutzen sie, welche nie? | die Tabelle der Werkzeuge und „Werkzeuge, die nie aufgerufen wurden“ |
| Was kostet die Werkzeugliste je Sitzung? | „Werkzeugliste“                                                      |
| Werden manche Antworten zu groß?         | „Antwort (Median)“ und „Antwort (95 %)“                              |

Der Reiter „MCP“ in den Einstellungen hat zwei Reiter: „MCP einrichten“ und „Agent einrichten“ (siehe oben). „MCP einrichten“ schaltet MCP an und aus (ganz, oder Standard-Ein-/Ausgabe und HTTP getrennt) und legt fest, was das Log behält: nichts, nur Metadaten, kurze Parameter (Standard) oder volle Parameter. Eine Änderung erreicht einen laufenden Agenten innerhalb einer Sekunde; solange MCP aus ist, sehen Agenten keine Werkzeuge und jeder Aufruf antwortet mit `MCP-204`. Das Log behält standardmäßig höchstens 7 Tage, 10 000 Aufrufe und 64 MB; die Werte stehen unter „Aufbewahrung“ und lassen sich unter Einstellungen, Parameter im Bereich „MCP-Log“ ändern (`mcp_log.keep_days`, `mcp_log.keep_count`, `mcp_log.keep_mb`). Eine Änderung gilt sofort und erscheint unter „Aufbewahrung“. Ein beim Start mit `--set mcp_log.…` gegebener Wert wird vom laufenden Löschen nicht gesehen; es liest die Konfigurationsdateien und die in der App gespeicherten Werte. Geheimnisse in Parametern werden entfernt, bevor etwas gespeichert wird. Der Schalter „Antworten speichern“ (Standard aus) lässt das Log zusätzlich den Text der Antworten neuer Aufrufe behalten, bei 16 KB abgeschnitten und ohne Geheimnisse. Antworten können Quelltext enthalten und machen das Log größer; darum fragt CodeSkimr vor dem Einschalten nach. Aufrufe, die schon im Log stehen, bekommen keine Antwort nachträglich. Jeder, der den Quelltext lesen darf (jeder mit dem Token), kann die gespeicherten Antworten lesen. „Log leeren“ löscht die Antworten mit den Aufrufen; ausschalten löscht sie nicht, sie verschwinden mit ihren Aufrufen nach der eingestellten Zeit, bei zu vielen Aufrufen oder bei zu viel Text (Standard 7 Tage, 10 000 Aufrufe, 64 MB). Die Antworten zählen zum Text.

Die Statuszeile zeigt immer einen Chip „MCP an“ oder „MCP aus“. Solange MCP aus ist, ist der Chip rot, damit niemand rätselt, warum ein Agent keine Werkzeuge bekommt; ein Klick öffnet das MCP-Log.

![Der rote Chip „MCP aus“ in der Statuszeile](../../screenshots/mcp-log/ui-mcp-chip-off-petrol.png)
