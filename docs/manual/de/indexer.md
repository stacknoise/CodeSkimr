# Sprach-Indexer (Ebene 2)

**Begriff:** Dieses Handbuch sagt „Ebene 2“, die Oberfläche und die Konsole sagen „Stufe 2“. Gemeint ist dasselbe. Verwechseln Sie es nicht mit der Sprachstufe „voll“ oder „Basis“ in der Scan-Tabelle.

Ebene 2 macht Verwendungen **exakt**: Statt zu raten, welches `Save()` ein Aufruf meint, übernimmt CodeSkimr die Antwort des Werkzeugs der Sprache, das die Typen kennt, und markiert diese Verwendungen als **geprüft**. Dieses Kapitel erklärt, was Sie installieren, wie Sie es einschalten und was beim Scan passiert.

> **Stand:** Ebene 2 ist für C#, TypeScript, JavaScript, Python, Rust, Java, Kotlin, PHP und Go gebaut und standardmäßig **aus**.

Die Messungen an öffentlichen Beispielprojekten (je 150 Symbole) zeigen, wie weit „geprüft“ heute trägt:

| Sprache    | Genauigkeit | Trefferquote | Anmerkung                                                                                                                                             |
| ---------- | ----------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust, Java | 100 %       | 100 %        |                                                                                                                                                       |
| TypeScript | 99 %        | 99 %         | Importzeilen zählen weder bei uns noch im Vergleich als Verwendung                                                                                    |
| Python     | 67 %        | 99 %         | findet 99 % der Verwendungen, nennt aber zusätzliche Treffer bei Feldern                                                                              |
| C#         |             | 34 %         | Ebene 2 übersieht die meisten Verwendungen, die Ebene 1 findet (bekanntes Problem des C#-Indexers `scip-dotnet` mit überladenen Erweiterungsmethoden) |

Sprachen unter 99 % sind Näherungen. „Geprüft“ heißt: Diese Verwendung ist exakt. Es heißt **nicht**, dass die Liste vollständig ist; eine geprüfte Liste kann also trotzdem Verwendungen vermissen.

Kurz gesagt: Ohne Sprach-Indexer rät CodeSkimr bei Namen, die mehrfach vorkommen, und zeigt solche Treffer als „vermutet“. Mit einem Indexer fragt es das Werkzeug der Sprache, und der Treffer ist „geprüft“.

## Beispiel

In Ihrem Projekt gibt es zwei Methoden `Save`. Ohne Indexer zeigt `find_usages` Aufrufe von `x.Save()` als vermutet. Mit dem eingeschalteten Indexer der Sprache steht jeder Aufruf bei der richtigen `Save`, mit dem Chip „Geprüft“.

## Wozu

