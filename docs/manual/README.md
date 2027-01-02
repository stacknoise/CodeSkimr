# CodeSkimr user manual / Benutzerhandbuch

CodeSkimr scans code repositories and turns them into navigable documentation: a browser UI, a command line, a REST API and an MCP server for code agents.

CodeSkimr scannt Code-Repositories und macht sie als Dokumentation navigierbar: Browser-Oberfläche, Kommandozeile, REST-Schnittstelle und MCP-Server für Code-Agenten.

|                                                                          | English                                                        | Deutsch                                                          |
| ------------------------------------------------------------------------ | -------------------------------------------------------------- | ---------------------------------------------------------------- |
| Overview / Übersicht                                                     | [en/index.md](en/index.md)                                     | [de/index.md](de/index.md)                                       |
| Installation                                                             | [en/installation.md](en/installation.md)                       | [de/installation.md](de/installation.md)                         |
| Projects and scan / Projekte und Scan                                    | [en/projects-and-scan.md](en/projects-and-scan.md)             | [de/projekte-und-scan.md](de/projekte-und-scan.md)               |
| Explorer and search / Explorer und Suche                                 | [en/explorer.md](en/explorer.md)                               | [de/explorer.md](de/explorer.md)                                 |
| Dependency map / Abhängigkeitskarte                                      | [en/dependency-map.md](en/dependency-map.md)                   | [de/abhaengigkeitskarte.md](de/abhaengigkeitskarte.md)           |
| Path / Pfad                                                              | [en/path.md](en/path.md)                                       | [de/pfad.md](de/pfad.md)                                         |
| Usages / Verwendungen                                                    | [en/usages.md](en/usages.md)                                   | [de/verwendungen.md](de/verwendungen.md)                         |
| Statistics / Statistik                                                   | [en/statistics.md](en/statistics.md)                           | [de/statistik.md](de/statistik.md)                               |
| Architecture drift / Architektur-Drift                                   | [en/drift.md](en/drift.md)                                     | [de/drift.md](de/drift.md)                                       |
| Background processes / Hintergrundprozesse                               | [en/background-processes.md](en/background-processes.md)       | [de/hintergrundprozesse.md](de/hintergrundprozesse.md)           |
| Change / Änderung                                                        | [en/change.md](en/change.md)                                   | [de/aenderung.md](de/aenderung.md)                               |
| Work in progress / Laufende Arbeit                                       | [en/work-in-progress.md](en/work-in-progress.md)               | [de/laufende-arbeit.md](de/laufende-arbeit.md)                   |
| Rules and layers / Regeln und Schichten                                  | [en/rules.md](en/rules.md)                                     | [de/regeln.md](de/regeln.md)                                     |
| Bridges / Brücken                                                        | [en/bridges.md](en/bridges.md)                                 | [de/bruecken.md](de/bruecken.md)                                 |
| Tests and code / Tests und Code                                          | [en/tests.md](en/tests.md)                                     | [de/tests.md](de/tests.md)                                       |
| Stack trace / Stacktrace                                                 | [en/stack-trace.md](en/stack-trace.md)                         | [de/stacktrace.md](de/stacktrace.md)                             |
| Notes, tasks, critical marks / Notizen, Aufgaben, kritische Markierungen | [en/annotations.md](en/annotations.md)                         | [de/anmerkungen.md](de/anmerkungen.md)                           |
| Instructions / Anweisungen                                               | [en/instructions.md](en/instructions.md)                       | [de/anweisungen.md](de/anweisungen.md)                           |
| Design patterns / Entwurfsmuster                                         | [en/patterns.md](en/patterns.md)                               | [de/entwurfsmuster.md](de/entwurfsmuster.md)                     |
| Parameters / Parameter                                                   | [en/parameters.md](en/parameters.md)                           | [de/parameter.md](de/parameter.md)                               |
| Language indexers / Sprach-Indexer                                       | [en/indexers.md](en/indexers.md)                               | [de/indexer.md](de/indexer.md)                                   |
| MCP setup / MCP einrichten                                               | [en/mcp.md](en/mcp.md)                                         | [de/mcp.md](de/mcp.md)                                           |
| Connecting editors / Editoren verbinden                                  | [en/editors.md](en/editors.md)                                 | [de/editoren.md](de/editoren.md)                                 |
| PR comment / PR-Kommentar                                                | [en/pr-comment.md](en/pr-comment.md)                           | [de/pr-comment.md](de/pr-comment.md)                             |
| Sources and credentials / Quellen und Zugangsdaten                       | [en/sources-and-credentials.md](en/sources-and-credentials.md) | [de/quellen-und-zugangsdaten.md](de/quellen-und-zugangsdaten.md) |
| Connect GitHub / GitHub anbinden                                         | [en/github-connection.md](en/github-connection.md)             | [de/github-anbindung.md](de/github-anbindung.md)                 |
| HTML export / HTML-Export                                                | [en/export.md](en/export.md)                                   | [de/export.md](de/export.md)                                     |
| Third-party software / Drittanbieter-Software                            | [en/third-party.md](en/third-party.md)                         | [de/drittanbieter.md](de/drittanbieter.md)                       |
| Error codes / Fehlercodes                                                | [en/errors.md](en/errors.md)                                   | [de/fehler.md](de/fehler.md)                                     |

