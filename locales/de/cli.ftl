# Kommandozeile.

cli-error-line = Fehler[{ $code }]: { $message }
cli-scan-started = Scanne { $path } …
cli-scan-finished = { $files } Dateien in { $seconds } s gescannt.
cli-scan-tool-missing = Werkzeug fehlt für { $languages }: { $tool } – { $purpose } { $install }
cli-scan-tool-not-runnable = Werkzeug gefunden, startet aber nicht, gebraucht für { $languages }: { $tool } – { $found } { $purpose } { $install }
cli-scan-tool-not-runnable-silent = Werkzeug gefunden, startet aber nicht, gebraucht für { $languages }: { $tool } (ohne Fehlermeldung) – { $purpose } { $install }
cli-scan-tool-too-old = Werkzeug zu alt für { $languages }: { $tool } { $found } ist installiert, { $required } wird gefordert – { $purpose } { $install }
cli-scan-tool-too-new = Werkzeug zu neu für { $languages }: { $tool } { $found } ist installiert, das ist mehr, als das Projekt erlaubt (es nennt { $required }). Passt keine installierte Version dazu, bricht das Werkzeug im Projektordner mit „kein kompatibles SDK gefunden“ ab und Stufe 2 schlägt fehl (RES-601) – { $purpose } { $install }
cli-scan-tool-not-tested = Werkzeugversion nicht geprüft für { $languages }: { $tool } { $found } ist installiert, geprüft wurde das Programm mit { $required }. Es wird trotzdem verwendet; eine andere Version kann andere Ergebnisse liefern – { $purpose } { $install }
cli-scan-tool-unknown = Version des Werkzeugs nicht lesbar für { $languages }: { $tool } (gefordert: { $required }) – { $purpose } { $install }
cli-unknown-command = Unbekannter Befehl: { $command }
cli-help-hint = Mit --help werden alle Befehle angezeigt.
cli-codes-not-found = Einen Fehlercode mit der Kennung { $id } gibt es nicht.
cli-scan-details = { $symbols } Symbole, { $references } Verweise, Snapshot { $snapshot }.
cli-scan-stage = { $stage } { $seconds } s
cli-scan-stages = Schritte: { $stages }.
cli-about = CodeSkimr macht aus Code-Repositories eine navigierbare Dokumentation.
cli-cmd-scan = Einen Ordner oder eine Git-URL scannen und eine Zusammenfassung ausgeben
cli-cmd-mcp = Das MCP-Protokoll über Standardein- und -ausgabe bereitstellen
cli-cmd-serve = Den lokalen Server starten, ohne den Browser zu öffnen
cli-serve-listening = Lauscht auf { $url }. Beenden mit Strg+C.
cli-start-keep-open = Dieses Fenster offen lassen, solange du CodeSkimr benutzt.
cli-start-tray = CodeSkimr läuft jetzt im Infobereich (Tray). Der Browser öffnet sich gleich; der erste Start kann länger dauern. Über das Menü des Symbols öffnest du den Browser oder das Log und beendest das Programm. Log: { $log }
cli-arg-autostart = Wie beim Start mit der Anmeldung: im Infobereich laufen, ohne den Browser zu öffnen
cli-arg-console = In diesem Konsolenfenster bleiben, statt im Infobereich der Taskleiste zu laufen
cli-tray-open = CodeSkimr öffnen
cli-tray-log = Log anzeigen
cli-tray-quit = CodeSkimr beenden
cli-tray-tooltip = CodeSkimr
cli-arg-source = Ordner oder Git-URL, die gescannt werden soll
cli-arg-branch = Branch einer Git-Quelle (Standard: main)
cli-arg-json = Die Zusammenfassung als JSON ausgeben
cli-arg-tools = Welche Werkzeuge angeboten werden: core (die zwölf meistgenutzten) oder all (Standard)
cli-arg-project = Ordner des gescannten Projekts (Standard: der aktuelle Ordner)
cli-arg-data-dir = Ordner für die Datenbank und den Git-Cache
cli-arg-config = Benutzer-Konfigurationsdatei
cli-arg-set = Eine Einstellung für diesen Lauf überschreiben, zum Beispiel metrics.cyclomatic_good_max=4
cli-arg-languages = Ordner mit den Sprachpaketen
cli-credentials-hint = Geheimnisse in einer Git-URL (Benutzerangaben, Query oder Fragment) werden nicht angenommen: Sie würden gespeichert und ausgegeben. Lege stattdessen mit `codeskimr credential` eine Anmeldung an oder nutze einen SSH-Schlüssel.
cli-arg-watch = Nach dem Scan weiterlaufen und bei Dateiänderungen erneut scannen
cli-watch-started = Änderungen werden beobachtet. Mit Strg+C beenden.
cli-watch-updated = { $changed } geänderte Dateien in { $millis } ms erneut gescannt.
cli-cmd-check = Dateien gegen die Code-Regeln prüfen (Länge, Duplikate, kognitive Komplexität, Parameter, Literale) und bei Funden mit 1 beenden
cli-arg-paths = Dateien oder Ordner, relativ zum aktuellen Ordner (Standard: alles)
cli-arg-update-baseline = Alle Funde als neue Baseline bekannter Funde (.codeskimr-conventions-baseline.toml) schreiben, statt sie zu melden; prüft das ganze Projekt
cli-arg-check-format = Den Bericht als text, json, markdown oder sarif ausgeben
cli-arg-check-markdown = Den Bericht als Markdown für einen Kommentar ausgeben; dasselbe wie --format markdown
cli-arg-strict = Warnungen für den Exit-Code wie Fehler zählen (Regeln mit Schwere Warnung, ADR 0161)
cli-arg-include-known = Auch die Funde auflisten, die die Baseline des Projekts kennt
cli-check-finding = { $path }:{ $line }: { $severity ->
    [warning] Warnung { $code }
    [info] Hinweis { $code }
   *[error] { $code }
} { $message }
cli-check-too-complex = { $name } hat die kognitive Komplexität { $value }, erlaubt sind höchstens { $limit }.
cli-check-too-many-parameters = { $name } hat { $value } Parameter, erlaubt sind höchstens { $limit }.
cli-check-literals = { $name } enthält { $count ->
    [one] ein Literal
   *[other] { $count } Literale
}; Werte gehören in Konstanten, Konfiguration oder Textdateien.
cli-check-layer = { $name } in der Schicht { $from_layer } nutzt die Schicht { $to_layer } ({ $count ->
    [one] ein Verweis
   *[other] { $count } Verweise
}), was nicht erlaubt ist.
cli-check-sites = Zeilen: { $lines }
cli-check-too-long = { $name } hat { $lines } Codezeilen, erlaubt sind höchstens { $limit }.
cli-check-duplicate = { $name } kopiert { $original } ({ $path }:{ $line }), zu { $percent } % ähnlich.
cli-check-unchecked = { $path } übersprungen: { $code } { $message }
cli-check-summary = { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
} geprüft, { $findings ->
    [one] 1 Fund
   *[other] { $findings } Funde
}.
cli-check-known = { $count ->
    [one] 1 bekannter Fund wird von der Baseline ausgeblendet.
   *[other] { $count } bekannte Funde werden von der Baseline ausgeblendet.
}
cli-check-known-heading = Bekannte Funde (Baseline):
cli-check-baseline-written = Baseline geschrieben: { $count ->
    [one] 1 Fund
   *[other] { $count } Funde
} in .codeskimr-conventions-baseline.toml.
cli-check-not-checked = Noch nicht geprüft: { $codes }.
cli-check-not-checked-languages = In Klammern stehen die Sprachen, deren Pack die Regel nicht meldet, mit der Zahl ihrer ungeprüften Dateien.
cli-check-layers-hint = Die Schichtenregel { $code } prüft check nicht; dafür `codeskimr rules` ausführen.
cli-check-unmatched = Keine Datei passt zu { $path }. Prüfe den Pfad.
cli-cmd-open = CodeSkimr im Browser öffnen (der lokale Server muss laufen)
cli-arg-no-browser = Keinen Browser starten, nur die Startdatei anlegen und ihren Pfad ausgeben
cli-arg-print-url = Mit --no-browser: Adresse mit einmaligem Code ausgeben (keine Startdatei); der Code steht dann im Terminal oder Protokoll
cli-open-url-warning = Wer diese Adresse innerhalb von { $seconds } s liest, kann sich einmal anmelden. Nicht in Protokolle oder auf geteilte Bildschirme schreiben.
cli-open-ready = Startdatei: { $path } (gültig für { $seconds } s, einmal verwendbar)
cli-cmd-export = Ein gescanntes Projekt als eine eigenständige HTML-Datei exportieren (ohne Quelltext)
cli-arg-export-project = Id des Projekts oder Ordner bzw. Git-URL, aus der es gescannt wurde
cli-arg-html = Datei, in die der HTML-Export geschrieben wird
cli-export-written = Export nach { $path } geschrieben ({ $symbols } Symbole, { $kilobytes } KiB). Der Quelltext ist nicht enthalten.
cli-cmd-credential = Zugangsdaten für private Git-Repositories speichern, ersetzen oder entfernen
cli-cmd-credential-set = Zugangsdaten speichern; das Geheimnis wird vom Terminal (verdeckt) oder von der Standardeingabe gelesen
cli-cmd-credential-delete = Gespeicherte Zugangsdaten entfernen
cli-cmd-credential-login = Im Browser bei GitHub oder GitLab anmelden (OAuth Device Flow) und das Token speichern
cli-arg-id = Name der Zugangsdaten, zum Beispiel work-github
cli-arg-user = Benutzername, der zum Geheimnis gehört
cli-arg-provider = Die Plattform, bei der angemeldet wird
cli-arg-client-id = Kennung der OAuth-Anwendung, die bei der Plattform registriert ist
cli-arg-host = Adresse einer selbst betriebenen Installation, zum Beispiel https://git.example.com
cli-arg-scan-base = Diesen Tag, Zweig oder Commit des Klons als Basis eines Vergleichs scannen, getrennt vom Verlauf
cli-arg-scan-name = Anzeigename des Projekts; benennt auch ein schon eingetragenes Projekt um
cli-arg-scan-credential = Name gespeicherter Zugangsdaten, mit denen die Git-Quelle angemeldet wird (siehe Befehl credential)
cli-credential-stored = Zugangsdaten { $id } gespeichert.
cli-credential-deleted = Zugangsdaten { $id } entfernt.
cli-secret-prompt = Geheimnis (wird nicht angezeigt):
cli-credential-device-prompt = Öffne { $uri } und gib den Code { $user_code } ein. Warte auf deine Bestätigung …
cli-credential-unusable-hint = Zugangsdaten gelten nur für eine Git-Quelle, nicht für einen Ordner, und ihr Name darf nicht leer sein.
cli-scan-level2-checked = Stufe 2: { $language } geprüft ({ $files } Dateien)
cli-scan-level2-partial = Stufe 2: { $language } geprüft ({ $files } Dateien, { $stale } seit dem Scan geändert und bei Stufe 1 geblieben)
cli-scan-level2-skipped = Stufe 2: { $language } übersprungen ({ $reason })
cli-scan-level2-failed-workspaces =
    Stufe 2: { $language } { $count ->
        [one] 1 Workspace ist nicht durchgelaufen und bleibt
       *[other] { $count } Workspaces sind nicht durchgelaufen und bleiben
    } auf Stufe 1