Ohne Typinformation ist das Finden der Verwendungen eines Namens Raten. CodeSkimr übernimmt deshalb das Ergebnis eines Indexers auf Compiler-Niveau (einen SCIP-Index), statt einen Compiler nachzubauen. Für jede Datei, die der Index abdeckt, ersetzen seine Verweise die Vermutungen und sind als **geprüft** markiert. Dateien ohne Index behalten das namensbasierte Ergebnis, markiert als **ungeprüft** ([Verwendungen](verwendungen.md#verlässlichkeit-geprüft-ungeprüft-vermutet)).

## Sie installieren die Indexer, CodeSkimr prüft sie

CodeSkimr **lädt nie einen Indexer herunter oder installiert ihn** und führt nie ein Paket aus dem Netz aus (kein `npx`). Sie installieren den Indexer für jede Sprache, die Sie nutzen, so wie Sie den Compiler installieren. Der Grund: Ein Indexer braucht ohnehin die Abhängigkeiten Ihres Projekts und ein passendes SDK (Paketwiederherstellung, `node_modules`, eine Python-Umgebung, den Gradle- oder Maven-Build), und die kann nur Sie bereitstellen.

| Sprache                | Indexer                                                                                                                                                                                            | Zusätzlich nötig                                                                                 |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| C#                     | `scip-dotnet` (`dotnet tool install --global scip-dotnet`)                                                                                                                                         | das .NET SDK, das das Projekt verlangt (`global.json`), wiederhergestellte Pakete                |
| TypeScript, JavaScript | `scip-typescript` (`npm install --global @sourcegraph/scip-typescript`)                                                                                                                            | Node.js (`.nvmrc`), installierte `node_modules`                                                  |
| Python                 | `scip-python` (`npm install --global @sourcegraph/scip-python`)                                                                                                                                    | Node.js, die Python-Umgebung des Projekts                                                        |
| Rust                   | `rust-analyzer` (`rustup component add rust-analyzer`)                                                                                                                                             | Cargo und die Werkzeugkette, die das Projekt verlangt (`rust-toolchain.toml`)                    |
| Java, Kotlin           | `scip-java` (siehe seine Installationsanleitung)                                                                                                                                                   | ein JDK, der Maven- oder Gradle-Build des Projekts                                               |
| Go                     | `scip-go` (`go install github.com/scip-code/scip-go/cmd/scip-go@v0.2.10`)                                                                                                                          | Go 1.24 oder neuer, die Module des Projekts heruntergeladen (`go mod download`)                  |
| PHP                    | `scip-php` (Version 0.0.2: mit `git clone` holen, darin `composer install --no-dev` ausführen und seine `bin/scip-php` in den `PATH` legen; CodeSkimr startet es mit einem eigenen kleinen Skript) | PHP 8.2 oder neuer, Composer, ein Projekt mit `composer.lock` und installiertem Ordner `vendor/` |
| ABAP                   | `abaplint` (`npm install --global --ignore-scripts @abaplint/core@2.120.149`; CodeSkimr startet es mit einem eigenen kleinen Skript)                                                               | Node.js 22.13 oder neuer; vom Projekt wird nichts gebaut oder wiederhergestellt                  |

R, Ruby und Swift (Basis-Stufe) haben keine Ebene 2; ihre Verwendungen bleiben ungeprüft. C und C++ nutzen `scip-clang` und laufen nur im Container (Einstellung `level2.runtime = "container"`, Linux-Image von CodeSkimr, kein Netz): Das Projekt braucht eine `compile_commands.json` im Hauptordner oder in `build/` (CMake: `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON`). CodeSkimr prüft diese Datei vor dem Lauf streng und lehnt unbekannte oder gefährliche Compiler-Optionen ab (Fehler RES-602); im nativen Modus läuft `scip-clang` nie. Ebene 2 liefert bei C und C++ Verwendungen, keine neuen Symbole. Bei Go lädt CodeSkimr nie selbst Module: Führen Sie zuerst `go mod download` im Projekt aus. Go übersetzt die Pakete des Projekts; mit cgo laufen dabei auch C-Compiler und `pkg-config` mit Ihren Rechten und ohne Netzsperre, bestätigen Sie Ebene 2 für Go deshalb nur für Projekte, denen Sie vertrauen. CodeSkimr benutzt das auf Ihrem Rechner installierte Go und nie eine neuere Toolchain, die eine `go.mod` nennen kann, und Go lädt kein Modul aus dem Netz (ein fehlendes Modul oder ein zu altes Go ist ein Fehler, führen Sie deshalb zuerst `go mod download` aus). Eine `go.work`-Datei kann Ordner außerhalb des Projekts einbinden; Go liest auch deren Quelltext. Pakete und Variablen auf Paketebene sind in der Go-Unterstützung von CodeSkimr keine Symbole; ihre Verwendungen bleiben so, wie die erste Ebene sie beurteilt hat. Im nativen Modus lädt scip-php die Datei `vendor/autoload.php` des Projekts und führt dabei PHP-Code des Projekts mit Ihren Rechten und ohne Netzsperre aus; bestätigen Sie Ebene 2 für PHP deshalb nur für Projekte, denen Sie vertrauen. CodeSkimr ruft `composer` nie selbst auf: Führen Sie zuerst `composer install` aus (ein Projekt ohne `composer.lock` oder `vendor/` wird als nicht vorbereitet gemeldet, Ebene 1 bleibt). scip-php schreibt kurz eine Datei `index.scip` in den Projektordner, die das Skript sofort wegräumt; hat das Projekt schon eine solche Datei, wird es nicht indiziert. ABAP nutzt abaplint, das die Dateien liest und keinen Code des Projekts ausführt; Node.js startet mit seinem Berechtigungsmodell (Projekt lesen, den Index schreiben, kein Kindprozess), das Netz ist aber nicht eingeschränkt. Jeder Indexer hat eine Mindestversion, die die Prüfung unten meldet.

Der Indexer wird im `PATH` Ihres Benutzers gesucht. Ordner innerhalb des Projekts werden aus dem `PATH` entfernt, ein Repository kann sich also kein eigenes `dotnet` oder `node` unterschieben. Eine virtuelle Umgebung im Projekt (`.venv`) wird deshalb für `scip-python` **nicht** gefunden: Aktivieren Sie sie außerhalb des Projekts oder installieren Sie die Werkzeuge global.

Ein mit `cs bootstrap --standalone` gebautes `scip-java` meldet bei `--version` immer `0.0.0-SNAPSHOT`. CodeSkimr liest die Version dann aus den Jar-Namen in der Startdatei (die Datei ohne Endung neben `scip-java.bat`, etwa `scip-java-0.14.2.jar`); die Datei wird dafür nur gelesen, nicht gestartet.

## Was CodeSkimr Ihnen zeigt: die Werkzeugprüfung

![Der Bericht des letzten Laufs der Stufe 2 und die Werkzeugprüfung](../../screenshots/level2-scan/scan-report-petrol.png)

Immer wenn ein Projekt geladen wird (hinzugefügt, vollständig gescannt, wieder geöffnet), prüft CodeSkimr je Sprache, ob der Indexer und seine Werkzeugkette vorhanden sind und passen. Nichts wird installiert, und es läuft kein Projektcode. Das Ergebnis wird beim Projekt gespeichert und angezeigt:

- im **Projekte-Bildschirm**: eine Warnung mit jedem fehlenden Werkzeug, wofür es gebraucht wird und wie man es installiert, den Sprachen, die bereit sind, einem Knopf „Erneut prüfen“ und in der Tabelle einer Markierung „N Werkzeuge fehlen“;
- in der Zusammenfassung von `codeskimr scan` (und mit `--json` als `tools`);
- über MCP mit dem Werkzeug `get_project`.

Ein Werkzeug hat einen dieser Zustände:

| Zustand           | Bedeutung                                                                                                                                                                                    |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ready`           | bereit                                                                                                                                                                                       |
| `missing`         | nicht im `PATH`                                                                                                                                                                              |
| `not_runnable`    | gefunden, aber die Versionsabfrage schlägt fehl, etwa bei der `rustup`-Hülle einer nie hinzugefügten Komponente oder einem Indexer, der beim Start abstürzt; das Panel zeigt die Fehlerzeile |
| `too_old`         | unter der Mindestversion oder der Version, die das Projekt in `global.json`, `.nvmrc` oder `rust-toolchain.toml` verlangt                                                                    |
| `too_new`         | neuer, als die `rollForward`-Regel in `global.json` zulässt, zum Beispiel ein SDK 9, obwohl das Projekt 8.0 nennt und nichts darüber erlaubt                                                 |
| `not_tested`      | neuer oder anders als die Version, mit der das Programm geprüft wurde (abaplint): sie wird trotzdem verwendet, das Panel weist nur darauf hin, dass die Version nicht geprüft ist |
| `version_unknown` | es lief, aber eine Version war nicht lesbar                                                                                                                                                  |

Ein fehlendes Werkzeug **stoppt nie einen Scan**: Sie bekommen Ebene 1, ungeprüft markiert. Ein schneller Neuscan nach einer Dateiänderung wiederholt die Prüfung nicht.

## Einschalten

Einen Indexer auszuführen heißt, Build-Werkzeuge Ihres Projekts auszuführen, also Projektcode. Deshalb ist es opt-in, in zwei Schritten, und nur Sie, der lokale Eigentümer, können sie ausführen:

1. **Einschalten** in Ihrer Benutzerkonfiguration (`config.toml`):

   ```toml
   [level2]
   enabled = true
   ```

2. **Einmal je Projekt bestätigen:**

   ```
   codeskimr level2 confirm <Projekt>
   ```

   `<Projekt>` ist die Projekt-ID oder der Ordner oder die Git-Adresse, aus der es gescannt wurde. Der Befehl braucht ein Terminal. Er gibt aus, was Ebene 2 ausführt und mit welchen Rechten (es kann lesen, was Sie lesen können, und das Netzwerk nutzen, es gibt keine Sandbox), zeigt Name, Ort und Branch des Projekts und startet nur, wenn Sie den **Namen des Projekts** eintippen. Eine Git-Adresse löst nur den Standard-Branch dieses Repositories auf; ein Projekt auf einem anderen Branch sprechen Sie über seine ID an. Ohne Terminal scheitert er mit `SEC-403`.

   `codeskimr level2 revoke <Projekt>` verbietet es sofort wieder.

**Aus der Projekte-Ansicht.** Ist der Schalter aus Schritt 1 an, zeigt die Projekte-Ansicht je Projekt den Zustand von Ebene 2 (`an`, `aus`, `nicht freigeschaltet`) und einen Schalter.

- **Einschalten** bittet das Programm, ein Konsolenfenster zu öffnen, das `codeskimr level2 confirm` für dieses Projekt ausführt (Windows und macOS). **Den Namen des Projekts tippen Sie weiterhin selbst in diesem Fenster: Der Browser gibt die Bestätigung nie.** Das Fenster sagt, dass es von der Seite in Ihrem Browser geöffnet wurde; haben Sie nicht geklickt, schließen Sie es. Die Ansicht wartet und zeigt den neuen Zustand, sobald Sie bestätigt haben.
- Unter Linux, in einer Fernsitzung oder wenn sich das Fenster nicht öffnen lässt, zeigt die Ansicht den Befehl zum Kopieren in ein Terminal.
- **Ausschalten** geht mit demselben Schalter: Er fragt nach und nimmt die Bestätigung dann sofort zurück, ohne Terminal. Was Ebene 2 schon geprüft hat, bleibt bis zum nächsten Scan, der dann nur Ebene 1 läuft.
- Fehlt Schritt 1, sagt die Ansicht das und zeigt die zwei Zeilen für die `config.toml` im Datenordner. CodeSkimr ändert diese Datei nie selbst.
- Nach einem geöffneten Fenster gilt eine Pause von `level2.confirm_window_cooldown_seconds` (Standard 30), bevor ein weiteres öffnet (`API-504`). In dieser Zeit ist der Schalter ausgegraut, und sein Tooltip nennt die Wartezeit.
- Eingeschaltet wird nur mit dem Schalter; einen zweiten Knopf „Einschalten“ gibt es nicht. Die Ansicht fragt alle `ui.level2_poll_seconds` (2) nach dem Zustand, höchstens `ui.level2_poll_max_seconds` (300) lang.

Die Bestätigung ist an Name, Ort und Branch des Projekts gebunden, **nicht an einen Commit**: Wird das Projekt auf einen anderen Ordner oder ein anderes Repository gelegt, ist es wieder unbestätigt, ein `git pull` am selben Ort bleibt aber bestätigt. Stellen Sie ein Projekt auf eine andere Quelle um und später zurück, gilt die alte Bestätigung (ebenso die Wahl der Engine und die Freigabe des Root-Daemons) nicht mehr: Sie bestätigen neu, weil dazwischen fremder Code im Projekt lag. Bestätigungen, die schon bestehen, bleiben gültig. Eine Einstellung `level2` in der `.codeskimr.toml` des Projekts selbst wird **ignoriert**, damit ein gescanntes Repository weder einschalten kann, dass seine eigenen Build-Skripte laufen, noch eine Grenze anheben.

## Wann es läuft

**`codeskimr scan`** führt Ebene 2 aus, nachdem Ebene 1 gespeichert ist: Je Sprache mit Indexer prüft es Erlaubnis und Werkzeuge, führt den Indexer aus, importiert den Index und ersetzt die Verweise je Datei. Es gibt eine Zeile je Sprache aus, zum Beispiel „Stufe 2: C# geprüft (120 Dateien)“ oder „Stufe 2: C# übersprungen (für dieses Projekt nicht aktiviert und bestätigt)“.

- Weitere Gründe für „übersprungen“: Indexer oder Werkzeugkette fehlt oder ist zu alt, alle Dateien seit dem Scan geändert, Scan abgebrochen, fehlgeschlagen mit Fehlercode.
- Wurden einzelne Dateien seit dem Scan geändert, steht das in derselben Zeile, und sie bleiben bei Stufe 1.
- Kennt der Index Symbole in Ordnern, die der Scan überspringt, sagt eine zweite Zeile, wie viele Verwendungen davon beiseitegelegt wurden („Verwendungen von Code in Ordnern, die der Scan überspringt, nicht gezählt“). Sie werden dem Index nicht angelastet.
- Bei C# schreibt das Build-Werkzeug des Indexers in die Ordner `obj` und `bin` neben den Projektdateien. Für jede Sprache, die Stufe 2 geprüft hat, nennt die Zusammenfassung die Ordner, in die das Build-Werkzeug schreibt („Stufe 2: Das Build-Werkzeug von csharp schreibt in diese Ordner des Projekts: obj, bin“). `--json` hat sie als `build_folders` im Eintrag der Sprache.
- Mit `--json` hat eine übersprungene Sprache `reason` als Objekt: `reason.code` ist der stabile Code (`not_permitted`, `not_confirmed`, `unavailable`, `no_project_file`, `stale`, `cancelled` oder `failed`), `reason.params` enthält, was der Text nennt (bei `failed` den Fehlercode als `code`), und `reason.text` ist der Satz der Konsole in der Sprache des Aufrufs. Vor Version 1.1 war `reason` der blanke Code als Text; ein Skript, das ihn verglichen hat, muss nun `reason.code` vergleichen.
- Der Watch-Modus (`--watch`) führt Ebene 2 nur mit seinem **ersten** Scan aus; spätere Neuscans sind Ebene 1.
  **Scans über MCP führen Ebene 2 nie aus**, auch nicht nach Ihrer Bestätigung. Ein Scan oder erneuter Scan im Browser führt Ebene 2 nach Ebene 1 im Hintergrund aus, aber nur für ein Projekt, das Sie im Terminal bestätigt haben, und nur wenn der Schalter an ist; „Nur Ebene 1“ überspringt sie. Der Browser kann nichts bestätigen.

- Es läuft immer nur ein Lauf gleichzeitig (`level2.max_parallel_runs`, 1 bis 8).
- Nach einem Lauf wartet dasselbe Projekt 60 Sekunden, bevor der Browser einen weiteren startet (`level2.ui_cooldown_seconds`, mindestens 10).
- Beide Werte sind nur in Ihrer Benutzerkonfiguration einstellbar. Der Schalter `[level2] enabled` muss dort an sein; eine Bestätigung allein startet keinen Lauf aus dem Browser.
- Beenden Sie das Programm, wird ein laufendes Level 2 abgebrochen; es wartet bis zu fünf Sekunden, bis der Indexer gestoppt ist. Abbrechen stoppt den Indexer und lässt Ebene 1 unberührt.
- Ebene 1 ist vollständig und nutzbar, bevor Ebene 2 startet; Browser und MCP warten nicht auf die Indexer.

Was auch schiefgeht: Der Scan ist fertig, und Ebene 1 bleibt. Ein fehlschlagender Indexer, ein Zeitlimit, ein beschädigter Index oder eine zu niedrige Zuordnung werden je Sprache gemeldet und brechen den Scan nie ab.

## Grenzen

Jeder Lauf ist begrenzt; ein Indexer, der eine Grenze überschreitet, wird samt allen Kindprozessen beendet, und Ebene 1 bleibt. Die Werte stehen im Abschnitt `[level2]` der Einstellungen (Sie können sie in Ihrer Benutzerkonfiguration setzen, siehe [Parameter](parameter.md)):

| Einstellung                                                                                                                                   | Vorgabe | Fehler                           |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ------- | -------------------------------- |
| `timeout_seconds`                                                                                                                             | 900     | `RES-502`                        |
| `max_memory_mb` (ganzer Prozessbaum)                                                                                                          | 4096    | `RES-504`                        |
| `indexer_memory_mb.<Indexer>` (Speichergrenze eines einzelnen Indexers, im Abschnitt `[level2.indexer_memory_mb]`; `0` folgt `max_memory_mb`) | 0       | `RES-504`                        |
| `max_output_bytes` (Konsole und Dateien)                                                                                                      | 512 MiB | `RES-503`                        |
| `max_index_bytes` (größter gelesener Index)                                                                                                   | 256 MiB | `RES-501`                        |
| `min_mapped` (Anteil der Projekt-Vorkommen, der zuordenbar sein muss)                                                                         | 0,5     | `RES-302`                        |
| `min_project_uses` (wenigste Verwendungen von Projekt-Symbolen, ab denen Ebene 2 ein Urteil abgibt; 0 schaltet es ab)                         | 20      | `RES-305` (Hinweis, kein Fehler) |
| `min_language_share` (kleinster Anteil an den Codezeilen des Projekts, ab dem ein gescheiterter Import als Fehler zählt; 0 schaltet es ab) | 0,05 | `RES-305` (Hinweis, kein Fehler) |
| `max_created_symbols` (Höchstzahl der Symbole, die Ebene 2 selbst anlegt, z. B. durch Makros erzeugte Typen)                                  | 100000  | `RES-303`                        |

Ein großes TypeScript-Projekt braucht viel mehr Speicher als die anderen Indexer. Deshalb können Sie einem Indexer über seinen Namen eine eigene Grenze geben (`rust-analyzer`, `scip-dotnet`, `scip-go`, `scip-java`, `scip-php`, `scip-python`, `scip-typescript`; TypeScript, JavaScript und TSX teilen sich `scip-typescript`, Java und Kotlin `scip-java`), zum Beispiel in Ihrer Benutzerkonfiguration:

```toml
[level2.indexer_memory_mb]
scip-typescript = 12288
```

Bei Node.js (`scip-typescript`) bestimmt die Grenze auch den Heap des Prozesses (drei Viertel davon: bei 8.192 MB sind es 6.144 MB).

- Ein Name, der nicht in der Liste steht, wird beim Lesen der Konfiguration abgelehnt, ein Tippfehler fällt also auf.
- Die Grenze lässt sich auch in der App setzen: **Einstellungen → Analyse → Speicher je Indexer**. Ein dort gespeicherter Wert gilt ab dem nächsten Scan (ein laufender Scan behält seinen Wert), hat Vorrang vor der Benutzerkonfiguration und weicht einem `--set`-Flag. Die Tabelle der wirksamen Einstellungen nennt ihn mit der Herkunft „In der App gespeichert“.
- Die Grenze darf 1.048.576 MB nicht überschreiten.
- Ist ein Wert in der App (auch `scan.max_memory_mb` und `level2.max_memory_mb` im Dialog der Parameter) höher als der eingebaute Arbeitsspeicher des Rechners, warnt ein Hinweis davor (meist ein Tippfehler mit einer Null zu viel). Gespeichert werden kann er trotzdem.

Der Indexer bekommt eine geleerte Umgebung mit Positivliste (kein Token und kein Geheimnis von CodeSkimr erreicht ihn), läuft in einer eigenen Prozessgruppe, und seine Ausgabe wird geschwärzt, bevor sie protokolliert wird. **Das Netzwerk ist nicht gesperrt**, weil die Paketwiederherstellung es braucht; das ist das wichtigste Restrisiko und der Grund für die Bestätigung.

## Rust: Code für das andere Betriebssystem

Rust-Code kann nur für ein System gelten, etwa `#[cfg(unix)]` oder `#[cfg(windows)]` vor einer Funktion, einem Modul oder einem Test. rust-analyzer liest in einem Lauf immer ein System und lässt den Code der anderen aus. Damit diese Stellen nicht mehrdeutig bleiben, startet CodeSkimr nach dem ersten Lauf einen zweiten für das jeweils andere System: unter Windows für Linux, unter Linux und macOS für Windows. Der zweite Lauf ergänzt nur: Was der erste geprüft hat, bleibt, und er legt keine Symbole an.

- Er braucht keine Einrichtung, aber Zeit: Die Laufzeit der Rust-Prüfung verdoppelt sich ungefähr.
- Scheitert er, steht das im Log (`level2_second_run_failed`). Das Ergebnis des ersten Laufs bleibt, und der Scan gilt als geprüft.
- Das Zielsystem ist eine Rust-Einstellung für die Analyse (die Zielarchitektur des Rechners wird nicht installiert). Gebaut wird dafür nichts.

## TypeScript und JavaScript: Dateien außerhalb jeder tsconfig.json

TypeScript läuft dort, wo die `tsconfig.json` liegt. Skripte, die keine `tsconfig.json` aufführt (zum Beispiel Node-Skripte in einem Hilfsordner), gehörten zu keinem Lauf, daher prüfte Stufe 2 keine JavaScript-Datei. Nach den Läufen der Ordner startet CodeSkimr jetzt einen weiteren Lauf für die Dateien, die noch keinen von Stufe 2 geprüften Verweis haben, mit einer Konfiguration, die es für genau diese Dateien schreibt.

- Er braucht keine Einrichtung und kostet wenige Sekunden, nur in einem Projekt, das solche Dateien hat.
- Scheitert er, steht das im Log (`level2_rest_run_failed`). Das Ergebnis der ersten Läufe bleibt.

## Rust: Bibliotheken und Mitglieder von Trait-Implementierungen

Rust nennt jede Funktion und jeden Typ einer Bibliothek hinter einem Modul (`process/` bei `std::process::id()`). CodeSkimr hält ein Projektsymbol gleichen Namens nur dann für dasselbe Symbol, wenn eines dieser Module auch das Projektsymbol enthält. `std::process::id()` ist also keine Verwendung einer Funktion `id` Ihres Projekts. Mitglieder von Trait-Implementierungen, die ein Makro schreibt, und zugeordnete Typen (`type Output = ...`) zählen als Verwendung des Trait-Mitglieds. Der Dialog der mehrdeutigen Stellen sagt, dass Stufe 2 sie nicht eingegrenzt hat; das passiert auch, wenn die Sprache nicht geprüft wurde.

## Projekte mit mehreren Workspaces

Manche Indexer brauchen eine Projektdatei in ihrem Arbeitsordner (`Cargo.toml` für rust-analyzer, eine Solution oder `.csproj` für scip-dotnet, `pom.xml` oder `build.gradle` für scip-java). Fehlt sie, erscheint die Sprache als übersprungen und nicht anwendbar, nicht als fehlgeschlagen: Java- oder Kotlin-Dateien, die nur als Testmaterial dienen und keinen Maven- oder Gradle-Build haben, sind kein Fehler.

- Liegt eine im Projektordner oder darüber, läuft der Indexer einmal dort.
- Sonst sucht CodeSkimr die äußersten Ordner unterhalb des Projektordners, die eine solche Datei enthalten und Quelldateien dieser Sprache haben (ein Cargo-Workspace in `cli/`, eine Solution in einem Unterordner), und startet den Indexer in jedem einmal. Der Lauf meldet die Summe.
- Scheitert ein Workspace, zählen die anderen trotzdem. Die Dateien des gescheiterten behalten Ebene 1, und der Bericht nennt, wie viele Workspaces nicht durchgelaufen sind. Auch ein Workspace, den ein Abbruch unterbrochen hat, und die danach zählen mit.

## Nach einer Änderung

Ein Index gilt für eine Datei nur, solange ihr Inhalt der zum Zeitpunkt der Indizierung ist. Nach einem Lauf vergleicht CodeSkimr die Dateien noch einmal mit der Platte; Dateien, die Sie inzwischen geändert haben, behalten Ebene 1 und werden als geändert gemeldet. Eine Datei, die Sie später bearbeiten, fällt auf Ebene 1 (ungeprüft) zurück, bis Ebene 2 wieder läuft, mit dem nächsten `codeskimr scan`.

## Container (optional, je Projekt)

Ebene 2 kann in einem Container statt auf Ihrem Rechner laufen. Die globale Einstellung `level2.runtime` schaltet es nur ein (Standard ist `native`); derzeit benennen nur C und C++ ein Container-Image (`scip-clang`), alle anderen Sprachen laufen weiter auf Ihrem Rechner. Die Engine und die Freigabe eines Root-Daemons wählen Sie **je Projekt**:

- `codeskimr level2 container <Projekt> docker|podman|none` wählt die Engine für das Projekt, mit `none` wird die Wahl vergessen. Ohne Wahl startet kein Container-Lauf.
- `codeskimr level2 container-root <Projekt>` gibt einen Daemon frei, der als Root läuft (das übliche Docker Engine). Der Befehl braucht ein Terminal, zeigt eine Warnung und startet nur, wenn Sie den Namen des Projekts eintippen. `--withdraw` nimmt die Freigabe sofort zurück. Rootless Docker, rootless Podman und Docker Desktop brauchen keine Freigabe.

Braucht ein Paket Hosts (etwa um Pakete zu laden), bekommt der Container keine direkte Netzverbindung: Er steht in einem internen Netz ohne Weg nach draußen, und ein kleiner Proxy-Container, nur für den Lauf gestartet, leitet Verbindungen zu den Hosts weiter, die das Paket nennt, und zu keinen anderen. Ein abgelehntes Ziel steht im Log. Ohne Hosts hat der Container gar kein Netz.

**Warum Engine, Root-Daemon und die Bestätigung nur in der Konsole gehen.** Ebene 2 startet Programme auf Ihrem Rechner, mit Ihren Rechten; die Wahl der Engine und erst recht die Freigabe eines Root-Daemons bestimmen, womit und mit welchen Rechten sie laufen. Eine Webseite, auch die von CodeSkimr, kann nicht sicher unterscheiden, ob Sie klicken oder ob ein anderes Programm oder eine fremde Seite im Browser in Ihrem Namen klickt. Deshalb gibt der Browser diese Entscheidungen nie: Sie fallen in einem Terminal, in dem Sie bewusst einen Befehl ausführen und bei der Freigabe den Namen des Projekts selbst eintippen. In der Projekte-Ansicht kopiert der Button **Befehl kopieren** den passenden Befehl für Sie in die Zwischenablage; bei der Engine tippen Sie `docker`, `podman` oder `none` dahinter. Ausschalten ist dagegen ungefährlich (es nimmt nur etwas zurück) und geht deshalb auch im Browser.

Wahl und Freigabe sind an Quelle, Ort und Branch des Projekts gebunden und enden, wenn das Projekt umgehängt wird.

## Fehler

`RES-201` Indexer oder Werkzeugkette fehlt oder ist zu alt, `RES-501` Index zu groß, `RES-502` Zeitlimit, `RES-503` Ausgabe zu groß, `RES-504` Speichergrenze, `RES-601` der Indexer konnte nicht gestartet werden oder ist fehlgeschlagen, `RES-602` die Übersetzungsdatenbank eines C- oder C++-Projekts fehlt oder wurde abgelehnt, `RES-101` der Index ist beschädigt, `RES-303` Ebene 2 würde zu viele eigene Symbole anlegen, `RES-302` zu wenige Vorkommen lassen sich Ihren Symbolen zuordnen, `SEC-301` Ebene 2 ist nicht eingeschaltet und bestätigt, `SEC-403` der Aufrufer darf Indexer nicht bestätigen oder starten, `PRJ-303` der Scan wurde abgebrochen. In allen bleibt Ebene 1 bestehen. Siehe [Fehlercodes](fehler.md).