The manual describes what the program does today. Where a feature is planned but not built yet, the text says so. Technical background for developers lives in the other files of `docs/`.

Das Handbuch beschreibt, was das Programm heute kann. Was geplant, aber noch nicht gebaut ist, steht ausdrücklich dabei. Technischer Hintergrund für Entwickler steht in den übrigen Dateien unter `docs/`.

## Structure of a chapter / Aufbau eines Kapitels

Every view or function of the program is described in the same shape, in every chapter and in both languages (decision of Anton, 2026-12-09). A `##` section for a view has an introduction and then these `###` parts in this order; `npm run manual` fails when a view section deviates.

| Part (en)                 | Teil (de)                     | Form                                                                               |
| ------------------------- | ----------------------------- | ---------------------------------------------------------------------------------- |
| introduction (no heading) | Einleitung (ohne Überschrift) | one or two sentences: what the view is for; a screenshot may follow                |
| `### How to open`         | `### So öffnen`               | list or short text: where the view is and how to reach it                          |
| `### Layout` (optional)   | `### Aufbau` (optional)       | list, table or text: what the view shows                                           |
| `### Controls`            | `### Bedienung`               | flat list; bold labels may group it; commands and keys in code, never mid-sentence |
| `### What you can read`   | `### Was Sie ablesen können`  | always one table with the columns Question and Answer (Frage und Antwort)          |
| `### Example`             | `### Beispiel`                | one short paragraph with a concrete case                                           |
| `### Limits` (optional)   | `### Grenzen` (optional)      | flat list                                                                          |

Further rules for all chapters: an example is always a heading "Example" / "Beispiel" (never an italic paragraph); the reader is addressed as "you" / "Sie"; no references to decision records (ADR).

Aufbau auf Deutsch: Jede Ansicht und Funktion des Programms ist in jedem Kapitel und in beiden Sprachen gleich beschrieben (Beschluss von Anton, 9.12.2026). Eine `##`-Überschrift einer Ansicht hat eine Einleitung und dann diese `###`-Teile in dieser Reihenfolge; `npm run manual` bricht ab, wenn ein Abschnitt abweicht. „Was Sie ablesen können“ ist immer eine Tabelle mit den Spalten Frage und Antwort. Ein Beispiel ist immer eine Überschrift „Beispiel“, nie ein kursiver Absatz. Angesprochen wird mit „Sie“.

In the program the manual is also an interactive page (button `?` in the top bar, offline, with search and screens); it is built from these files (`npm run manual` in `web/`).

Screens in the manual: every chapter that describes a screen shows it. A screen is a file of `docs/screenshots/` that an e2e test in `web/e2e/` writes with demo data (`UPDATE_SCREENSHOTS=1`), in all three themes. The screens of the big views (explorer, search, usages, dependencies, statistics, diagrams, explanation) are taken on the showcase project: a copy of CodeSkimr's own `crates/` folder in the invented folder `/tmp/demo/projects/codeskimr` (`web/e2e/showcase.ts`, about 40 seconds to scan), so that they are well filled and show only invented paths. A refresh therefore shows the code of the commit it is made on. The tests of `ui-showcase.spec.ts`, `ui-diagrams.spec.ts` and `ui-explain.spec.ts` take about 6 minutes together. `npm run manual:screens` (in the CI job `duplicates`) fails when a screen named in a chapter is missing in a theme or when no e2e test writes it. A pull request does not have to renew screens: `npm run manual:screens:age` also fails when a screen is older than that test (by the time of the last commit). It runs every night and in the Release workflow; the refresh pull request before an RC or release runs the tests again with `UPDATE_SCREENSHOTS=1` and commits the screens, and brings the texts up to date (`docs/release.md`).