cli-scan-level2-build-folders = Stufe 2: Das Build-Werkzeug von { $language } schreibt in diese Ordner des Projekts: { $names }
cli-scan-level2-outside-scan = Stufe 2: { $language } Verwendungen von Code in Ordnern, die der Scan überspringt, nicht gezählt: { $count }
cli-level2-reason-not-permitted = dieser Aufrufer darf keine Indexer starten
cli-level2-reason-not-confirmed = für dieses Projekt nicht aktiviert und bestätigt
cli-level2-reason-unavailable = Indexer oder Werkzeugkette fehlt oder ist zu alt
cli-level2-reason-no-project-file = im Projektordner fehlt die Projektdatei, die der Indexer braucht (z. B. Cargo.toml oder .sln)
cli-level2-reason-stale = alle Dateien seit dem Scan geändert
cli-level2-reason-too-little-material = zu wenige Verwendungen von Symbolen des Projekts für ein Urteil (RES-305)
cli-level2-reason-cancelled = Scan abgebrochen
cli-level2-reason-failed = fehlgeschlagen, { $code }: { $message }
cli-cmd-level2 = Stufe 2 (Indexer) für ein Projekt erlauben oder verbieten
cli-cmd-level2-confirm = Indexer für ein Projekt erlauben (fragt vorher nach)
cli-cmd-level2-revoke = Indexer für ein Projekt verbieten
cli-arg-level2-project = Id des Projekts oder Ordner oder Git-Adresse, aus der es gescannt wurde
cli-arg-level2-from-ui = Wird von der Seite im Browser gesetzt: das Fenster wurde für sie geöffnet
cli-level2-from-ui-notice = Dieses Fenster wurde von der CodeSkimr-Seite in deinem Browser geöffnet. Falls du nicht darauf geklickt hast, schließe es.
cli-level2-from-ui-wait = Drücke Enter, um dieses Fenster zu schließen.
cli-level2-warning = Stufe 2 startet die Build-Werkzeuge dieses Projekts (Compiler, Paketverwaltung und den Indexer der Sprache) auf diesem Rechner. Sie führen den Code und die Skripte des Projekts mit deinen Rechten aus: Sie können Dateien deines Benutzerkontos lesen und ändern und das Netzwerk nutzen. Die Indexer laufen nicht in einer Sandbox. Die Bestätigung gilt für Quelle, Ort und Branch des Projekts, nicht für einen Commit: Was der Branch später enthält, wird unter ihr ausgeführt. Ändert sich die Quelle, endet die Bestätigung, auch wenn sie später zurückgesetzt wird. Bestätige nur für Code, dem du vertraust.
cli-level2-target = Projekt: { $project }
    Ort: { $place }
