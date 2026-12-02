# MCP einrichten

MCP (Model Context Protocol) lässt einen Code-Agenten wie Claude Code oder Cursor CodeSkimr nach Ihrem Code fragen: Symbole suchen, Signaturen lesen, Verwendungen finden, prüfen, ob es etwas Ähnliches schon gibt. Es gibt zwei Wege der Verbindung.

## 1. stdio (empfohlen)

Der Agent startet `codeskimr mcp` selbst und spricht darüber mit CodeSkimr über Standardeingabe und -ausgabe. Es bedient **ein Projekt**, die Aufrufe brauchen also kein Projektargument.

1. Scannen Sie das Projekt einmal ([Projekte und Scan](projekte-und-scan.md)). Ohne Scan bricht der Befehl mit `PRJ-201` (nicht eingetragen) oder `MCP-203` (eingetragen, aber kein Snapshot) ab.
2. Sagen Sie dem Agenten, wie er es startet. Allgemeine Konfiguration (Claude Desktop, Cursor und andere nutzen diese Form):

```json
{
  "mcpServers": {
    "codeskimr": {
      "command": "codeskimr",
      "args": ["mcp", "--project", "/pfad/zu/ihrem/projekt"]
    }
  }
}
```

Für Claude Code: `claude mcp add codeskimr -- codeskimr mcp --project /pfad/zu/ihrem/projekt`. Nehmen Sie den vollen Pfad von `codeskimr`, wenn es nicht im `PATH` liegt. Ohne `--project` gilt der aktuelle Ordner des Agenten. Auf der Standardausgabe steht nichts außer dem Protokoll; Fehler gehen auf die Standardfehlerausgabe.

**Wenn die Werkzeuge im Agenten fehlen:** Ein Agent liest seine MCP-Einträge beim Start einer Sitzung, eine schon laufende Sitzung sieht einen neuen Eintrag also nicht; starten Sie eine neue. `claude mcp list` zeigt, ob der Eintrag da ist und startet. Liegt das Programm nicht im `PATH`, geben Sie den vollen Pfad an (unter Windows mit `.exe`; in JSON werden die Rückwärtsschrägstriche doppelt geschrieben: `"C:\\Tools\\codeskimr.exe"`). Mit `claude mcp add --scope project ...` wird der Eintrag in die Datei `.mcp.json` im Projektordner geschrieben und gilt für alle, die darin arbeiten; ohne Angabe gilt er nur für Sie in diesem Ordner.

## 2. HTTP unter `/mcp`

Die laufende App (`codeskimr serve`) bietet dieselben Werkzeuge unter `http://127.0.0.1:7421/mcp` an (Streamable HTTP, Antworten sind JSON, es wird keine Sitzung gehalten). Eine App bedient alle Projekte, deshalb **nennt jeder Aufruf sein Projekt** (Argument `project`; ein Aufruf ohne es ergibt `MCP-101`). Die Projekt-IDs sind die der Projektliste.

Jede Anfrage, auch ein reines Lesen, braucht das Installations-Token als `Authorization: Bearer <Token>`, weil die Antworten die Struktur Ihres Codes enthalten und nicht für jedes Programm auf dem Rechner lesbar sein dürfen. `Host` und `Origin` werden zuerst geprüft. Ein Client wird mit der URL und diesem Header eingerichtet.

> **Stand:** Das Token gibt kein Befehl aus. Wie es in die Konfiguration eines Agenten gelangt, gehört zur Installationsarbeit und ist noch nicht verfügbar. Nutzen Sie bis dahin stdio.

## Die Werkzeuge

Alle Werkzeuge lesen nur, außer `rescan` (und `get_project` führt die Werkzeugprüfung aus, einige kurze Prozesse). Jede Antwort ist strukturiertes JSON und nennt den Snapshot, auf dem sie beruht (`snapshot.id`, `snapshot.age_seconds`).