Im Programm gibt es das Handbuch auch als interaktive Seite (Knopf `?` in der Kopfzeile, offline, mit Suche und Bildschirmfotos); sie wird aus diesen Dateien gebaut (`npm run manual` in `web/`).

Bildschirmfotos im Handbuch: Jedes Kapitel, das einen Bildschirm beschreibt, zeigt ihn. Ein Bild ist eine Datei in `docs/screenshots/`, die ein e2e-Test in `web/e2e/` mit Demodaten schreibt (`UPDATE_SCREENSHOTS=1`), in allen drei Themes. Die Bilder der großen Ansichten (Explorer, Suche, Verwendungen, Abhängigkeiten, Statistik, Diagramme, Erklärung) entstehen am Vorführprojekt: einer Kopie des Ordners `crates/` von CodeSkimr selbst im erfundenen Ordner `/tmp/demo/projects/codeskimr` (`web/e2e/showcase.ts`, Scan etwa 40 Sekunden), damit sie gut gefüllt sind und nur erfundene Pfade zeigen. Ein Refresh zeigt deshalb den Code des Commits, auf dem er läuft. Die Tests von `ui-showcase.spec.ts`, `ui-diagrams.spec.ts` und `ui-explain.spec.ts` brauchen zusammen etwa 6 Minuten. `npm run manual:screens` (im CI-Job `duplicates`) schlägt fehl, wenn ein im Kapitel genanntes Bild in einem Theme fehlt oder kein e2e-Test es schreibt. Ein Pull Request muss keine Bilder erneuern: `npm run manual:screens:age` schlägt zusätzlich fehl, wenn ein Bild älter ist als dieser Test (nach der Zeit des letzten Commits). Das läuft jede Nacht und im Release-Workflow; der Aktualisierungs-PR vor einem RC oder Release lässt die Tests mit `UPDATE_SCREENSHOTS=1` neu laufen, checkt die Bilder ein und bringt die Texte auf den neuesten Stand (`docs/release.md`).

The chapter Parameters is generated (`node tools/manual/parameters.mjs --write`) from `config/default.toml`, the texts `locales/<lang>/parameters.ftl` and the group headings of `settings.ftl`; `npm run manual` fails when it is stale, and a new key needs its text in both languages. Das Kapitel Parameter wird erzeugt und nicht von Hand geändert.

Wording: the manual describes the product for its users. It holds no remarks on tests, hand tests, acceptance or release candidates and no requests to try or report something; those belong in `docs/acceptance/` or in issues (`tools/manual/check-wording.mjs` checks it). The same holds for internal notes: no HTML comments (they are shown as text), no paths of the repository (`docs/…`, `tools/…`, `config/default.toml`), no maintainer remarks such as "do not edit by hand" or "generated from"; point to the place in the product instead (for example the chapter Parameters). Notes for maintainers belong in the generator or in `docs/`.

Formulierung: Das Handbuch beschreibt das Produkt für seine Nutzer. Es enthält keine Hinweise auf Tests, Handtests, Abnahmen oder Release Candidates und keine Bitten, etwas auszuprobieren oder zu melden; das gehört nach `docs/acceptance/` oder in Issues (`tools/manual/check-wording.mjs` prüft das). Dasselbe gilt für interne Notizen: keine HTML-Kommentare (sie erscheinen als Text), keine Pfade des Repositorys (`docs/…`, `tools/…`, `config/default.toml`), keine Hinweise für Entwickler wie „nicht von Hand ändern“ oder „erzeugt aus“; verweisen Sie stattdessen auf die Stelle im Produkt. Hinweise für Entwickler gehören in den Generator oder nach `docs/`.