cli-level2-target-branch = Branch: { $branch }
cli-level2-prompt = Gib den Namen des Projekts („{ $project }“) ein, um Stufe 2 dafür zu erlauben, alles andere bricht ab:
cli-level2-confirmed = Stufe 2 ist für Projekt { $project } erlaubt. Sie läuft beim nächsten Scan auf der Kommandozeile.
cli-level2-declined = Nichts geändert: Stufe 2 bleibt für Projekt { $project } aus.
cli-level2-revoked = Stufe 2 ist für Projekt { $project } wieder verboten.
cli-cmd-level2-container = Container-Engine für ein Projekt wählen: docker, podman oder none, um die Wahl zu vergessen
cli-cmd-level2-container-root = Einen Daemon, der als root läuft, für die Container eines Projekts freigeben, oder mit --withdraw zurücknehmen (fragt vorher nach)
cli-arg-level2-engine = Die Engine, die die Container des Projekts startet: docker, podman oder none
cli-arg-level2-withdraw = Die Freigabe zurücknehmen statt zu erteilen
cli-level2-container-chosen = Projekt { $project } führt Stufe 2 in Containern von { $engine } aus. Der Daemon muss auf diesem Rechner laufen; ein Daemon, der als root läuft, braucht zusätzlich die Freigabe mit „codeskimr level2 container-root“.
cli-level2-container-forgotten = Die Container-Wahl von Projekt { $project } ist gelöscht. Stufe 2 läuft dafür nicht in einem Container.
cli-level2-root-warning = Ein Daemon, der als root läuft (die übliche Docker Engine), gibt jedem, der aus dem Container ausbricht, die Rechte von root auf diesem Rechner. CodeSkimr führt die Build-Werkzeuge des Projekts im Container mit weniger Rechten, ohne Netz und ohne Einbindung deiner Dateien aus, aber ein Fehler in der Container-Software oder in einem Indexer würde dann als root enden. Die Freigabe gilt für dieses Projekt, für die dafür gewählte Engine und für seine Quelle; wer Stufe 2 zurücknimmt oder eine andere Engine wählt, beendet sie. Gib nur für ein Projekt frei, dem du vertraust.
cli-level2-root-prompt = Gib den Namen des Projekts („{ $project }“) ein, um einen Root-Daemon für seine Container freizugeben, alles andere bricht ab:
cli-level2-root-released = Ein Daemon, der als root läuft, darf jetzt die Container von Projekt { $project } starten.
cli-level2-root-declined = Nichts geändert: Ein Root-Daemon bleibt für Projekt { $project } abgelehnt.
cli-level2-root-withdrawn = Ein Daemon, der als root läuft, wird für Projekt { $project } wieder abgelehnt.
cli-scan-warning-ambiguous-share = Diese Stellen sind { $whole },{ $tenth } % aller Stellen, die auf ein Symbol verweisen.
cli-scan-warning-ambiguous-detail = Diese Stellen sind { $whole },{ $tenth } % aller Stellen, die auf ein Symbol verweisen. Am häufigsten: { $names }.
cli-scan-warning-ambiguous-reference = Warnung RES-301: { $count } Stellen passen auf mehrere Symbole und sind als wahrscheinlich gespeichert.
cli-scan-warning-other = Warnung { $code }: { $count }-mal.
cli-scan-warning-files-left-out = { $count ->
    [one] Warnung { $code }: Eine Datei konnte nicht analysiert werden und wurde ausgelassen.
   *[other] Warnung { $code }: { $count } Dateien konnten nicht analysiert werden und wurden ausgelassen.
}
cli-scan-warning-syntax-errors = { $count ->
    [one] Warnung PRS-103: Der Parser hat eine Datei mit Syntaxfehlern gelesen. Symbole und Verwendungen nach dem Fehler können fehlen.
   *[other] Warnung PRS-103: Der Parser hat { $count } Dateien mit Syntaxfehlern gelesen. Symbole und Verwendungen nach dem Fehler können fehlen.
}
cli-scan-warning-legacy-text = { $count ->
    [one] Warnung PRS-105: Eine Datei ist weder UTF-8 noch UTF-16 und wurde als Windows-1252 gelesen.
   *[other] Warnung PRS-105: { $count } Dateien sind weder UTF-8 noch UTF-16 und wurden als Windows-1252 gelesen.
}
cli-scan-left-out-file = {"  "}{ $path } ({ $code }): fehlt im Ergebnis
cli-scan-left-out-file-kept = {"  "}{ $path } ({ $code }): Eintrag aus dem vorigen Snapshot bleibt
cli-scan-left-out-more = { $count ->
    [one] {"  "}und eine weitere Datei
   *[other] {"  "}und { $count } weitere Dateien
}
cli-cmd-annotations = Notizen, Aufgaben und Kritisch-Markierungen an Symbolen
cli-cmd-annotations-list = Die Anmerkungen eines Projekts auflisten
cli-cmd-annotations-add = Einem Symbol eine Kritisch-Markierung, eine Notiz oder eine Aufgabe hinzufügen
cli-cmd-annotations-update = Eine Anmerkung ändern oder einem anderen Symbol zuordnen
cli-cmd-annotations-remove = Eine Anmerkung samt Alarmen löschen
cli-cmd-alerts = Alarme für kritische Symbole, die sich geändert haben, entfernt wurden oder ihren Platz verloren haben
cli-cmd-alerts-list = Die Alarme eines Projekts auflisten
cli-cmd-alerts-dismiss = Einen Alarm entfernen
cli-cmd-alerts-dismiss-all = Alle offenen Alarme eines Filters entfernen; braucht --yes
cli-arg-note-project = Nummer des Projekts oder der Ordner oder die Git-Adresse, aus der es gescannt wurde
cli-arg-annotation = Nummer der Anmerkung
cli-arg-alert = Nummer des Alarms
cli-arg-symbol = Vollständiger Name des Symbols
cli-arg-symbol-kind = Art des Symbols, zum Beispiel class, method oder namespace
cli-arg-param = Parametertyp des Symbols, einmal je Parameter, um Überladungen zu unterscheiden
cli-arg-kind = Art der Anmerkung: critical, note oder task
cli-arg-status = Status einer Aufgabe: open, in_progress oder done
cli-arg-title = Titel einer Aufgabe
cli-arg-text = Text der Anmerkung oder Begründung einer Kritisch-Markierung
cli-arg-due = Fälligkeitsdatum einer Aufgabe in Sekunden seit dem 1. Januar 1970
cli-arg-assignee = Wem eine Aufgabe zugeordnet ist
cli-arg-clear-text = Den Text entfernen
cli-arg-clear-due = Das Fälligkeitsdatum entfernen
cli-arg-clear-assignee = Den Bearbeiter entfernen
cli-arg-limit = Anzahl der Zeilen; ohne Angabe die eingestellte Seitengröße
cli-arg-offset = Zeilen, die übersprungen werden, um die nächste Seite zu lesen
cli-arg-alert-state = Nur Alarme in diesem Zustand: open (Standard) oder dismissed
cli-arg-alert-kinds = Nur Alarme dieser Art: changed, removed oder orphaned; darf mehrfach stehen
cli-arg-yes = Bestätigt, dass alle passenden Alarme entfernt werden
cli-annotation-line = Nr. { $id } [{ $kind }] { $name }{ $parts ->
    [0] { "" }
   *[other] : { $summary }
}
cli-annotation-saved = Anmerkung Nr. { $id } an { $name } gespeichert.
cli-annotation-removed = Anmerkung Nr. { $id } gelöscht.
cli-annotation-none = Keine Anmerkungen.
cli-annotations-page = { $shown } von { $total } gezeigt; weiter mit --offset { $next }.
cli-alert-line = Nr. { $id } [{ $state }/{ $kind }] { $name }{ $parts ->
    [0] { "" }
   *[other] : { $detail }
}
cli-alert-none = Keine Alarme.
cli-alerts-page = { $shown } von { $total } Alarmen gezeigt, { $open } offen; weiter mit --offset { $next }.
cli-alerts-dismissed = { $dismissed ->
    [one] Ein Alarm entfernt, { $open } noch offen.
   *[other] { $dismissed } Alarme entfernt, { $open } noch offen.
}
cli-cmd-codes = Die Fehlercodes auflisten oder einen erklären
cli-arg-code = Der zu erklärende Code, zum Beispiel SRC-201 (ohne Angabe: alle Codes auflisten)
cli-codes-line = { $code }  { $message }
cli-codes-explain =
    { $code }: { $message }
    { $description }
    Gruppe { $group }, { $severity ->
        [warning] Warnung
        [info] Hinweis
       *[error] Fehler
    }, { $retryable ->
        [yes] ein neuer Versuch kann gelingen
       *[no] ein neuer Versuch hilft nicht
    }, seit Version { $since }.