| Werkzeug | Wofür |
|---|---|
| `search_symbols` | Typen und Member nach Namen finden (`query`, optional `kind`, `limit`) |
| `get_symbol` | Signatur, Dokumentation, Sichtbarkeit, Zeilen, Schicht, Metriken und Member eines Symbols lesen (ID oder qualifizierter Name) |
| `find_usages` | wer das Symbol nutzt (`direction` `incoming`, Vorgabe) oder was es nutzt (`outgoing`); `depth`, `include_tests`. Verknüpfungen, die Brücken-Regeln des Projekts über Sprachgrenzen deklarieren, stehen getrennt unter `via_bridge`. |
| `impact_of_change` | welche Symbole, Schichten und öffentlichen Schnittstellen eine Änderung erreichen kann |
| `get_context` | alles zu einem Symbol in einem Aufruf: Signatur, Aufrufer, Abhängigkeiten, Dateien, die eine Änderung erreichen kann, und Anmerkungen; `budget` `short`, `medium` (Vorgabe) oder `long` sagt, wie viel |
| `find_unused` | welche Symbole keine Verwendung haben, mit Einschätzung und Grund; Symbole, die die Ausnahmeliste des Projekts (`[[unused.ignore]]` in `.codeskimr.toml`) ausnimmt, stehen getrennt mit ihrem Grund |
| `find_syntax_errors` | welche Dateien der Parser mit Syntaxfehlern gelesen hat (Warnung `PRS-103`), mit Pfad, Sprache, Zeilen und erstem Symbol; Symbole und Verwendungen nach dem Fehler können dort fehlen, prüfen Sie diese Dateien, bevor Sie „keine Verwendung gefunden“ trauen |
| `impact_of_diff` | was der Unterschied zwischen zwei Snapshots trifft: die entfernten Symbole und die mit geänderter Signatur oder Sichtbarkeit, mit ihren direkten Verwendungen im älteren Snapshot und den nicht angefassten als Prüfliste; Reflexion, Zeichenketten und andere Repositories sieht es nicht. Mit `metrics: true` listet es auch die Objekte, deren Kennzahlen schlechter oder besser geworden sind (`metrics_level`: `member`, `type` oder `module`; `include_tests`). |
| `check_rules` | die Architekturregeln des Projekts mit ihren Verstößen bis zur Stelle im Code; Verstöße, die schon als Altlast festgehalten sind, sind markiert, nur neue lassen die CI fehlschlagen |
| `preview_rename` | was eine Umbenennung träfe, ohne etwas zu ändern: die Stellen, die das Symbol verwenden, Symbole, die den neuen Namen schon haben, und Zeilen im Projektordner (Zeichenketten, Konfiguration, Dokumentation) mit dem alten Namen |
| `get_dependencies` | wovon ein Symbol, Namensraum oder eine Schicht abhängt und ob das die Schichtung verletzt |
| `get_architecture` | die Schichten und die Abhängigkeiten zwischen ihnen |
| `find_similar_code` | gibt es das schon? Ein `symbol` oder ein `snippet` mit seiner `language` angeben |
| `find_constants` | vorhandene Konstanten nach Namen finden, bevor ein Literal dazukommt |
| `check_conventions` | die Konventionsprüfungen über Dateien des Projekts ausführen |
| `get_project` | Sprachen des Projekts und die **Werkzeugprüfung** der Ebene 2: welche Indexer bereit, fehlend oder zu alt sind, mit Zweck und Installationshinweis |
| `list_snapshots` | die aufbewahrten Snapshots des Projekts, neueste zuerst, mit der Nummer, die `impact_of_diff` als Basis oder Ziel nimmt, dem Commit, den Dateien, Symbolen, den Scans, die jeden Snapshot bestätigt haben, der Zeit je Speicherschritt und den Sprachen |
| `get_bridges` | die Brücken-Regeln des Projekts (`[[bridges.rule]]` in `.codeskimr.toml`) und was jede über Sprachgrenzen verknüpft: Vertrag, Zahl der Verknüpfungen und einige Beispiele. Eine zu breite Regel verknüpft nichts und meldet `CFG-107` |
| `list_annotations` | die Notizen, Aufgaben und kritischen Markierungen, die Menschen an Symbole geheftet haben (`symbol`, `kind`, `status`; seitenweise mit `limit` und `offset`) |
| `get_alerts` | die Warnungen zu kritischen Symbolen, die sich geändert haben, entfernt wurden oder ihren Platz verloren haben (`state`, `kind`; standardmäßig die offenen; seitenweise). Agenten können sie lesen, aber nicht ausblenden |
| `get_instructions` | die geschriebenen Anweisungen des Projekts, die eine Stelle abdecken (`symbol`, `module` oder `path`): freigegebener Text zuerst, der engste Bereich zuerst; vor Änderungen an dieser Stelle lesen |
| `list_instructions` | die Anweisungs-Dokumente, die der Aufrufer sehen darf, ohne Text (`status`, `origin`, `scope`; seitenweise) |
| `get_instruction` | ein Anweisungs-Dokument über seine `id`, mit den eigenen Vorschlägen dazu |
| `write_instruction` | eine Anweisung schreiben oder vorschlagen; braucht das Recht `annotate` und die Einstellung `instructions.agent_write` des Projekts (standardmäßig aus) |
| `rescan` | geänderte Dateien neu einlesen (inkrementell); braucht das Recht zum Scannen. Es startet nie Ebene 2 |

