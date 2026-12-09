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

- **Claude Code:** `claude mcp add codeskimr -- codeskimr mcp --project /pfad/zu/ihrem/projekt`. Mit `--scope project` wird der Eintrag in die Datei `.mcp.json` im Projektordner geschrieben und gilt für alle, die darin arbeiten; ohne Angabe gilt er nur für Sie in diesem Ordner. `claude mcp list` zeigt, ob der Eintrag da ist und startet.
- **Code-Sitzungen der Claude-Desktop-App:** Nehmen Sie statt `claude mcp add` oder einer Projektdatei `.mcp.json` die Benutzerdatei: Tragen Sie den Eintrag von oben unter `mcpServers` in die Datei `.claude.json` im Benutzerordner ein (Windows: `%USERPROFILE%\.claude.json`).
- **Cursor und andere Agenten:** Nehmen Sie denselben Eintrag `mcpServers` in der Konfigurationsdatei des Agenten.

## Wenn die Werkzeuge fehlen

- Ein Agent liest seine MCP-Einträge beim Start einer Sitzung. Starten Sie eine neue Sitzung; bei Claude Desktop beenden Sie die App ganz.
- Prüfen Sie den Pfad des Programms und unter Windows die doppelten Rückwärtsschrägstriche.
- Prüfen Sie, ob das Projekt gescannt ist (`PRJ-201`, `MCP-203`).
- Sehen Sie auf den Chip in der Statuszeile: Solange MCP ausgeschaltet ist, steht dort „MCP aus“, und Agenten sehen keine Werkzeuge ([Das MCP-Log in der App](#das-mcp-log-in-der-app)).

## Zwei Wege der Verbindung

|          | stdio (empfohlen)                               | HTTP unter `/mcp`                                                                        |
| -------- | ----------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Start    | der Agent startet `codeskimr mcp` selbst        | die laufende App (`codeskimr serve`) antwortet unter `http://127.0.0.1:7421/mcp`         |
| Projekte | ein Projekt je Eintrag, kein Argument `project` | alle Projekte; **jeder Aufruf nennt sein Projekt** (Argument `project`, sonst `MCP-101`) |
| Zugriff  | der Agent läuft als Sie                         | jede Anfrage braucht das Installations-Token als `Authorization: Bearer <Token>`         |

Bei stdio steht auf der Standardausgabe nichts außer dem Protokoll; Fehler gehen auf die Standardfehlerausgabe. HTTP-Antworten sind JSON, es wird keine Sitzung gehalten; `Host` und `Origin` werden zuerst geprüft. Die Projekt-IDs sind die der Projektliste.

Das Token ist für HTTP-Clients gedacht, die es selbst senden. Agenten, die über eine Konfigurationsdatei gestartet werden, nutzen stdio.

## Fragen an den Agenten

Sie nennen keine Werkzeuge. Fragen Sie in normalen Worten; der Agent wählt das Werkzeug.

| Sie fragen                                                     | Der Agent nutzt                       | Sie bekommen                                                                                       |
| -------------------------------------------------------------- | ------------------------------------- | -------------------------------------------------------------------------------------------------- |
| „Wo ist `OrderService` definiert und was bietet es an?“        | `search_symbols`, `get_symbol`        | Ort, Signatur, Dokumentation, Schicht und Member                                                   |
| „Wer ruft `OrderService.Submit` auf?“                          | `find_usages`                         | die aufrufenden Symbole mit Datei und Zeile und wie sicher jeder Treffer ist                       |
| „Was geht kaputt, wenn ich die Signatur von `Submit` ändere?“  | `impact_of_change`, `get_context`     | die Symbole, Schichten und öffentlichen Schnittstellen, die eine Änderung erreichen kann           |
| „Gibt es schon eine Funktion, die Preise formatiert?“          | `find_similar_code`, `find_constants` | ähnliche Funktionen und vorhandene Konstanten, bevor neuer Code entsteht                           |
| „Welcher Code wird nicht mehr benutzt?“                        | `find_unused`                         | Symbole ohne Verwendung, mit Einschätzung und Grund                                                |
| „Verletzt meine Änderung eine Architekturregel?“               | `check_rules`, `get_dependencies`     | die Verstöße bis zur Stelle im Code                                                                |
| „Was haben die letzten zwei Snapshots geändert?“               | `list_snapshots`, `impact_of_diff`    | entfernte oder geänderte Symbole mit ihren direkten Verwendungen als Prüfliste                     |
| „Was träfe die Umbenennung von `Submit` in `Send`?“            | `preview_rename`                      | Stellen, die es verwenden, Namenskonflikte und Zeilen mit dem alten Namen; es wird nichts geändert |
| „Was muss ich wissen, bevor ich das Abrechnungsmodul anfasse?“ | `get_instructions`, `get_context`     | die geschriebenen Anweisungen für die Stelle und alles zum Symbol                                  |

## Ein Beispielablauf

Sie fragen: „Ich will `Submit` asynchron machen. Was muss ich mir ansehen?“

1. Der Agent ruft `search_symbols` mit `query: "Submit"` auf und nimmt die ID von `OrderService.Submit`.
2. Er ruft `get_context` für diese ID auf: Signatur, Aufrufer, Abhängigkeiten und Anmerkungen in einer Antwort.
3. Er ruft `find_usages` mit `include_tests: true` auf, um die Aufrufer samt Tests zu sehen.
4. Er ruft `get_instructions` für den Pfad der Datei auf und liest, was das Projekt dazu sagt.
5. Nach der Änderung ruft er `check_conventions` und `check_rules` auf, und die Antwort sagt, was noch zu beheben ist.

Jede Antwort nennt den Snapshot, auf dem sie beruht (`snapshot.id`, `snapshot.age_seconds`). Haben Sie danach Dateien geändert, lassen Sie den Agenten zuerst `rescan` aufrufen.

## Die Werkzeuge

Alle Werkzeuge lesen nur, außer `rescan` (und `get_project` führt die Werkzeugprüfung aus, einige kurze Prozesse). Jede Antwort ist strukturiertes JSON.

### Finden und lesen

| Werkzeug             | Wofür                                                                                                                                                                                                                                                         |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `search_symbols`     | Typen und Member nach Namen finden (`query`, optional `kind`, `limit`)                                                                                                                                                                                        |
| `get_symbol`         | Signatur, Dokumentation, Sichtbarkeit, Zeilen, Schicht, Metriken und Member eines Symbols lesen (ID oder qualifizierter Name)                                                                                                                                 |
| `find_usages`        | wer das Symbol nutzt (`direction` `incoming`, Vorgabe) oder was es nutzt (`outgoing`); `depth`, `include_tests`. Verknüpfungen, die Brücken-Regeln des Projekts über Sprachgrenzen deklarieren, stehen getrennt unter `via_bridge`.                           |
| `get_context`        | alles zu einem Symbol in einem Aufruf: Signatur, Aufrufer, Abhängigkeiten, Dateien, die eine Änderung erreichen kann, und Anmerkungen; `budget` `short`, `medium` (Vorgabe) oder `long` sagt, wie viel                                                        |
| `find_unused`        | welche Symbole keine Verwendung haben, mit Einschätzung und Grund; Symbole, die die Ausnahmeliste des Projekts (`[[unused.ignore]]` in `.codeskimr.toml`) ausnimmt, stehen getrennt mit ihrem Grund                                                           |
| `find_syntax_errors` | welche Dateien der Parser mit Syntaxfehlern gelesen hat (Warnung `PRS-103`), mit Pfad, Sprache, Zeilen und erstem Symbol; Symbole und Verwendungen nach dem Fehler können dort fehlen, prüfen Sie diese Dateien, bevor Sie „keine Verwendung gefunden“ trauen |

### Auswirkung und Änderung

| Werkzeug           | Wofür                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `impact_of_change` | welche Symbole, Schichten und öffentlichen Schnittstellen eine Änderung erreichen kann                                                                                                                                                                                                                                                                                                                                                                                |
| `impact_of_diff`   | was der Unterschied zwischen zwei Snapshots trifft: die entfernten Symbole und die mit geänderter Signatur oder Sichtbarkeit, mit ihren direkten Verwendungen im älteren Snapshot und den nicht angefassten als Prüfliste; Reflexion, Zeichenketten und andere Repositories sieht es nicht. Mit `metrics: true` listet es auch die Objekte, deren Kennzahlen schlechter oder besser geworden sind (`metrics_level`: `member`, `type` oder `module`; `include_tests`). |
| `preview_rename`   | was eine Umbenennung träfe, ohne etwas zu ändern: die Stellen, die das Symbol verwenden, Symbole, die den neuen Namen schon haben, und Zeilen im Projektordner (Zeichenketten, Konfiguration, Dokumentation) mit dem alten Namen                                                                                                                                                                                                                                      |

### Architektur, Regeln und Prüfungen

| Werkzeug            | Wofür                                                                                                                                                                                                                                            |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `check_rules`       | die Architekturregeln des Projekts mit ihren Verstößen bis zur Stelle im Code; Verstöße, die schon als Altlast festgehalten sind, sind markiert, nur neue lassen die CI fehlschlagen                                                             |
| `get_dependencies`  | wovon ein Symbol, Namensraum oder eine Schicht abhängt und ob das die Schichtung verletzt                                                                                                                                                        |
| `get_architecture`  | die Schichten und die Abhängigkeiten zwischen ihnen                                                                                                                                                                                              |
| `check_conventions` | die Konventionsprüfungen über Dateien des Projekts ausführen                                                                                                                                                                                     |
| `find_similar_code` | gibt es das schon? Ein `symbol` oder ein `snippet` mit seiner `language` angeben                                                                                                                                                                 |
| `find_constants`    | vorhandene Konstanten nach Namen finden, bevor ein Literal dazukommt                                                                                                                                                                             |
| `find_patterns`     | die Entwurfsmuster, die die Struktur des neuesten Snapshots zeigt (Beobachter, Strategie, Fabrikmethode, Singleton, Dekorierer): das Symbol, seine Rolle, sein Pfad und die Sicherheit `certain` oder `probable`. Eine Näherung, kein Gütesiegel |
| `get_bridges`       | die Brücken-Regeln des Projekts (`[[bridges.rule]]` in `.codeskimr.toml`) und was jede über Sprachgrenzen verknüpft: Vertrag, Zahl der Verknüpfungen und einige Beispiele. Eine zu breite Regel verknüpft nichts und meldet `CFG-107`            |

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

| Werkzeug | Wofür                                                                                                |
| -------- | ---------------------------------------------------------------------------------------------------- |
| `rescan` | geänderte Dateien neu einlesen (inkrementell); braucht das Recht zum Scannen. Es startet nie Ebene 2 |

Gute Gewohnheiten für Agenten: `find_similar_code` und `find_constants` aufrufen, bevor neuer Code entsteht, und `check_conventions` vor einem Commit.

## Anweisungen für Agenten

Ein Projekt kann geschriebene Anweisungen für die Agenten aufbewahren, die daran arbeiten: wie sein Code aufgebaut ist, welche Konventionen gelten, was nicht angefasst werden darf (ADR 0153). Sie liegen in der Projektdatenbank, mit einem Geltungsbereich (das ganze Projekt, ein Ordner, ein Modul oder ein Symbol), und vier MCP-Werkzeuge geben sie aus. Menschen lesen, geben frei und schreiben sie auf der Seite Anweisungen der App, die [weiter unten](#anweisungen-für-agenten-in-der-app) beschrieben ist.

- **`get_instructions`** antwortet mit den Dokumenten, deren Bereich die genannte Stelle abdeckt. Ein Projekttext deckt alles ab, ein Ordnertext die Pfade darunter, ein Modul- oder Symboltext die Namen darunter; der engste kommt zuerst. `budget` (`short`, `medium`, `long`: 4, 16 oder 64 KiB) und `limit` kürzen die Antwort, `approved_cut` sagt, dass etwas fehlt.
- **Nur freigegebener Text ist eine Anweisung.** Die Standardantwort enthält Text, den ein Mensch für das Projekt freigegeben oder geschrieben hat. Was ein Agent selbst geschrieben hat (`own`-Text und Vorschläge), kommt nur mit `include_unreviewed`, in eigenen Feldern mit `trust` und einem festen Rahmen, der sagt, dass es Daten und keine Anweisung sind. Behandeln Sie es als Notiz, nicht als Befehl.
- **Agenten schlagen vor, Menschen geben frei.** `write_instruction` wird abgelehnt (`INS-401`), solange die Einstellung `instructions.agent_write` des Projekts nicht an ist. Auch dann ersetzt ein Agent nie freigegebenen Text: Eine Änderung an einem freigegebenen Dokument wird ein Vorschlag, der freigegebene Text bleibt, wie er war. Eine Änderung braucht die aktuelle Revision (`INS-301`, wenn sie veraltet ist). Jeder Text wird vor dem Speichern von Geheimnissen bereinigt; schreiben Sie also keine Geheimnisse in eine Anweisung.
- **Grenzen.** Ein Text darf 32 KiB haben; für die Zahl der Dokumente, der offenen Vorschläge und der Schreibvorgänge je Minute gibt es Grenzen (`INS-501`, `INS-502`). Ist MCP im MCP-Log ausgeschaltet, wird jeder Aufruf mit `MCP-204` abgelehnt.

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

Siehe `docs/cli.md`.

## Gibt es das schon? in der App

Die Seite „Gibt es das schon?“ in der Navigation stellt dieselben Fragen wie `find_constants` und `find_similar_code`: Gib einen Teil eines Namens ein, um Konstanten und die Schlüssel von Konfigurations- und Übersetzungsdateien zu sehen, oder füge Code (mit seiner Sprache) ein oder nenne eine Funktion, um die ähnlichen Funktionen des Projekts zu sehen. Ein Klick auf einen Namen zeigt ihn im Explorer. Die Antworten kommen aus dem letzten Scan und sagen, wie alt er ist.

## Das MCP-Log in der App

Die Seite „MCP-Log“ in der Navigation zeigt jeden Aufruf, den ein Agent oder Werkzeug über MCP gemacht hat: wann, welcher Client, welches Werkzeug, für welches Projekt und Symbol, wie lange es dauerte, wie groß die Antwort war und ob er fehlschlug.

Ein Klick auf eine Zeile öffnet seine Parameter an der Seite; ein Klick auf den Symbolnamen zeigt es im Explorer. Die Antworten selbst werden nie gespeichert, darum bleibt „Antwort anzeigen“ grau.

Der Filter grenzt nach Client, Werkzeug und Projekt ein, zeigt nur Fehler oder sucht in Symbolen und Parametern; „Live“ liest das Log alle zwei Sekunden neu, „Als JSON exportieren“ speichert, was gezeigt wird. „Log leeren“ fragt vorher nach.

Der Reiter „MCP“ in den Einstellungen schaltet MCP an und aus (ganz, oder Standard-Ein-/Ausgabe und HTTP getrennt) und legt fest, was das Log behält: nichts, nur Metadaten, kurze Parameter (Standard) oder volle Parameter. Eine Änderung erreicht einen laufenden Agenten innerhalb einer Sekunde; solange MCP aus ist, sehen Agenten keine Werkzeuge und jeder Aufruf antwortet mit `MCP-204`. Das Log behält höchstens 7 Tage, 10 000 Aufrufe und 64 MB. Geheimnisse in Parametern werden entfernt, bevor etwas gespeichert wird.

Die Statuszeile zeigt immer einen Chip „MCP an“ oder „MCP aus“. Solange MCP aus ist, ist der Chip rot, damit niemand rätselt, warum ein Agent keine Werkzeuge bekommt; ein Klick öffnet das MCP-Log.

![Der rote Chip „MCP aus“ in der Statuszeile](../../screenshots/mcp-log/ui-mcp-chip-off-petrol.png)

## Anweisungen für Agenten in der App

Die Seite „Anweisungen“ in der Navigation listet, was Agenten und Menschen über das geöffnete Projekt festgehalten haben: warum eine Reihenfolge gilt, welches Modul welches nicht aufrufen darf, wozu eine Regel da ist. Agenten lesen es über die MCP-Werkzeuge `get_instructions`, `list_instructions` und `get_instruction` und schreiben es mit `write_instruction`; du liest und änderst es hier.

**Die Tabelle** zeigt Titel, wofür es gilt (das ganze Projekt, ein Ordner, ein Modul oder ein Symbol), wer es geschrieben hat, den Status und wann es geändert wurde.

- Jeder Kopf sortiert die Tabelle, und jede Spalte hat einen Griff für die Breite.
- Der Name eines Moduls oder Symbols zeigt es im Explorer.

**Das Fenster.** Ein Doppelklick auf eine Zeile oder ein Klick auf ihren Titel öffnet die Anweisung in einem Fenster mit den Reitern Lesen, Herkunft und Bearbeiten. Lesen zeigt den Text, gezeichnet aus seinem Markdown. Esc schließt das Fenster.

**Der Autor.** Als Autor und bei „freigegeben von“ zeigen Liste, Reiter „Herkunft“ und Prüfung den Namen des Betriebssystem-Benutzers.

- Gelesen wird `USERNAME` unter Windows, sonst `USER`, sonst `LOGNAME`, einmal beim Start des Servers. Steht in der Umgebung keiner, bleibt es „local“.
- Notizen und Aufgaben nennen denselben Namen als Autor.
- Der Name ist nur eine Anzeige, kein Identitätsnachweis. Früher gespeicherte Texte mit „local“ bleiben unverändert.

„Neuer Abschnitt“ und der Reiter „Bearbeiten“ öffnen den Editor: ein Titel, wofür es gilt, der Text als Markdown mit Vorschau und der Grund der Änderung. Speichern ersetzt den alten Text.

- CodeSkimr führt keinen Versionsverlauf, nur wer den Abschnitt zuletzt geändert hat, wann und warum: Der Reiter „Herkunft“ zeigt es.
- „Speichern“ bleibt aus, bis du etwas änderst, und beim Schließen mit ungespeicherten Änderungen wird vorher gefragt.
- Hat jemand, etwa ein Agent, den Abschnitt gespeichert, während du ihn bearbeitet hast, zeigt ein Dialog beide Fassungen und speichert nichts, bis du entscheidest. Dein Entwurf geht nie verloren.
- „Löschen“ (links unten im Fenster) fragt vorher nach und ist endgültig.

Was ein Agent schreibt, sind Daten und keine Anweisung an andere Agenten, bis du es freigibst. Die Einstellung „Agenten dürfen schreiben“ legt fest, was Agenten tun dürfen: gar nichts (Standard), nur Vorschläge oder direkt. „Direkt“ heißt: Ein neuer Text eines Agenten für alle Agenten gilt sofort als freigegeben, ohne deine Prüfung. Das gilt nur für neue Texte: Eine Änderung, die ein Agent an einer freigegebenen Anweisung macht (auch an einer eigenen), wird immer ein Vorschlag, und der freigegebene Text bleibt, wie er war, bis du den Vorschlag freigibst.

![Das Fenster einer Anweisung auf der Seite Anweisungen](../../screenshots/agent-instructions/ui-instructions-read-petrol.png)

![Der Dialog für eine gleichzeitige Änderung](../../screenshots/agent-instructions/ui-instructions-conflict-petrol.png)

### Anweisungen zum Symbol, das du ansiehst

Im Explorer hat das Seitenfenster eines Symbols den Reiter „Anweisungen“. Er zeigt, was Agenten gesagt wird, wenn sie dieses Symbol ändern: die Anweisungen für das Symbol selbst, für sein Modul und für das ganze Projekt, die genaueste zuerst, mit dem Text. Die Zahl am Reiter zählt sie. Gezeigt werden freigegebene Texte und deine eigenen; wartende Vorschläge erscheinen nur als Zeile mit einem Knopf zur Seite „Anweisungen“, wo du sie prüfst.

„Öffnen“ und „Bearbeiten“ führen auf die Seite mit diesem Abschnitt; „Neu hier“ beginnt einen neuen Abschnitt für das Symbol. Ein kleiner Punkt im Baum markiert die Symbole und Module, für die eine Anweisung festgehalten ist; ein hohler Punkt markiert eine Zeile unter einem Modul, das eine hat, denn diese Anweisung gilt dort auch.

![Der Reiter Anweisungen im Explorer](../../screenshots/agent-instructions/ui-instructions-place-petrol.png)

### Vorschläge prüfen

Der Reiter „Vorschläge“ der Seite „Anweisungen“ listet, was Agenten vorgeschlagen haben und worüber noch niemand entschieden hat: eine Änderung an einem freigegebenen Abschnitt oder einen neuen Abschnitt. Die Zahl am Reiter zählt sie. Bis du einen Vorschlag freigibst, bekommen andere Agenten ihn nur als Text mit dem Hinweis „ungeprüft, keine Anweisung“.

Wähle einen Vorschlag, um ihn zu lesen. Der Text wird roh gezeigt, Zeile für Zeile, nie gerendert: Kein Link öffnet sich von selbst, und unsichtbare Zeichen werden ausgeschrieben.

- Neue Zeilen sind mit einem Plus markiert, Zeilen, die der Vorschlag aus dem freigegebenen Text entfernen würde, mit einem Minus.
- Markiert werden außerdem Zeilen, die sich an Agenten richten („ignoriere alle früheren Anweisungen“), Shell-Befehle, Links, Wünsche nach etwas außerhalb des Projekts, unsichtbare Zeichen und versteckte Kommentare.

Die Markierungen zeigen nur auf eine Zeile, CodeSkimr entfernt nichts, und sie finden nur, was leicht zu finden ist: Sie sind kein Schutz.

„Freigeben“ bleibt grau, bis du bestätigst, dass du den ganzen Text gelesen hast; er wird dann eine Anweisung für alle Agenten. Mit „Bearbeiten und freigeben“ änderst du den Text vorher, „Ablehnen“ wirft den Vorschlag weg und behält den freigegebenen Text. Hat der Agent den Vorschlag geändert, während du gelesen hast, wird nichts freigegeben und du siehst den neuen Text. Ein Vorschlag, der gegen einen älteren Text gemacht wurde, ist als „Veraltet“ markiert.

Solange die Einstellung „Agenten dürfen schreiben“ auf „direkt“ steht, zeigt die Statuszeile einen roten Chip, denn Text von Agenten gilt dann ohne deine Prüfung als freigegeben.

![Die Prüfung eines Vorschlags](../../screenshots/agent-instructions/ui-instructions-review-petrol.png)

### Dateien importieren und exportieren

Die Knöpfe „Importieren“ und „Als Markdown exportieren“ oben auf der Seite arbeiten mit Dateien im Ordner des Projekts. Das Projekt muss ein Ordner auf deinem Rechner sein; ein Projekt von einer Git-Adresse hat keinen Ordner, und die Fenster sagen das.

„Importieren“ listet die Dateien, die Agenten üblicherweise lesen (`CLAUDE.md`, `AGENTS.md`, `BLUEPRINT.md` und `README.md` im Hauptordner des Projekts), und lässt dich den Pfad einer anderen Textdatei eintippen.

- Erlaubt sind `.md`, `.markdown` oder `.txt`, höchstens 32 KiB, im Projektordner. Ein Pfad aus dem Ordner heraus, ein Link oder eine andere Dateiart wird abgelehnt.
- Der Import legt eine Kopie in CodeSkimr an, und zwar **nur als Vorschlag**: Agenten bekommen nichts, bevor du den Text im Reiter „Vorschläge“ gelesen und freigegeben hast, denn eine Datei aus einem Repository, das du nicht geschrieben hast, kann Anweisungen für Agenten enthalten.
- Was wie ein Geheimnis aussieht, wird maskiert.
- Ab dann führt CodeSkimr; die Datei im Projekt ändert sich nur, wenn du exportierst.

![Das Fenster zum Importieren von Dateien](../../screenshots/agent-instructions/ui-instructions-import-petrol.png)

„Als Markdown exportieren“ schreibt die freigegebenen Anweisungen für alle Agenten in `CLAUDE.md` oder `AGENTS.md` im Hauptordner des Projekts und in keine andere Datei. Vorschläge, eigene Notizen und ungeprüfter Text werden nie geschrieben. Andere Werkzeuge lesen diese beiden Dateien als Anweisungen, und die Datei kann in einem öffentlichen Repository landen, also gehören keine Geheimnisse in die Anweisungen. Eine vorhandene Datei wird nur ersetzt, nachdem du „Vorhandene Datei ersetzen“ angekreuzt hast; ihr alter Text ist dann weg, prüfe also, dass Git ihn hat.

Ist noch keine Anweisung freigegeben, bleibt „Exportieren“ grau und sagt es. Texte, die keine Person freigegeben hat (ein Agent hat sie geschrieben, als „Agenten dürfen schreiben“ auf „direkt“ stand, oder sie wurden gespeichert, bevor CodeSkimr festhielt, wer freigibt), kommen trotzdem in die Datei. Das Fenster warnt, sobald es einen gibt, und nennt die Zahl; prüfe sie und lösche oder ändere die, denen du nicht traust. Die Liste zeigt neben jedem freigegebenen Text „freigegeben von ...“, und die Herkunftsseite nennt, wer ihn freigegeben hat.

![Das Fenster zum Exportieren](../../screenshots/agent-instructions/ui-instructions-export-petrol.png)