cli-codes-retired = Dieser Code ist stillgelegt: nichts löst ihn mehr aus, die Nummer bleibt reserviert.

cli-cmd-scope = Zeigen oder ändern, welche Sprachen und Ordner ein Projekt erfasst
cli-arg-scope-project = Nummer des Projekts, oder der Ordner oder die Git-Adresse, von der es gescannt wurde
cli-arg-without-language = Diese Sprache aus den Scans auslassen (mehrfach möglich)
cli-arg-with-language = Diese Sprache wieder erfassen (mehrfach möglich)
cli-arg-without-folder = Diesen Ordner aus den Scans auslassen, relativ zum Projektordner (mehrfach möglich)
cli-arg-with-folder = Diesen Ordner wieder erfassen (mehrfach möglich)
cli-arg-scope-reset = Zuerst alles wieder erfassen, danach die anderen Änderungen anwenden
cli-scope-heading = Umfang von Projekt { $project }:
cli-scope-language = { $state ->
    [covered] Erfasst
   *[left_out] Ausgelassen
}: Sprache { $language } ({ $files } Dateien)
cli-scope-folder = { $state ->
    [covered] Erfasst
   *[left_out] Ausgelassen
}: Ordner { $path } ({ $files } Dateien)
cli-scope-more = { $count } weitere Ordner sind nicht aufgeführt. Mit --json kommt die ganze Antwort.
cli-scope-abapgit = abapGit-Projekt: Startordner "{ $folder }", Ordnerlogik { $logic }, { $objects } Objekte in { $packages } Paketen, { $files } Quelldateien.
cli-scope-saved = Der Umfang ist gespeichert. Er gilt ab dem nächsten Scan; der Code bleibt ein Projekt.
cli-scope-unchanged = Der Umfang bleibt, wie er war.
# Die Abfragebefehle symbols, usages, impact und context.
cli-cmd-symbols = Symbole im neuesten Snapshot eines Projekts nach Namen suchen (die Antwort des MCP-Werkzeugs search_symbols)
cli-cmd-usages = Auflisten, wo ein Symbol verwendet wird oder was es verwendet (die Antwort von find_usages)
cli-cmd-impact = Auflisten, was eine Änderung eines Symbols erreichen kann (die Antwort von impact_of_change)
cli-cmd-context = Signatur, Aufrufer, Abhängigkeiten, betroffene Dateien und Anmerkungen eines Symbols in einer Antwort (die Antwort von get_context)
cli-cmd-unused = Auflisten, für welche Symbole keine Verwendung gefunden wurde, mit dem Grund je Symbol (die Antwort von find_unused)
cli-cmd-rules = Prüft die Architekturregeln der Projektdatei gegen den neuesten Snapshot; schlägt nur bei Verstößen fehl, die die Baseline nicht kennt (die Antwort von check_rules)
cli-query-rules-head = Regeln: { $new } neu, { $held } in der Baseline, { $resolved } behoben.
cli-query-rules-held = { $entries ->
    [one] Baseline aktualisiert am { $date }: 1 Verstoß gilt jetzt als bekannt. Die Datei .codeskimr-baseline.toml gehört ins Repository.
   *[other] Baseline aktualisiert am { $date }: { $entries } Verstöße gelten jetzt als bekannt. Die Datei .codeskimr-baseline.toml gehört ins Repository.
}
cli-query-rules-coverage = { $checked } Verweise geprüft. { $uncertain } weitere blieben außen vor, weil der Auflöser sich beim Ziel nicht sicher ist. Symbolpaare darunter, die eine Regel verletzen würden: { $possible }. { $narrowed } Stellen nennen mehrere Kandidaten, von denen einer erlaubt ist; sie sind nicht mitgezählt.
cli-query-rules-possible-head = Mögliche Verstöße (nicht gezählt und nicht in der Baseline; sie zeigen nur, wo man hinsehen sollte, Stufe 2 macht sie sicher):
cli-query-rules-possible-rule = { $rule }:
cli-query-rules-possible-line = { $from } -> { $to }  { $path }:{ $line }:{ $column }
cli-query-rules-place = { $path }:{ $line }:{ $column }
cli-query-rules-none = Die Projektdatei legt keine Architekturregeln fest.
cli-query-rules-rule = { $rule }: { $new } neu von { $total }
cli-query-rules-line = { $from } -> { $to }  { $path }:{ $line }:{ $column }  ({ $held ->
        [true] bekannt
       *[other] NEU
    }, { $places ->
        [one] 1 Stelle
       *[other] { $places } Stellen
    })
cli-arg-explain = Jede Fundstelle jedes Verstoßes auflisten, nicht nur die erste
cli-arg-hold = Die Baseline aktualisieren statt prüfen: alle jetzigen Verstöße gelten als bekannt; schreibt .codeskimr-baseline.toml neben die Projektdatei (nur Ordnerprojekte)
cli-query-rules-cycle-line = { $chain }  ({ $modules } Module, schwächste Kante { $weakest ->
        [one] 1 Verweis
       *[other] { $weakest } Verweise
    } an { $places ->
        [one] 1 Stelle
       *[other] { $places } Stellen
    }; aufgelöst über { $edges ->
        [one] 1 Kante
       *[other] { $edges } Kanten
    }, { $held ->
        [true] bekannt
       *[other] NEU
    })
cli-arg-query-text = Teil des Symbolnamens; die Zeichen müssen in dieser Reihenfolge vorkommen
cli-arg-query-symbol = Id oder qualifizierter Name des Symbols
cli-arg-query-project = Id des Projekts, oder der Ordner oder die Git-URL, aus der es gescannt wurde (Standard: der aktuelle Ordner)
cli-arg-kind-filter = Nur Symbole dieser Art, etwa class, function oder constant
cli-arg-direction = incoming (wer das Symbol verwendet, Standard) oder outgoing (was es verwendet)
cli-arg-depth = Schritte, die die Suche geht (mindestens 1; ohne Angabe der eingestellte Standard)
cli-arg-include-tests = Verweise aus Testcode mitzählen
cli-arg-budget = Wie viel die Antwort enthält: short, medium (Standard) oder long
cli-arg-unused-kind = Nur diese Symbole: all (Standard), types oder functions
cli-arg-language-filter = Nur Symbole dieser Sprache, etwa csharp oder python
cli-arg-assessment = Nur Symbole mit dieser Einschätzung: likely, public oder approximate
cli-arg-reason = Nur Symbole mit dieser Begründung: private, internal, public oder approximate
cli-cmd-preview-rename = Zeigen, was ein neuer Name für ein Symbol träfe: Stellen im Code, Namenskonflikte und Text-Treffer; ändert nichts (die Antwort von preview_rename)
cli-arg-query-new-name = Der neue Name: Buchstaben, Ziffern und Unterstriche, nicht mit einer Ziffer beginnend
cli-rename-head = Umbenennen prüfen: { $name } -> { $new }. CodeSkimr ändert nichts.
cli-rename-sites = Stellen, die angepasst werden müssten: { $shown } in { $files } Dateien ({ $verified } vom Indexer geprüft)
cli-rename-declaration-line = { $path }:{ $line }:{ $column }  Deklaration
cli-rename-conflicts = Namenskonflikte ({ $shown } von { $total }):
cli-rename-conflict-line = { $kind } { $name }  { $path }  ({ $clash ->
        [true] gleiche Signatur: beide stoßen zusammen
       *[other] andere Signatur: vielleicht ein Überladen
    })