Gute Gewohnheiten für Agenten: `find_similar_code` und `find_constants` aufrufen, bevor neuer Code entsteht, und `check_conventions` vor einem Commit.

## Anweisungen für Agenten

Ein Projekt kann geschriebene Anweisungen für die Agenten aufbewahren, die daran arbeiten: wie sein Code aufgebaut ist, welche Konventionen gelten, was nicht angefasst werden darf (ADR 0153). Sie liegen in der Projektdatenbank, mit einem Geltungsbereich (das ganze Projekt, ein Ordner, ein Modul oder ein Symbol), und vier MCP-Werkzeuge geben sie aus. Eine Seite in der App, auf der Menschen sie lesen, freigeben und schreiben, folgt; bis dahin sind die Werkzeuge der Weg.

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

Skripte, CI und Agenten ohne MCP bekommen dieselben Antworten mit `codeskimr symbols <Suche>`, `codeskimr usages <Symbol>`, `codeskimr impact <Symbol>`, `codeskimr context <Symbol>`, `codeskimr unused`, `codeskimr rules`, `codeskimr modules`, `codeskimr constants <Suche>`, `codeskimr similar <Symbol>` (oder `codeskimr similar --file <Datei> --language <Id>` für ein Codestück) und `codeskimr preview-rename <Symbol> <neuer Name>`. Mit `--json` kommt JSON (die Version des Formats steht in `schema`, und `stale: true` heißt: Dateien haben sich seit dem Scan geändert, `false` nicht, `null` nicht feststellbar; nur `false` heißt aktuell); ohne gibt es Text. Das Projekt ist das des aktuellen Ordners, oder `--project <ID oder Ordner>`. Die Befehle lesen den letzten Scan; sie scannen nie von selbst. Siehe `docs/cli.md`.

## Gibt es das schon? in der App

Die Seite „Gibt es das schon?“ in der Navigation stellt dieselben Fragen wie `find_constants` und `find_similar_code`: Gib einen Teil eines Namens ein, um Konstanten und die Schlüssel von Konfigurations- und Übersetzungsdateien zu sehen, oder füge Code (mit seiner Sprache) ein oder nenne eine Funktion, um die ähnlichen Funktionen des Projekts zu sehen. Ein Klick auf einen Namen zeigt ihn im Explorer. Die Antworten kommen aus dem letzten Scan und sagen, wie alt er ist.

## Das MCP-Log in der App

Die Seite „MCP-Log“ in der Navigation zeigt jeden Aufruf, den ein Agent oder Werkzeug über MCP gemacht hat: wann, welcher Client, welches Werkzeug, für welches Projekt und Symbol, wie lange es dauerte, wie groß die Antwort war und ob er fehlschlug. Ein Klick auf eine Zeile öffnet seine Parameter an der Seite; ein Klick auf den Symbolnamen zeigt es im Explorer. Die Antworten selbst werden nie gespeichert, darum bleibt „Antwort anzeigen“ grau. Der Filter grenzt nach Client, Werkzeug und Projekt ein, zeigt nur Fehler oder sucht in Symbolen und Parametern; „Live“ liest das Log alle zwei Sekunden neu, „Als JSON exportieren“ speichert, was gezeigt wird. „Log leeren“ fragt vorher nach.

Der Reiter „MCP“ in den Einstellungen schaltet MCP an und aus (ganz, oder Standard-Ein-/Ausgabe und HTTP getrennt) und legt fest, was das Log behält: nichts, nur Metadaten, kurze Parameter (Standard) oder volle Parameter. Eine Änderung erreicht einen laufenden Agenten innerhalb einer Sekunde; solange MCP aus ist, sehen Agenten keine Werkzeuge und jeder Aufruf antwortet mit `MCP-204`. Das Log behält höchstens 7 Tage, 10 000 Aufrufe und 64 MB. Geheimnisse in Parametern werden entfernt, bevor etwas gespeichert wird.

Die Statuszeile zeigt immer einen Chip „MCP an“ oder „MCP aus“. Solange MCP aus ist, ist der Chip rot, damit niemand rätselt, warum ein Agent keine Werkzeuge bekommt; ein Klick öffnet das MCP-Log.

![Der rote Chip „MCP aus“ in der Statuszeile](../../screenshots/mcp-log/ui-mcp-chip-off-petrol.png)