cli-rename-texts = Text-Treffer, die CodeSkimr nicht zuordnen kann; bitte selbst prüfen ({ $shown } von { $total }):
cli-rename-text-line = { $path }:{ $line }  { $kind }  { $text }
cli-rename-not-searched = Der Projektordner wurde nicht nach Text durchsucht (kein Recht, Quelltext zu lesen, oder das Projekt ist kein Ordner). Zeichenketten, Konfiguration und Dokumentation fehlen deshalb.
cli-rename-public = Das Symbol ist öffentlich. Aufrufer außerhalb dieses Projekts sieht CodeSkimr nicht.
cli-rename-disclaimer = CodeSkimr sagt nicht, ob der Code danach kompiliert. Das prüft der Compiler.
cli-query-none = Nichts gefunden.
cli-query-symbol-line = { $kind } { $name }  { $path }  (Id { $id })
cli-query-usage-line = { $path }:{ $line }:{ $column }  { $kind }, { $confidence }, in { $name }
cli-query-impact-line = Schritt { $depth }  { $kind } { $name }  { $path }
cli-query-bridge-head = Über Brücken-Regeln, vom Projekt deklariert und nicht geprüft ({ $shown } von { $total }):
cli-query-bridge-line = { $path }  { $kind } { $name }  Regel { $rule }: { $contract }
cli-query-similar-line = { $percent } %  { $kind } { $name }  { $path }:{ $line }-{ $end }
cli-query-constant-line = { $name }  { $path }  { $signature }
cli-query-constant-bare-line = { $name }  { $path }
cli-query-keys-head = Schlüssel:
cli-query-key-line = { $kind } { $name }  { $path }:{ $line }
cli-query-keys-not-searched = Konfigurations- und Übersetzungsschlüssel wurden nicht durchsucht: dafür braucht es das Recht, Quellcode zu lesen, und ein Projekt, das ein Ordner ist.
cli-query-unused-line = { $kind } { $name }  { $path }  ({ $assessment }, { $reason })
cli-query-unused-left-out = Durch die Ausnahmeliste ausgenommen ({ $shown } von { $total }):
cli-query-unused-left-out-line = { $kind } { $name }  { $path }  weil: { $text }
cli-query-cut = Die Antwort wurde auf die eingestellte Grenze gekürzt; mit --limit mehr, mit --json die Gesamtzahlen.
cli-query-preliminary = Vorläufig: Einige Treffer stammen nur aus der Namensauflösung und wurden von keinem Indexer (Stufe 2) geprüft.
cli-query-stale = Dateien haben sich seit dem letzten Scan geändert, die Antwort kann veraltet sein. Zuerst codeskimr scan ausführen.
cli-context-head = { $kind } { $name }  ({ $path }:{ $line })
cli-context-signature = Signatur: { $text }
cli-context-layer = Schicht: { $text }
cli-context-callers = Aufrufer ({ $shown } von { $total }):
cli-context-dependencies = Abhängig von ({ $shown } von { $total }):
cli-context-dependency-line = { $count } x { $kind } { $name }  { $path }
cli-context-files = Dateien, die eine Änderung erreichen kann ({ $shown } von { $total }):
cli-context-file = { $path }
cli-context-notes = Anmerkungen ({ $shown } von { $total }):
cli-context-note-line = { $kind }: { $text }
# Die Befehle scans, compare und change (ADR 0097).
cli-cmd-scans = Die aufbewahrten Scans eines Projekts auflisten, mit Zeit, Art, Dauer und geänderten Dateien (die Antwort des Befehls scans.list)
cli-cmd-snapshots = Die aufbewahrten Snapshots eines Projekts auflisten, mit Zeit, Commit, Dateien, Symbolen, den Scans, die jeden bestätigt haben, der Zeit je Speicherschritt und den Sprachen (die Antwort des Befehls snapshots.list)
cli-cmd-compare = Zwei Snapshots eines Projekts vergleichen: die hinzugekommenen, entfernten, geänderten und verschobenen Symbole, die neuen Schichtverstöße und Zyklen und die kritischen Symbole, die der Unterschied berührt
cli-cmd-change = Zeigen, was der Unterschied zwischen zwei Scans trifft: zu jedem entfernten Symbol und jedem Symbol mit geänderter Signatur oder Sichtbarkeit seine direkten Verwendungen, darunter die nicht angefassten (die Antwort des MCP-Werkzeugs impact_of_diff)
cli-arg-compare-project = Id des Projekts oder der Ordner oder die Git-URL, aus der es gescannt wurde (Standard: der aktuelle Ordner)
cli-arg-compare-base = Der ältere Stand: die Id eines Snapshots oder `tag:NAME`, `commit:HASH`, `branch:NAME` für einen Stand, den ein Scan gelesen hat (Standard: der Snapshot vor dem Ziel); `codeskimr snapshots` zeigt Ids, Tags und Zweige
cli-arg-compare-target = Id des neueren Snapshots (Standard: der neueste Snapshot)
cli-arg-markdown = Die Antwort als Markdown für einen Kommentar an einem Pull Request ausgeben; nicht zusammen mit --json
cli-arg-change-match = Nur Symbole, deren qualifizierter Name diesen Text enthält, ohne Beachtung der Schreibweise; gilt vor dem Kürzen der Listen und findet daher jeden Treffer
cli-arg-change-cause = Nur Symbole, denen dies geschah: added, changed, removed oder moved
cli-arg-change-kind = Nur Symbole dieser Art, etwa method oder class
cli-arg-change-public = Nur Symbole, die überall sichtbar sind
cli-arg-change-in-between = Nur Symbole, die nur ein älterer der mehreren --target-Snapshots hat (ADR 0278)
cli-arg-change-only-open = Nur Symbole mit Stellen, die keine Änderung berührt (die Checkliste der Verwendungen; bei change)
cli-arg-compare-metrics = Statt der geänderten Symbole auflisten, welche Objekte bei ihren Kennzahlen schlechter und welche besser wurden
cli-arg-metrics-worse = Nur die Objekte, die schlechter wurden (mit --metrics)
cli-arg-metrics-better = Nur die Objekte, die besser wurden (mit --metrics)
cli-arg-metrics-metric = Nur Objekte, bei denen sich eine dieser Kennzahlen bewegt hat, durch Kommas getrennt: loc, cc, mi, ce, instability (mit --metrics)
cli-arg-metrics-level = Die Ebene: module, type oder member (Standard: member; mit --metrics)
cli-cmd-similar = Funktionen finden, die einer Funktion oder einem Codestück im neuesten Snapshot ähneln (die Antwort des MCP-Werkzeugs find_similar_code): „Gibt es das schon?“
cli-cmd-constants = Konstanten, Konfigurations- und Übersetzungsschlüssel im neuesten Snapshot nach Namen finden (die Antwort des MCP-Werkzeugs find_constants)
cli-arg-constants-query = Teil des Konstantennamens; die Zeichen müssen in dieser Reihenfolge vorkommen, Groß- und Kleinschreibung ist egal
cli-arg-similar-file = Datei mit dem Code, der mit dem Projekt verglichen wird, am besten eine ganze Funktion; braucht --language
cli-arg-similar-language = Id des Sprachpakets, in dem der Code der Datei geschrieben ist, zum Beispiel csharp
cli-arg-similar-min = Kleinste Ähnlichkeit in Prozent, 1 bis 100 (der konfigurierte Standard, wenn weggelassen)
cli-cmd-modules = Zeigt die Module (Namespaces) des Projekts: Stellen hinein und heraus, Stabilität, die Zyklen zwischen Modulen mit den Abhängigkeiten, die sie beenden, die Abhängigkeiten gegen die Schichtung und die auffälligen Module (die Antwort von get_dependencies mit level module)
cli-arg-modules-depth = Namespaces auf ihre ersten N Segmente zusammenfassen (alle, wenn weggelassen)
cli-arg-modules-from = Das Modul, das vom anderen abhängt; zusammen mit --to werden die Stellen dieser Abhängigkeit statt der Module aufgelistet
cli-arg-modules-to = Das Modul, von dem abgehangen wird (mit --from)
cli-query-modules-none = Keine Module gefunden.
cli-query-modules-places-head = Stellen von { $from } -> { $to }: { $shown } von { $total } gezeigt.
cli-query-modules-place = { $path }:{ $line }  { $from } -> { $to }
cli-query-modules-places-none = Keine Stellen von { $from } -> { $to } gefunden.
cli-query-modules-head = Module: { $shown } von { $total } gezeigt, die am meisten verwendeten zuerst. ein: Stellen in anderen Modulen, die es nutzen; aus: Stellen darin, die andere Module nutzen; Stabilität = aus / (ein + aus).
cli-query-modules-line = { $name }{ $layer }  ein { $incoming }, aus { $outgoing }, Stabilität { $stability }{ $flags }
cli-query-modules-layer = [{ $name }]
cli-query-modules-stability = { $whole },{ $hundredths }
cli-query-modules-stability-none = keine
cli-query-modules-flag-cycle = im Zyklus
cli-query-modules-flag-violations = { $count ->
    [one] 1 Abhängigkeit gegen die Schichtung
   *[other] { $count } Abhängigkeiten gegen die Schichtung
}
cli-query-modules-cycles = Zyklen: { $shown }
cli-query-modules-cycle = { $modules } Module im Ring: { $chain }
cli-query-modules-resolve = Beenden lässt er sich mit dem Wegnehmen von { $from } -> { $to } ({ $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
})
cli-query-modules-possible-cycles = Mögliche Zyklen (nur über wahrscheinliche Verweise): { $shown }
cli-query-modules-possible-cycle = { $modules } Module im möglichen Ring: { $chain }
cli-query-modules-unsure = Nur wahrscheinlich: { $from } -> { $to } ({ $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
})
cli-query-modules-violations = Gegen die Schichtung: { $shown }
cli-query-modules-violation = { $from } ({ $from_layer }) -> { $to } ({ $to_layer }): { $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}
cli-query-modules-risks = Auffällig: { $shown }
cli-query-modules-risk = { $name } (Stabilität { $stability }) wird an { $incoming } Stellen genutzt und hängt von { $other } ab (Stabilität { $otherStability }), das sich häufiger ändert.

# The command syntax-errors (issue #713, ADR 0122).
cli-cmd-syntax-errors = Die Dateien des neuesten Snapshots auflisten, die der Parser mit Syntaxfehlern gelesen hat (die Antwort des Befehls scans.syntax_errors)
cli-syntax-errors-head = { $count ->
    [one] Eine Datei mit Syntaxfehlern:
   *[other] { $count } Dateien mit Syntaxfehlern:
}
cli-syntax-errors-none = Keine Datei mit Syntaxfehlern.
cli-syntax-errors-line = { $path }  ({ $language }, { $lines } Zeilen)
cli-syntax-errors-problem-missing = { $line }:{ $column }  erwartet `{ $detail }`
cli-syntax-errors-problem-unexpected = { $line }:{ $column }  unerwartet `{ $detail }`

# The command patterns (ADR 0152).
cli-cmd-patterns = Die Entwurfsmuster auflisten, die die Struktur des neuesten Snapshots zeigt (die Antwort des Befehls patterns.find); eine Näherung und ein Hinweis, kein Gütesiegel
cli-arg-pattern = Nur die Fundstellen dieses Musters (die Kennung seiner Lektion, zum Beispiel observer)
cli-arg-certainty = Nur die Fundstellen dieser Sicherheit
cli-arg-patterns-sort = Die Fundstellen vor dem Kürzen nach dieser Spalte sortieren: pattern, symbol, path, role oder certainty
cli-arg-patterns-descending = Mit --sort: letzter Text zuerst
cli-patterns-none = Kein Entwurfsmuster gefunden.
cli-patterns-head = { $count ->
    [one] Eine Fundstelle eines Entwurfsmusters (eine Näherung, kein Gütesiegel):
   *[other] { $count } Fundstellen von Entwurfsmustern (eine Näherung, kein Gütesiegel):
}
cli-patterns-line = { $pattern }  { $role }  { $name }  { $path }  ({ $certainty })
cli-patterns-truncated = Die Suche hat an ihrer Grenze aufgehört: { $count } weitere Fundstellen stehen nicht in der Liste.
cli-patterns-not-judged = Für diese Sprachen nicht beurteilt: { $languages }.

# The command coupling (ADR 0220).
cli-cmd-coupling = Listet Dateipaare, deren Inhalt sich in denselben Scans geändert hat, mit der Kopplung in Prozent und ob der Code eine Abhängigkeit zwischen ihnen kennt (die Antwort des MCP-Werkzeugs find_change_coupling); beruht auf Scans, nicht auf Git, also ein Hinweis und kein Beweis
cli-arg-min-shared = Gemeinsame Scans, die ein Paar mindestens braucht
cli-arg-hidden = Nur Paare ohne Abhängigkeit im Code
cli-coupling-none = Kein Dateipaar mit genug gemeinsamen Scans gefunden.
cli-coupling-head = { $count ->
    [one] Ein Dateipaar, das sich in denselben Scans geändert hat:
   *[other] { $count } Dateipaare, die sich in denselben Scans geändert haben:
}
cli-coupling-line = { $a }  { $b }  { $shared } gemeinsame Scans  { $coupling } %  ({ $kind })
cli-coupling-hidden = versteckt: keine Abhängigkeit im Code
cli-coupling-in-code = Abhängigkeit im Code
cli-coupling-scans = { $scans } Scans gelesen, { $skipped } übersprungen (Massenänderungen und Scans nach einem Update). Ein Scan kann mehrere Commits bündeln.

# The command db-sizes (ADR 0125).
cli-cmd-db-sizes = Zeigen, wie viel Platz jede Tabelle und jeder Index der Datenbankdatei eines Projekts belegt (die Antwort des Befehls projects.database_sizes); bei einer Datei von vielen Gigabyte dauert das Minuten und sollte nicht neben einem Scan laufen (die Protokolldatei wächst dabei)
cli-db-sizes-head = Datenbankdatei: { $used } belegt, { $free } frei (Seite { $page })
cli-db-sizes-line = { $name } ({ $kind }): { $size }, davon { $unused } ungenutzt, { $cells } Zellen
cli-db-sizes-none = Die Datenbankdatei enthält keine Tabelle.
cli-db-sizes-size = { $whole },{ $tenths } { $unit }
cli-db-sizes-size-bytes = { $whole } { $unit }
# The command compact (ADR 0133).
cli-cmd-compact = Die Datenbankdatei eines Projekts verkleinern, indem sie ohne ihre freien Seiten neu geschrieben wird (der Befehl projects.compact); braucht freien Plattenplatz in doppelter Höhe des belegten Platzes plus 1 GiB, dauert bei einer Datei von vielen Gigabyte Minuten und bricht ab, wenn ein Scan läuft
cli-compact-done = Datenbankdatei verkleinert: { $before } vorher, { $after } nachher

# The command bridges (ADR 0126).
cli-cmd-bridges = Die Brücken-Regeln eines Projekts und ihre Verknüpfungen im neuesten Snapshot auflisten (die Antwort des Befehls bridges.show)
cli-bridges-none = Das Projekt hat keine Brücken-Regeln. Sie stehen in der Projektdatei .codeskimr.toml.
cli-bridges-rule = { $name } ({ $kind }, { $contract }): { $count ->
    [one] 1 Verknüpfung
   *[other] { $count } Verknüpfungen
}
cli-bridges-rule-wide = { $name } ({ $kind }, { $contract }): zu weit gefasst, sie würde { $count } Verknüpfungen machen und macht deshalb keine ({ $code })
cli-bridges-link = { $from } ({ $fromPath }) nutzt { $to } ({ $toPath })
cli-bridges-unscanned = Es gibt noch keinen Scan, die Regeln verknüpfen deshalb noch nichts. Scannen Sie das Projekt, um die Verknüpfungen zu sehen.
cli-bridges-rule-unscanned = { $name } ({ $kind }, { $contract })
# The command retention (ADR 0133).
cli-cmd-retention = Anzeigen oder einstellen, wie viele letzte Scans ein Projekt in der Liste „Letzte Scans“ zeigt; Snapshots löscht keine Zahl, nur du selbst in der Liste
cli-retention-saved = Gespeichert.
cli-arg-retention-recent = So viele letzte Scans in der Liste „Letzte Scans“ behalten (mindestens 1, höchstens die Grenze scans.recent_max oder der Standard, wenn der größer ist)
cli-arg-retention-recent-default = Zurück zur Standardzahl scans.recent_count für die letzten Scans
cli-retention-recent-line = Letzte Scans: { $count } ({ $source }), höchstens { $max } können eingestellt werden
cli-retention-recent-own = Zahl des Projekts
cli-retention-recent-default = Standard scans.recent_count

# Der Befehl layers suggest (ADR 0145).
cli-cmd-layers = Mit den Schichten eines Projekts arbeiten
cli-cmd-layers-suggest = Schichten aus den gemessenen Abhängigkeiten des neuesten Snapshots vorschlagen (die Antwort des Befehls layers.suggest); ohne --write wird nichts geschrieben
cli-arg-layers-max = Höchstens so viele Schichten vorschlagen (Standard ist graph.suggest_max_layers)
cli-arg-layers-write = Den Vorschlag in die Schichten der .codeskimr.toml schreiben
cli-arg-layers-yes = Schichten ersetzen, die die Datei schon hat
cli-layers-head = Vorgeschlagene Schichten: { $count } aus { $references } Verweisen, die unterste zuerst
cli-layers-line = { $name }: { $namespaces }
cli-layers-line-uses = { $name } (darf { $layers } nutzen): { $namespaces }
cli-layers-back-head = Abhängigkeiten gegen die Schichtung: { $count }
cli-layers-back = { $from } ({ $from_layer }) nutzt { $to } ({ $to_layer }), { $count } Verweise
cli-layers-unplaced = Keine Abhängigkeit berührt sie, darum keine Schicht: { $names }
cli-layers-none = Der neueste Snapshot hat keine Abhängigkeiten zwischen Namensräumen, darum gibt es nichts vorzuschlagen.
cli-layers-written = In die Schichten der .codeskimr.toml geschrieben.
cli-layers-exist = Nicht geschrieben: die Datei hat schon Schichten. Den Befehl mit --write --yes noch einmal starten, um sie zu ersetzen.
cli-layers-hint = Es wurde nichts geschrieben. Mit --write kommt der Vorschlag in die .codeskimr.toml.
cli-cmd-instructions = Anweisungen für Agenten (nur lesen; schreiben und freigeben in der App)
cli-cmd-instructions-list = Die Anweisungen eines Projekts auflisten
cli-cmd-instructions-get = Eine Anweisung mit Text und offenen Vorschlägen zeigen
cli-arg-instruction = Nummer der Anweisung
cli-instruction-line = Nr. { $id } [{ $status }/{ $origin }/{ $visibility }] { $title } ({ $scope })
cli-instruction-none = Keine Anweisungen.
cli-instruction-proposal = Vorschlag Nr. { $id } von { $author } (angegebener Name, nicht geprüft): { $title }
cli-cmd-compare-symbols = Den Code zweier Symbole oder zweier Stellen in Dateien nebeneinander mit den abweichenden Zeilen zeigen (die Antwort des Befehls symbols.compare). Eine Seite ist die Id eines Symbols, ein qualifizierter Name oder Pfad:erste-letzte
cli-arg-compare-left = Die erste Seite: Id oder qualifizierter Name eines Symbols oder Pfad:erste-letzte
cli-arg-compare-right = Die zweite Seite: Id oder qualifizierter Name eines Symbols oder Pfad:erste-letzte
cli-arg-compare-ignore-whitespace = Zeilen, die sich nur in Leerraum unterscheiden, gelten als gleich
cli-compare-symbols-head = { $left } mit { $right } verglichen: { $removed ->
    [one] 1 Zeile
   *[other] { $removed } Zeilen
} nur links, { $added } nur rechts, { $changed } geändert
cli-compare-symbols-left = Links
cli-compare-symbols-right = Rechts
cli-compare-symbols-side = { $side }: { $name } ({ $place }) { $figures }
cli-compare-symbols-similarity = Ähnlichkeit: { $percent } %
cli-compare-symbols-skipped = Eine Seite ist länger als compare.max_lines, ihre Zeilen werden deshalb nicht einzeln verglichen.
cli-compare-symbols-same = Die Zeilen beider Seiten sind gleich.
cli-cmd-explain = Zeigen, wie der Code einer Funktion, Methode oder eines Konstruktors abläuft, als Gliederung seines Ablaufdiagramms (die Antwort des Befehls symbols.explain): die Schritte, Verzweigungen und Schleifen mit ihren Zeilen und den Ausgängen von jedem
cli-arg-explain-mode = Die Darstellung; bisher gibt es nur das Ablaufdiagramm
cli-explain-head = { $name } ({ $kind }, { $language }), Zeilen { $first }-{ $last }
cli-explain-stale = Die Datei des Symbols hat sich seit dem letzten Scan geändert; die Zeilen passen vielleicht nicht mehr zum Symbol.
cli-explain-node = { $index }: { $kind }
cli-explain-ways = -> { $ways }
cli-explain-way = { $kind } { $to }
cli-explain-kind-start = Start
cli-explain-kind-step = Schritt
cli-explain-kind-decision = Verzweigung
cli-explain-kind-loop = Schleife
cli-explain-kind-guard = try
cli-explain-kind-return = return
cli-explain-kind-throw = throw
cli-explain-kind-end = Ende
cli-explain-way-next = weiter
cli-explain-way-yes = wahr
cli-explain-way-no = falsch
cli-explain-way-case = Fall
cli-explain-way-handler = Handler
cli-explain-way-back = zurück
cli-cmd-path = Den kürzesten Aufrufweg von einem Symbol zu einem anderen finden (die Antwort von find_path)
cli-arg-path-from = Das Symbol, bei dem der Weg beginnt: Id oder qualifizierter Name
cli-arg-path-to = Das Symbol, bei dem der Weg endet: Id oder qualifizierter Name
cli-arg-path-count = Wie viele Wege gelistet werden (3 ohne Angabe, höchstens 5)
cli-path-route = Weg { $number }: { $length } Schritte, { $confidence }: { $chain } (Schichten: { $layers })
cli-path-step =   { $from } -> { $to } bei { $path }:{ $line } ({ $confidence }{ $alternatives ->
    [0] {""}
   *[other] , { $alternatives } weitere mögliche Ziele
 })
cli-path-none = Kein Weg gefunden bis zur Tiefe { $depth }. Das heißt nicht, dass es zur Laufzeit keinen gibt (Reflection, Konfiguration und Ereignisse bilden keine Kante).
cli-path-cut = Eine Grenze hat die Suche beendet, bevor sie fertig war.
cli-cmd-tests = Sagen, welche Tests ein Symbol erreichen oder welcher Code von keinem Test erreicht wird (die Antwort von find_tests; Erreichbarkeit im Aufrufgraphen, keine Zeilenabdeckung)
cli-arg-tests-symbol = Das Symbol, dessen Tests aufgelistet werden (Id oder qualifizierter Name); ohne Angabe wird der Code gelistet, den kein Test erreicht
cli-arg-tests-filter = Welche Symbole die Liste enthält: needs_test (Standard), not_reached, indirect oder all
cli-arg-tests-visibility = Nur Symbole mit dieser Sichtbarkeit, etwa public
cli-arg-tests-only-checked = Nur Wege aus sicheren Verweisen zählen; ein vermuteter Weg zählt als keiner
cli-arg-tests-sort = Die Liste vor dem Kürzen nach dieser Spalte sortieren: name, path, visibility, usages oder state
cli-arg-tests-descending = Mit --sort: größter Wert (oder letzter Text) zuerst
cli-query-tests-count-failed = Die Zählung der Erreichbarkeit ist fehlgeschlagen, deshalb zeigt jedes Symbol „nicht erreicht“.
cli-query-tests-not-counted = Die Erreichbarkeit wurde nicht gezählt: das Projekt hat mehr Verweise, als die Zählung durchläuft, deshalb zeigt jedes Symbol „nicht erreicht“.
cli-query-tests-head = { $shown } Aufrufbare, { $total } von keinem Test erreicht, { $count } nur indirekt, { $kept } Tests
cli-query-tests-line = { $kind } { $name }  { $path }  ({ $reason })
cli-query-tests-symbol-line = { $name }  { $path }  ({ $count } Schritte, geprüft: { $reason })
cli-compare-symbols-stale = Die Datei von { $side } hat sich seit dem letzten Scan geändert; die Zeilen passen vielleicht nicht mehr zum Symbol.

cli-cmd-mcp-stats = Zeigen, was Agenten mit den MCP-Werkzeugen tun: Aufrufe, Sitzungen, Antwortgrößen und nie benutzte Werkzeuge
cli-arg-stats-client = Nur die Aufrufe dieses Clients
cli-arg-stats-tool = Nur die Aufrufe dieses Werkzeugs
cli-arg-stats-errors-only = Nur die Aufrufe, die fehlgeschlagen sind
cli-arg-stats-since-days = Nur die Aufrufe der letzten Tage (Anzahl der Tage)
cli-mcp-stats-none = Keine Aufrufe im MCP-Log.
cli-mcp-stats-head = { $calls } Aufrufe in { $sessions ->
    [one] einer Sitzung
   *[other] { $sessions } Sitzungen
} (Median { $median } je Sitzung), { $errors } fehlgeschlagen ({ $percent } %), Antworten { $bytes } Bytes, etwa { $tokens } Token.
cli-mcp-stats-tool = { $tool }: { $calls } Aufrufe, { $errors } fehlgeschlagen, Antwort im Median { $median } Bytes, 95 % bis { $high } Bytes, Median { $duration } ms
cli-mcp-stats-codes =   { $tool } schlug fehl mit: { $codes }
cli-mcp-stats-reason =   { $tool } zuletzt wegen: { $reason }
cli-mcp-stats-never = Nie aufgerufen: { $tools }
cli-mcp-stats-all-called = Jedes Werkzeug des Servers wurde mindestens einmal aufgerufen.
cli-mcp-stats-list = Werkzeugliste: { $offered } Werkzeuge, { $bytes } Bytes, etwa { $tokens } Token je Sitzung.
cli-cmd-agent-setup = Die Texte ausgeben, die einen Agenten für ein Projekt einrichten: den Eintrag des MCP-Servers, Anweisungen für CLAUDE.md und Beispiel-Hooks. Es wird nichts geschrieben
cli-agent-setup-part = Das gehört in { $file }:
cli-agent-setup-note = CodeSkimr hat nichts geschrieben: Kopieren Sie die Texte selbst in Ihre Dateien.
cli-cmd-mcp-functions = Anzeigen, welche MCP-Werkzeuge Agenten nutzen dürfen (nur lesen; geschaltet wird in der App unter Einstellungen > MCP > Funktionen und in den Projekteinstellungen)
cli-cmd-mcp-functions-get = Die Schalter der MCP-Werkzeuge anzeigen: die der App, oder mit --project die eines Projekts
cli-mcp-functions-app = MCP-Werkzeuge der App
cli-mcp-functions-project = MCP-Werkzeuge des Projekts { $project }
cli-mcp-functions-group = { $group }: { $on } von { $count } an
cli-mcp-functions-off = { "  " }aus: { $tools }
cli-mcp-functions-locked-mark = { " " }(von der App ausgeschaltet)
cli-cmd-trace = Einen eingefügten Stacktrace (.NET oder Java) den Symbolen des neuesten Snapshots zuordnen: je Frame das Symbol, seine Datei und Zeilen und wie sicher die Zuordnung ist; nichts wird gebaut oder ausgeführt, und der Pfad aus dem Trace wird nie geöffnet
cli-arg-trace-file = Die Datei mit dem Trace, oder - für die Standardeingabe
cli-arg-trace-snapshot = Der Scan, dessen Snapshot der Trace zugeordnet wird (eine Nummer aus dem Befehl scans); standardmäßig der neueste
cli-arg-trace-language = Die Sprache des Traces: csharp oder java; standardmäßig am Text erkannt
cli-trace-head = Stacktrace ({ $language }), { $count } Frames
cli-trace-cut = Der Text war länger als die Grenzen; der Rest wurde nicht gelesen.
cli-trace-sure = { $index }: sicher: { $name } ({ $path }, Zeilen { $first }-{ $last })
cli-trace-probable = { $index }: wahrscheinlich: { $name } ({ $path }, Zeilen { $first }-{ $last }); die Datei hat sich seit dem Trace vielleicht geändert
cli-trace-choice = { $index }: { $count } Symbole passen, der Trace sagt nicht, welches
cli-trace-candidate = { "    " }{ $name } ({ $path }, Zeilen { $first }-{ $last })
cli-trace-not-found = { $index }: kein Symbol des Snapshots passt
cli-trace-outside = { $index }: Code des Frameworks oder einer Bibliothek, nicht Teil des Projekts
