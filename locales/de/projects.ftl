# Projektübersicht.

projects-title = Projekte
projects-summary =
    { $projects ->
        [one] { $projects } Projekt
       *[other] { $projects } Projekte
    } · { $types ->
        [one] { $types } Typ
       *[other] { $types } Typen
    }
projects-new = Neues Projekt
projects-new-title = Neues Projekt
projects-field-source = Quelle
projects-field-branch = Branch
projects-field-name = Anzeigename
projects-name-hint = Nur eine Beschriftung: Ordner und Nummer bleiben gleich. Leer lassen, dann gilt der vorgeschlagene Name.
projects-rename = { $name } umbenennen
projects-rename-button = Umbenennen
projects-rename-field = Neuer Anzeigename für { $name }
projects-rename-save = Speichern
projects-rename-saving = Wird gespeichert
projects-rename-cancel = Abbrechen
projects-add-and-scan = Hinzufügen & scannen
projects-column-project = Projekt
projects-column-source = Quelle
projects-column-languages = Sprachen
projects-column-types = Typen
projects-column-loc = LOC
projects-column-last-scan = Letzter Scan
projects-column-status = Status
projects-column-actions = Aktionen
projects-hint-keys = Enter öffnet · R zeigt den Scan · N neues Projekt

projects-source-placeholder = Ordner oder Git-URL einfügen – oder Ordner hierher ziehen
projects-source-folder = Ordner
projects-source-git = Git
projects-status-current = aktuell
projects-status-running = Scan läuft
projects-status-running-terminal = Scan läuft (in der Konsole)
projects-status-running-watch = Scan läuft (Beobachtungsmodus der Konsole)
projects-status-running-mcp = Scan läuft (durch einen Agenten)
projects-status-running-level2 = Stufe 2 läuft
projects-status-unscanned = nicht gescannt
projects-scan-full = vollständig
projects-scan-incremental = inkrementell
projects-scan-seconds = { $seconds } s
projects-scan-time = { $mode } · { $seconds }
projects-adding = Scanne
projects-drop-without-path = Der Browser verrät nicht, wo ein abgelegter Ordner liegt. Füge den Ordner stattdessen als Text in das Feld ein.
projects-load-failed = Die Projektliste konnte nicht geladen werden.
projects-open = { $name } öffnen
projects-list-label = Projekte
projects-language-mix = { $name } { $percent } %
projects-remove-button = Entfernen
projects-remove = Projekt { $name } entfernen
projects-remove-title = Projekt „{ $name }“ entfernen?
projects-remove-effect-data = Die Projektdatei wird gelöscht, mit allen Scans, Ergebnissen, Notizen und Aufgaben des Projekts.
projects-remove-effect-data-size = Die Projektdatei ({ $size }) wird gelöscht, mit allen Scans, Ergebnissen, Notizen und Aufgaben des Projekts.
projects-remove-effect-instructions =
    Darunter sind { $instructions ->
        [one] 1 freigegebene Anweisung
       *[other] { $instructions } freigegebene Anweisungen
    } und { $proposals ->
        [one] 1 offener Vorschlag
       *[other] { $proposals } offene Vorschläge
    }, von Menschen geschrieben und nicht aus dem Code ableitbar. Wer sie behalten will, exportiert sie vorher in der Ansicht „Anweisungen“.
projects-remove-effect-files = Die Dateien des Projekts bleiben unberührt.
projects-remove-effect-credentials = Gespeicherte Zugangsdaten bleiben im Schlüsselspeicher erhalten.
projects-remove-keys = Esc abbrechen
projects-dialog-close = Schließen
projects-new-keys = Esc schließen · Enter hinzufügen
projects-field-address = Adresse des Repositorys
projects-field-optional = optional
projects-remove-confirm = Endgültig entfernen
projects-remove-cancel = Abbrechen
projects-remove-subs-label = Was geschieht mit den { $count } Unterprojekten?
projects-remove-subs-keep = Als eigene Projekte behalten
projects-remove-subs-remove = Mit entfernen
projects-removing = Wird gelöscht …
projects-removal-interrupted = Löschen unterbrochen
projects-never = nie
projects-header = { $summary } · { $hints }

projects-tools-title = Werkzeuge für genaue Verwendungen (Stufe 2): { $name }
projects-tools-missing-count =
    { $count ->
        [one] 1 Werkzeug fehlt
       *[other] { $count } Werkzeuge fehlen
    }
projects-tools-warning = Ohne diese Werkzeuge bleiben die Verwendungen der genannten Sprachen ungeprüft.
projects-tools-state-missing = fehlt
projects-tools-state-not-runnable = gefunden, startet aber nicht: { $found }
projects-tools-state-not-runnable-silent = gefunden, startet aber nicht
projects-tools-state-too-old = zu alt: { $found } installiert, { $required } gefordert
projects-tools-state-not-tested = Version nicht geprüft: { $found } installiert, geprüft wurde mit { $required }; sie wird trotzdem verwendet
projects-tools-state-too-new = zu neu: { $found } installiert, mehr, als das Projekt erlaubt (es nennt { $required }); ohne passende installierte Version schlägt Stufe 2 fehl
projects-tools-state-unknown = Version nicht lesbar (gefordert: { $required })
projects-tools-for = für { $languages }
projects-tools-purpose = Wofür: { $text }
projects-tools-install = So bekommst du es: { $text }
projects-tools-ready-languages = Stufe 2 kann laufen für: { $languages }
projects-tools-all-ready = Alle Werkzeuge sind vorhanden.
projects-tools-no-level2 = Keine Sprache dieses Projekts hat schon Stufe 2.
projects-tools-unchecked = Die Werkzeuge wurden noch nicht geprüft.
projects-tools-check-again = Erneut prüfen
projects-tools-checking = Prüfe
projects-tools-checked = Zuletzt geprüft: { $when }

projects-credential-label = Zugangsdaten
projects-credential-none = Keine (nur öffentliches Repository)
projects-credential-new = Neue Zugangsdaten speichern
projects-credential-name = Name
projects-credential-user = Benutzername
projects-credential-secret = Token oder Passwort
projects-credential-save = Zugangsdaten speichern
projects-credential-saving = Speichere
projects-credential-saved = { $name } gespeichert
projects-credential-hint = Das Geheimnis landet im Schlüsselspeicher dieses Rechners und wird nie wieder angezeigt.

projects-level2-column = Stufe 2
projects-level2-switch-label = Stufe 2 für { $name }
projects-level2-no-language-hint = Nicht möglich: Für keine Sprache dieses Projekts gibt es eine genaue Prüfung (Stufe 2).
projects-level2-state-on = an
projects-level2-state-off = aus
projects-level2-state-not-enabled = nicht freigeschaltet
projects-level2-state-locked = gesperrt
projects-level2-state-no-language = nicht möglich
projects-level2-state-unknown = unbekannt
projects-level2-title = Stufe 2 für genaue Verwendungen: { $name }
projects-level2-explain-on = Stufe 2 ist an. Der nächste Scan prüft Verwendungen genau, soweit die Werkzeuge für die Sprachen des Projekts installiert sind.
projects-level2-explain-off = Stufe 2 ist aus, Scans bleiben bei Stufe 1. Zum Einschalten bestätigst du in einem Konsolenfenster, dass Build-Werkzeuge dieses Projekts laufen dürfen.
projects-level2-explain-not-enabled = Stufe 2 ist auf diesem Rechner nicht freigeschaltet. CodeSkimr ändert diese Einstellung nie selbst. Trage diese zwei Zeilen in deine Konfigurationsdatei config.toml ein, speichere sie und starte CodeSkimr neu:
projects-level2-config-file = Datei: in deiner config.toml im Datenordner
projects-level2-explain-locked = Stufe 2 ist gesperrt. Ein Team-Server führt keine Build-Werkzeuge aus.
projects-level2-explain-no-language = Stufe 2 ist für dieses Projekt nicht möglich: Für keine seiner Sprachen gibt es eine genaue Prüfung. Die Verweise bleiben Näherungen aus Stufe 1.
projects-level2-explain-unknown = Der Zustand von Stufe 2 konnte nicht gelesen werden.
projects-level2-check-again = Zustand neu lesen
projects-level2-switch-on = Einschalten
projects-level2-container-title = Container
projects-level2-container-engine = Engine
projects-level2-container-engine-none = nicht gewählt
projects-level2-container-engine-docker = Docker
projects-level2-container-engine-podman = Podman
projects-level2-container-root = Root-Daemon
projects-level2-container-root-released = freigegeben
projects-level2-container-root-refused = nicht freigegeben
projects-level2-container-copy = Befehl kopieren
projects-level2-container-hint = Änderungen nur in der Konsole, denn eine Webseite darf nie bestimmen, was mit Ihren Rechten läuft. Der Button kopiert den Befehl; bei der Engine tippen Sie docker, podman oder none dahinter.
projects-level2-opening = Das Konsolenfenster wird geöffnet …
projects-level2-waiting-title = Bestätigung im Konsolenfenster abschließen
projects-level2-waiting-text = Um { $time } wurde ein Fenster geöffnet. Lies dort die Warnung und tippe zur Bestätigung den Projektnamen ein. Diese Seite fragt regelmäßig nach und zeigt das Ergebnis hier. Falls du nicht geklickt hast, schließe das Fenster.
projects-level2-waiting-state = Warte auf die Bestätigung …
projects-level2-waiting-cancel = Warten abbrechen
projects-level2-waiting-pause = Nach dem Öffnen eines Fensters gilt eine Pause von { $seconds } Sekunden. Wenn du das Fenster schließt und zu früh erneut klickst, antwortet der Server mit einem Pausenhinweis (API-504). Warte dann kurz und versuche es noch einmal.
projects-level2-cancelled = Das Warten wurde beendet. Es wurde nichts bestätigt, Stufe 2 bleibt aus. Du kannst erneut einschalten.
projects-level2-timed-out = Nicht bestätigt: Die Bestätigung ist nicht rechtzeitig angekommen. Schließe das Konsolenfenster, falls es noch offen ist. Du kannst es erneut versuchen, indem du einschaltest.
projects-level2-copy-title = Bestätigung in einem Terminal abschließen
projects-level2-copy-text = Auf diesem Rechner kann von hier aus kein Konsolenfenster geöffnet werden. Führe diesen Befehl in einem Terminal aus und tippe auf Nachfrage den Projektnamen ein:
projects-level2-copy = Kopieren
projects-level2-copied = Kopiert
projects-level2-command-label = Befehl zum Bestätigen von Stufe 2 für { $name }
projects-level2-revoke-ask = Stufe 2 für { $name } ausschalten?
projects-level2-revoke-text = Geprüfte Ergebnisse bleiben bis zum nächsten Scan erhalten. Der nächste Scan läuft nur mit Stufe 1.
projects-level2-revoke-yes = Ja, ausschalten
projects-level2-revoke-no = Abbrechen
projects-level2-revoking = Wird ausgeschaltet …
projects-level2-revoked = Stufe 2 ist aus. Geprüfte Ergebnisse bleiben bis zum nächsten Scan erhalten. Der nächste Scan läuft nur mit Stufe 1.
projects-level2-rescan = Erneut scannen
projects-level2-retry-wait = Warte { $seconds } Sekunden und schalte dann erneut ein.
projects-credential-settings = Zugangsdaten in den Einstellungen verwalten
projects-field-source-kind = Quelle
projects-source-placeholder-folder = Ordner einfügen – oder einen Ordner hierher ziehen
projects-source-placeholder-git = Adresse eines Git-Repositorys einfügen
projects-report-origin-terminal = Terminal
projects-report-origin-browser = Browser
projects-report-origin-watch = Watch-Modus
projects-report-origin-mcp = MCP
projects-report-line = Stufe { $level } ({ $origin })
projects-report-counts = { $checked } geprüft, { $skipped } übersprungen, { $failed } fehlgeschlagen
projects-report-stale = { $count } Dateien seitdem geändert
projects-report-failed-workspaces =
    { $count ->
        [one] 1 Workspace ist nicht durchgelaufen und bleibt auf Stufe 1
       *[other] { $count } Workspaces sind nicht durchgelaufen und bleiben auf Stufe 1
    }
projects-report-failed-code = Stufe 2 fehlgeschlagen ({ $code })
projects-report-title = Letzter Lauf von Stufe 2: { $time } ({ $origin })
projects-report-title-not-run = Letzter Scan: { $time } ({ $origin }). Stufe 2 ist dabei nicht gelaufen.
projects-report-none = Für dieses Projekt ist noch kein Lauf von Stufe 2 gespeichert.
projects-report-checked = { $language }: geprüft, { $files } Dateien
projects-report-checked-stale = { $language }: geprüft, { $files } Dateien, { $stale } seitdem geändert
projects-report-skipped = { $language }: übersprungen, { $reason }
projects-report-failed = { $language }: fehlgeschlagen ({ $code }) – { $text }
projects-report-group-failed = Fehlgeschlagen
projects-report-group-failed-count = { $count ->
    [one] 1 Sprache braucht Aufmerksamkeit
   *[other] { $count } Sprachen brauchen Aufmerksamkeit
  }
projects-report-group-skipped = Stufe 2 übersprungen
projects-report-group-skipped-count = { $count ->
    [one] 1 Sprache: Stufe 1 ist erfolgt, für Stufe 2 fehlt eine Voraussetzung
   *[other] { $count } Sprachen: Stufe 1 ist erfolgt, für Stufe 2 fehlt eine Voraussetzung
  }
projects-report-group-waiting = Stufe 2 wartet
projects-report-group-waiting-count = { $count ->
    [one] 1 Sprache: Stufe 1 ist erfolgt, Stufe 2 nicht erneut gestartet
   *[other] { $count } Sprachen: Stufe 1 ist erfolgt, Stufe 2 nicht erneut gestartet
  }
projects-report-group-checked = Geprüft
projects-report-group-checked-count = { $count ->
    [one] 1 Sprache
   *[other] { $count } Sprachen
  }
projects-report-group-no-level2 = Keine Stufe 2 verfügbar
projects-report-group-no-level2-count = { $count ->
    [one] 1 Sprache, dafür gibt es noch keine genaue Prüfung
   *[other] { $count } Sprachen, dafür gibt es noch keine genaue Prüfung
  }
projects-report-no-level2-note = Ihre Verweise bleiben Näherungen aus Stufe 1.
projects-report-switched-off = Stufe 2 ist für dieses Projekt aus oder nicht bestätigt. Oben einschalten und bestätigen, um { $count ->
    [one] 1 Sprache
   *[other] { $count } Sprachen
  } genau zu prüfen: { $languages }.
projects-report-chip = { $language } · { $files } Dateien
projects-report-chip-failed-workspaces =
    { $count ->
        [one] 1 Workspace nicht durchgelaufen
       *[other] { $count } Workspaces nicht durchgelaufen
    }
projects-report-chip-none = { $language } · 0 Dateien · vermutlich von keiner Konfigurationsdatei des Werkzeugs erfasst (z. B. tsconfig.json ohne allowJs), bleibt auf Stufe 1
projects-report-chip-stale = { $language } · { $files } Dateien · { $stale } veraltet
projects-report-chip-older = Ergebnis von { $time }, älter als die letzte Codeänderung
projects-report-todo = Was tun: { $text }
projects-report-action-rescan = Erneut prüfen
projects-report-action-tools = Zu Werkzeuge
projects-report-todo-not-permitted = Stufe 2 im Browser oder im Terminal starten, nicht im Watch-Modus oder per MCP.
projects-report-todo-not-confirmed = Stufe 2 oben einschalten und bestätigen, dann erneut scannen.
projects-report-todo-tools-unavailable = Werkzeug installieren oder aktualisieren (siehe Reiter Werkzeuge).
projects-report-todo-no-project-file = Legen Sie die Projektdatei in den Projektordner oder in den Ordner des Codes; Unterordner findet CodeSkimr selbst, ein eigenes Projekt ist nicht nötig. Liegt der Ordner außerhalb des Umfangs des Projekts, nehmen Sie ihn wieder auf (`codeskimr scope`).
projects-report-todo-stale = Neu scannen.
projects-report-todo-too-little-material = Nichts zu tun: Von dieser Sprache gibt es zu wenig Code im Projekt. Soll sie nicht geprüft werden, nehmen Sie sie im Reiter „Umfang“ aus.
projects-report-todo-retry = Erneut prüfen.
projects-report-todo-later = Später erneut scannen.
projects-report-todo-RES-504 = Speichergrenze dieses Indexers erhöhen: Einstellungen, Reiter Analyse, „Speicher je Indexer“ (oder level2.max_memory_mb für alle Indexer in der Konfiguration), dann erneut prüfen. Ein Node.js-Indexer bekommt drei Viertel der Grenze als Heap; ein sehr großes TypeScript-Projekt kann 16.000 MB oder mehr brauchen.
projects-report-todo-RES-502 = Zeitgrenze erhöhen (level2.timeout_seconds in der Konfiguration), dann erneut prüfen.
projects-report-todo-RES-503 = Ausgabegrenze erhöhen (level2.max_output_bytes in der Konfiguration), dann erneut prüfen.
projects-report-todo-RES-601 = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan): Am Anfang der Ausgabe des Indexers steht, was schiefging. Das beheben, dann erneut prüfen.
projects-report-todo-RES-601-rust = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan). Steht dort, dass eine Rust-Toolchain fehlt, installieren Sie sie wie im Protokoll genannt („rustup toolchain install“ im Projektordner), dann erneut prüfen.
projects-report-todo-RES-601-csharp = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan). Prüfen, ob „dotnet build“ im Projektordner funktioniert und das .NET-SDK zum Projekt passt: Steht im Protokoll „A compatible .NET SDK was not found“, passt keines der installierten SDKs zu global.json („dotnet --list-sdks“ zeigt sie). Das SDK installieren, das global.json nennt, oder rollForward dort lockern, dann erneut prüfen.
projects-report-todo-RES-601-java = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan). Prüfen, ob das Projekt mit seinem Build-Werkzeug (Gradle oder Maven) baut und ein passendes JDK installiert ist, dann erneut prüfen.
projects-report-todo-RES-601-node = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan). Prüfen, ob Node.js installiert ist und die Abhängigkeiten des Projekts installiert sind („npm install“ im Projektordner), dann erneut prüfen.
projects-report-todo-RES-601-python = Protokoll ansehen (Umgebungsvariable CODESKIMR_LOG=info beim Scan). Prüfen, ob Node.js installiert ist (der Python-Indexer braucht es) und die Python-Umgebung des Projekts gefunden wird, dann erneut prüfen.
projects-report-failed-note = Der letzte Lauf ist fehlgeschlagen. Für Dateien, die sich nicht geändert haben, können Ergebnisse eines früheren Laufs bleiben.
projects-report-reason-not-permitted = dieser Scan-Weg darf keine Indexer starten
projects-report-reason-not-confirmed = Stufe 2 ist für dieses Projekt nicht bestätigt
projects-report-reason-tools-unavailable = der Indexer oder ein Werkzeug dazu fehlt, ist zu alt oder startet nicht
projects-report-reason-too-little-material = zu wenige Verwendungen von Symbolen des Projekts für ein Urteil (zum Beispiel nur ein paar Hilfsskripte); die Verweise der Stufe 1 bleiben
projects-report-reason-no-project-file = im Projektordner fehlt eine Projektdatei, die der Indexer braucht
projects-report-reason-no-project-file-rust = keine Cargo.toml im Projektordner, darüber oder in einem Ordner der Rust-Dateien gefunden
projects-report-reason-no-project-file-csharp = keine .sln, .slnx oder .csproj im Projektordner, darüber oder in einem Ordner der C#-Dateien gefunden
projects-report-reason-no-project-file-java = nicht anwendbar: kein Maven- oder Gradle-Projekt (pom.xml oder build.gradle) im Projektordner oder darüber gefunden
projects-report-reason-stale = alle Dateien haben sich seit dem Lauf geändert
projects-report-reason-cancelled = abgebrochen
projects-report-reason-busy = nicht erneut gestartet, weil ein anderer Lauf von Stufe 2 aktiv war; frühere geprüfte Ergebnisse bleiben bestehen
projects-report-reason-paused = wegen der Pause nach dem letzten Lauf nicht erneut gestartet; frühere geprüfte Ergebnisse bleiben bestehen
projects-level2-running = Stufe 2 läuft ({ $language })
projects-level2-running-importing = Stufe 2 übernimmt Ergebnisse ({ $language })
projects-level2-running-unknown = Stufe 2 läuft
projects-level2-cancel = Stufe 2 abbrechen
projects-level2-cancel-note = Beim Abbrechen bleibt das Ergebnis von Stufe 1 erhalten.
projects-level2-build-note = Stufe 2 führt die Build-Werkzeuge des Projekts aus, bei einem Git-Projekt nach dem Abholen neuen Codes. Das kann Minuten dauern.
projects-level2-stage1-only = Nur Stufe 1
projects-level2-stage1-only-hint = Ein schneller Scan ohne Build-Werkzeuge.
projects-level2-full-rescan = Vollständig neu scannen
projects-level2-full-rescan-hint = Liest alle Dateien neu ein, nicht nur die Änderungen (wie „codeskimr scan“ in der Konsole).
projects-level2-scan-title = Scan
projects-level2-finished = Stufe 2 ist beendet: { $checked } geprüft, { $skipped } übersprungen, { $failed } fehlgeschlagen.
projects-level2-not-started-not-permitted = Stufe 2 wurde nicht gestartet: Dieses Programm darf hier keine Indexer starten. Stufe 1 ist gespeichert.
projects-level2-not-started-not-confirmed = Stufe 2 wurde nicht gestartet: Stufe 2 ist für dieses Projekt nicht bestätigt (im Reiter „Genaue Prüfung“ bestätigen). Oben einschalten, dann erneut scannen. Stufe 1 ist gespeichert.
projects-level2-not-started-busy = Stufe 2 wurde nicht gestartet: Ein anderer Lauf von Stufe 2 ist aktiv. Stufe 1 ist gespeichert; scanne erneut, wenn der Lauf beendet ist.
projects-level2-not-started-paused = Stufe 2 wurde nicht gestartet: Nach einem Lauf gilt eine Pause. Stufe 1 ist gespeichert; scanne in einer Minute erneut.
projects-browse = Durchsuchen
projects-browse-waiting-title = Ordner-Dialog geöffnet
projects-browse-waiting-text = Wähle im Fenster des Betriebssystems einen Ordner. Das Fenster kann hinter diesem Fenster liegen. Diese Seite wartet, bis du auswählst oder abbrichst.
projects-browse-give-up = Warten abbrechen
projects-browse-done = Ordner übernommen. Prüfe den Ordner und klicke auf „Hinzufügen & scannen“.

projects-new-short = Neu
projects-filter-label = Projekte filtern
projects-filter-placeholder = Projekte filtern …
projects-filter-none = Kein Projekt passt.
projects-tabs-label = Abschnitte des Projekts
projects-tab-overview = Übersicht
projects-tab-scan = Scan
projects-tab-level2 = Genaue Prüfung (Stufe 2)
projects-tab-tools = Werkzeuge
projects-tile-types = Typen
projects-tile-lines = Zeilen
projects-tile-files = Dateien
projects-tile-last-scan = Letzter Scan
projects-state-level2-failed = Genaue Prüfung fehlgeschlagen
projects-note-level2-failed = Die genaue Prüfung (Stufe 2) ist für { $languages } fehlgeschlagen ({ $code }). Die Struktur ist vollständig, Verwendungen in diesen Sprachen sind nur angenähert. Einzelheiten stehen im Reiter „Genaue Prüfung (Stufe 2)“.
projects-languages-title = Sprachen
projects-column-share = Anteil
projects-column-accuracy = Genauigkeit
projects-accuracy-exact = Genau (Stufe 2)
projects-accuracy-approximate = Näherung (Stufe 1)
projects-accuracy-failed = Stufe 2 fehlgeschlagen
projects-card-last-scan = Letzter Scan
projects-card-tools = Werkzeuge
projects-card-tools-ok = alle vorhanden
projects-card-database = Datenbank
projects-card-left-out = { $count } ausgelassen
projects-db-state-ok = vorhanden
projects-db-state-missing = fehlt
projects-db-state-removing = wird entfernt
projects-db-state-unreadable = Datei nicht lesbar
projects-db-size = Größe { $size }
projects-db-unavailable = Noch nicht verfügbar.
projects-db-copy = Speicherort kopieren
projects-db-copied = Kopiert
projects-card-places = Speicherorte
projects-places-intro = Das legt CodeSkimr für dieses Git-Projekt auf diesem Rechner ab.
projects-place-clone = Klon des Repositorys
projects-place-clone-hint = Wird gelesen, nie geschrieben. Bleibt bis „Projekt entfernen“.
projects-place-file = Lokale Projektdatei
projects-place-file-hint = Schichten, Regeln und Baseline. Hier schreibt CodeSkimr hin.
projects-place-missing = noch nicht vorhanden
projects-place-copy = Pfad kopieren
projects-place-copied = Kopiert
projects-place-clone-copy-label = Pfad des Klons kopieren
projects-place-file-copy-label = Pfad der lokalen Projektdatei kopieren
projects-source-line = { $parts }
projects-scan-start-hint = Starte einen Scan mit „Neu scannen“; sein Fortschritt erscheint hier.
projects-language-percent = { $percent } %
projects-open-explorer = Im Explorer öffnen
projects-list-progress = Scan-Fortschritt von { $name }

projects-tab-scope = Umfang
projects-tab-scope-unsaved = Ungespeicherte Änderungen
projects-scope-title = Was wird in diesem Projekt erfasst?
projects-scope-subtitle = Gilt für alle Scans dieses Projekts. Der Code bleibt ein Projekt, auch wenn mehrere Teile darin liegen.
projects-scope-loading = Der Umfang wird gelesen …
projects-scope-languages = Sprachen
projects-scope-languages-label = Sprachen, die erfasst werden
projects-scope-folders = Ordner
projects-scope-folders-label = Ordner, die erfasst werden
projects-scope-root = Der Projektordner
projects-scope-root-count = { $covered } von { $total } Ordnern
projects-scope-root-all = Alle Ordner wieder aufnehmen
projects-scope-files = { $count } Dateien
projects-scope-stage2 = Stufe 2: { $files }
projects-scope-language-left-out = Sprache abgewählt
projects-scope-folder-inherited = über einen übergeordneten Ordner ausgelassen
projects-scope-folder-left-out = abgewählt
projects-scope-folders-more = { $count } weitere Ordner werden nicht aufgelistet.
projects-scope-search = Ordner suchen …
projects-scope-search-empty = Kein Ordner passt zur Suche.
projects-scope-fold-off-search = Während der Suche ist der Baum immer aufgeklappt.
projects-scope-fold-off-flat = Kein Ordner hat Unterordner.
projects-scope-expand-all = Alle aufklappen
projects-scope-collapse-all = Alle zuklappen
projects-scope-folder-open = Ordner zuklappen
projects-scope-folder-closed = Ordner aufklappen
projects-scope-info = Ein Ordner mit einer Projektdatei (package.json, Cargo.toml, .sln) nutzt die genaue Prüfung (Stufe 2) im selben Projekt. Ein eigenes Projekt ist dafür nicht nötig.
projects-scope-footer = Änderungen gelten ab dem nächsten Scan.
projects-scope-reset = Zurücksetzen
projects-scope-save = Speichern & neu scannen
projects-scope-saving = Wird gespeichert
projects-scope-changes-title = Das ändert sich beim nächsten Scan
projects-scope-change-language = { $count } Dateien in { $language } verschwinden aus dem Projekt.
projects-scope-change-folder = { $count } Dateien im Ordner „{ $folder }“ verschwinden aus dem Projekt.
projects-scope-change-notes = Notizen an Symbolen, die verschwinden, bleiben erhalten, zeigen aber „nicht mehr erfasst“.
projects-scope-change-back = Wieder aufgenommen: { $names }. Die Dateien kommen beim Scan hinzu.
projects-scope-change-level2 = Die genaue Prüfung (Stufe 2) gilt nur für das, was erfasst bleibt.
projects-scope-cancel = Abbrechen
projects-scope-apply = Übernehmen & neu scannen
projects-scope-hint-title = Dieser Code ist schon im Projekt „{ $project }“.
projects-scope-hint-text = Der Ordner { $folder } liegt im Projekt und wird dort mit seinen Sprachen und der genauen Prüfung erfasst. Du kannst ihn trotzdem als eigenes Projekt anlegen; dann liegt er zweimal vor.
projects-scope-hint-inside = Im Projekt „{ $project }“ erfassen
projects-scope-hint-own = Trotzdem als eigenes Projekt hinzufügen
projects-scope-hint-next = Weiter
projects-scope-hint-inside-note = Nichts wird doppelt gelesen. Empfohlen, wenn du den Zusammenhang sehen willst.
projects-scope-hint-own-note = Eigene Datenbank, eigene Scans. Der Code wird ein zweites Mal gelesen und gespeichert.

projects-abapgit-title = abapGit-Repository
projects-abapgit-logic-prefix = Präfix
projects-abapgit-logic-full = voll
projects-abapgit-found = Die Objekte liegen in { $folder } (Ordnerlogik { $logic }): { $packages } Pakete, { $files } Dateien mit Quelltext.
projects-abapgit-folder-root = dem Projektordner
projects-abapgit-defaults = Es wurde keine .abapgit.xml gelesen, deshalb gelten die Voreinstellungen (Ordner src, Logik prefix).
projects-abapgit-kinds = Objekte nach Art
projects-abapgit-limits = ABAP wird als Näherung gelesen (Basisstufe): ohne Sichtbarkeit, ohne genaue Verwendungen, Namen in Kleinschreibung und noch ohne die genaue Prüfung der Stufe 2.
projects-abapgit-hint-title = Das ist ein abapGit-Repository
projects-abapgit-hint-text = Es wird als ABAP gelesen: { $objects } Objekte in { $packages } Paketen, unterhalb von { $folder } (Ordnerlogik { $logic }). Im Explorer ist jedes Paket ein eigener Ordner.
projects-abapgit-missed-title = ABAP-Dateien gefunden, aber kein abapGit-Aufbau erkannt
projects-abapgit-missed-text = Das Projekt hat ABAP-Dateien, aber keine .abapgit.xml und keine Objekte unter src/. Die Dateien werden wie sonst gelesen und der Explorer zeigt den Ordner jeder Datei als Paket, aber der abapGit-Aufbau (Startordner, Ordnerlogik) wird nicht angewendet. Mit einer .abapgit.xml im Projektordner gilt er.
projects-scope-nothing-changed = Es wurde nichts geändert.
projects-scope-parent-left-out = Der übergeordnete Ordner ist ausgeschlossen, daher auch dieser.

# The dialog with the breakdown of the database file of a project (console: db-sizes, issue #923).
projects-db-sizes-open = Speicherbelegung anzeigen
projects-db-sizes-open-hint = Zeigt, wie viel Platz jede Tabelle und jeder Index der Datei belegt
projects-db-sizes-running = Während ein Scan läuft nicht möglich: Die Datei wird gerade geschrieben.
projects-db-sizes-no-file = Nicht möglich: Die Datei des Projekts fehlt oder lässt sich nicht lesen.
projects-db-sizes-title = Speicherbelegung von „{ $name }“
projects-db-sizes-file = Datei
projects-db-sizes-used = Belegt
projects-db-sizes-free = Frei
projects-db-sizes-note = Es werden alle Seiten der Datei gelesen, bei einer Datei von vielen Gigabyte dauert das Minuten. Starten Sie währenddessen keinen Scan, die Protokolldatei wächst sonst.
projects-db-sizes-measuring = Die Datei wird gemessen …
projects-db-sizes-failed = Die Größen konnten nicht gelesen werden.
projects-db-sizes-empty = Die Datei enthält keine Tabelle.
projects-db-sizes-column-name = Name
projects-db-sizes-column-kind = Art
projects-db-sizes-column-size = Größe
projects-db-sizes-column-share = Anteil
projects-db-sizes-column-unused = Ungenutzt
projects-db-sizes-column-cells = Zellen
projects-db-sizes-kind-table = Tabelle
projects-db-sizes-kind-index = Index
projects-db-sizes-sum-hint = „Datei“ ist die Größe auf der Platte einschließlich des Schreibprotokolls (WAL); „Belegt“ und „Frei“ zählen nur die Hauptdatei. Die drei Zahlen ergeben deshalb keine Summe.
projects-db-sizes-cells-hint = Ungefähr die Zeilen oder Einträge; die inneren Seiten des Baums zählen mit.
projects-db-sizes-measure-again = Neu messen
projects-db-sizes-copy = Als Text kopieren
projects-db-sizes-copied = Kopiert
projects-db-sizes-close = Schließen
projects-db-sizes-compact = Datei verkleinern
projects-db-sizes-compact-hint = Schreibt die Datei ohne ihre freien Seiten neu. Braucht freien Plattenplatz in doppelter Höhe des belegten Platzes plus 1 GiB und dauert bei einer Datei von vielen Gigabyte Minuten.
projects-db-sizes-compact-little = Lohnt nicht: weniger als ein Zehntel der Datei ist frei.
projects-db-sizes-compact-running = Nicht möglich, solange ein Scan läuft: die Datei wird gerade geschrieben.
projects-db-sizes-compacting = Die Datei wird verkleinert …
projects-db-sizes-compacted = Von { $before } auf { $after } verkleinert.
projects-db-sizes-compact-failed = Die Datei konnte nicht verkleinert werden.

# What a table or index of the database file is (tooltip of the table of sizes).
projects-db-about-symbol-references = Jede Stelle, an der ein Symbol ein anderes verwendet (Aufruf, Typ, Vererbung), mit Position. Ein vollständiger Scan schreibt sie neu.
projects-db-about-pending-references = Die Namen so, wie sie in jeder Datei stehen, aufgelöst oder nicht. Ein inkrementeller Scan löst sie gegen die geänderten Symbole neu auf.
projects-db-about-fingerprints = Fingerabdrücke der Syntax jedes Aufrufbaren; mit ihnen findet man ähnlichen und doppelten Code.
projects-db-about-symbol-rows = Die Symbole der Dateien (Typen, Funktionen, Member) mit Name, Ort, Signatur und Dokumentation.
projects-db-about-search-index = Die Namen der Symbole, aufbereitet für die Suche.
projects-db-about-metric-rows = Messwerte je Symbol, etwa Zeilen und Komplexität.
projects-db-about-symbol-statistics = Eine Zeile je Typ und Aufrufbarem für die Statistik: Nutzungszahlen, Messwerte, Testkennzeichen und Sortierplatz.
projects-db-about-symbol-test-reach = Die Reichweite der Tests: je Symbol, das ein Test erreicht, die Schritte zum nächsten Test, ob der Weg sicher ist, und dieser Test.
projects-db-about-usage-counts = Wie oft jedes Symbol direkt verwendet wird, nach einem Scan gezählt.
projects-db-about-member-links = Die Klasse zu Methoden, die in einer anderen Datei stehen als ihre Klasse, je Scan; sie hängt von den Dateien des Scans ab.
projects-db-about-coupling-rows = Kopplungswerte je Symbol (eingehend, ausgehend, Instabilität); sie hängen von Verweisen über Dateien ab und gehören deshalb zu einem Scan.
projects-db-about-files = Die Dateien jedes Scans mit Dateiname, Sprache und Inhalts-Hash.
projects-db-about-type-summary = Eine aufbereitete Zusammenfassung jedes Typs für das Diagramm und die Detailansicht.
projects-db-about-file-syntax-problems = Dateien mit Syntaxfehlern und was das Problem ist.
projects-db-about-statistics-facets = Zahlen je Gruppe für die Filter der Statistik.
projects-db-about-statistics-complexity = Zahlen je Komplexitätsklasse für die Statistik.
projects-db-about-statistics-languages = Summen der Verweise je Sprache für die Statistik.
projects-db-about-snapshots = Eine Zeile je behaltenem Snapshot: Zeit, Art und Summen.
projects-db-about-alert = Warnungen des Projekts; sie hängen nicht von den behaltenen Snapshots ab.
projects-db-about-annotation = Anmerkungen, die Nutzer an Symbole geschrieben haben; sie gehören zum Projekt, nicht zu einem Scan.
projects-db-about-annotation-baseline = Der Zustand eines kommentierten Symbols zur Zeit der Anmerkung, zum späteren Vergleich.
projects-db-about-agent-work = Die Branches und Ordner, denen ein Mensch folgt, weil ein Agent darin arbeitet: Phase, Gabelpunkt und Auftragstext; sie gehören zum Projekt, ihre Stände sind Basis-Snapshots mit eigener Aufbewahrung.
projects-db-about-review = Prüfungen einer Änderung, die ein Mensch macht: ein Name, die Snapshots, die sie abdeckt, und wer sie angelegt hat; sie gehören zum Projekt, nicht zu einem Scan.
projects-db-about-review-objection = Was ein Mensch an einem Eintrag einer Prüfung beanstandet hat: die Art, den eingetippten Grund und den Zustand des Eintrags, um später zu erkennen, dass er verbessert wurde.
projects-db-about-review-item = Was ein Mensch mit jedem Symbol und jeder Datei einer Prüfung getan hat: offen, geprüft oder später, samt dem gesehenen Zustand, um zu erkennen, was sich wieder geändert hat.
projects-db-about-instruction = Anweisungen für Agenten und Menschen zum Projekt (ADR 0153): Titel, Text, Geltungsbereich, wer sie geschrieben hat und ob ein Mensch sie freigegeben hat. Sie gehören zum Projekt, nicht zu einem Scan.
projects-db-about-instruction-proposal = Änderungen, die Agenten für eine Anweisung mit freigegebenem Text vorschlagen; ein Vorschlag ersetzt diesen Text nie, bevor ein Mensch ihn freigibt.
projects-db-about-instruction-decision = Die letzten Entscheidungen über Anweisungen: nur Titel, Ergebnis (freigegeben oder abgelehnt) und Zeitpunkt, nie der Text und kein Name.
projects-db-about-identity = Die Kennung dieser Installation, um ihre Projektdateien von fremden zu unterscheiden.
projects-db-about-layer-graph = Die Kanten zwischen den Schichten des Projekts und ob eine eine Regel verletzt.
projects-db-about-layer-namespaces = Welche Namensräume zu welcher Schicht gehören.
projects-db-about-layer-uses = Welche Schichten eine Schicht verwenden darf.
projects-db-about-layers = Die Schichten des Projekts, wie die Regeldatei sie festlegt.
projects-db-about-level2-consent = Ob die Nutzung von Stufe 2 (Prüfung mit Sprachwerkzeugen) erlaubt wurde.
projects-db-about-level2-container = Welche Container-Engine Stufe 2 für das Projekt ausführt und ob ein Daemon, der als root läuft, freigegeben wurde.
projects-db-about-explain-answers = Die gespeicherten Antworten der KI-Erklärung (Text des Anbieters, mit Name und Pfad des Symbols). Nie der gesendete Quelltext.
projects-db-about-agent-explanations = Die Erklärungen, die Agenten zu Symbolen geschrieben haben (Text, optional Änderungsnotiz, Name des schreibenden Clients, mit Name und Pfad des Symbols). Nie Quelltext.
projects-db-about-explain-answers-fts = Der Suchindex über die gespeicherten Antworten der KI-Erklärung (die Wörter der Antworten).
projects-db-about-explain-answers-fts-data = Die Segmente des Suchindex über die gespeicherten Antworten.
projects-db-about-explain-answers-fts-idx = Das Segmentverzeichnis des Suchindex über die gespeicherten Antworten.
projects-db-about-explain-answers-fts-content = Der Text der gespeicherten Antworten, wie ihn der Suchindex hält.
projects-db-about-explain-answers-fts-docsize = Die Größen der gespeicherten Antworten für die Rangfolge des Suchindex.
projects-db-about-explain-answers-fts-config = Die Einstellungen des Suchindex über die gespeicherten Antworten.
projects-db-about-trend-points = Die Kennzahlen jedes Scans (Größe, Komplexität, Kopplung, Syntaxprobleme), die nach dem Löschen der Snapshots bleiben, für die spätere Trend-Ansicht. Nur Zahlen.
projects-db-about-file-trend = Der Verlauf einzelner Dateien über die Scans (geänderter Inhalt, Komplexität, Zeilen), der nach dem Löschen der Snapshots bleibt, für die Hotspot-Ansicht. Nur Dateinamen und Zahlen.
projects-db-about-level2-languages = Die Sprachen, die Stufe 2 im letzten Scan geprüft hat.
projects-db-about-level2-reports = Was Stufe 2 im letzten Scan gemeldet hat.
projects-db-about-parse-times = Zeiten, die der Scan beim Lesen der Dateien gemessen hat.
projects-db-about-project-settings = Einstellungen dieses Projekts, etwa die Zahl behaltener Snapshots.
projects-db-about-projects = Die eine Zeile dieses Projekts.
projects-db-about-git-salt = Das Salz der Autorenschlüssel des Git-Verlaufs; es verlässt diese Datei nie.
projects-db-about-git-ticket-settings = Die Ticketmuster und die Link-Vorlage des Git-Verlaufs dieses Projekts.
projects-db-about-git-authors = Die Autoren der gespeicherten Commits: ein gesalzener Hash, ein Pseudonym und, solange Namen angezeigt werden, der Name.
projects-db-about-git-commits = Die Commits des Git-Verlaufs: Hash, Zeit, Autorenschlüssel, Betreff und Zweig.
projects-db-about-git-file-changes = Die Dateien, die jeder Commit geändert hat, mit der Zahl der hinzugefügten und entfernten Zeilen.
projects-db-about-git-blame-files = Die Dateien, deren Blame berechnet wurde: Stand des Repositorys, Zahl der Zeilen und Zeitpunkt.
projects-db-about-git-blame-hunks = Die Zeilenläufe jedes Blames mit dem Autorenschlüssel, der die Zeilen heute hält.
projects-db-about-git-knowledge-state = Der Stand der Wissensverteilung: Commit, bei dem sie gelesen wurde, Tiefe, Zeitpunkt und ob sie unvollständig ist.
projects-db-about-git-knowledge-modules = Die Module der Wissensverteilung mit ihren Zeilen, den Zeilen ohne Person und dem Busfaktor.
projects-db-about-git-knowledge-persons = Die Zeilen, die eine Person in einem Modul hält, als Autorenschlüssel und nie als Name.
projects-db-about-git-tickets = Die Tickets, die die Betreffzeilen der Commits nennen.
projects-db-about-convention-checked = Die Snapshots, für die nach dem Scan die Prüfung der Code-Regeln gelaufen ist.
projects-db-about-convention-places = Die Dateien und Funktionsnamen der Befunde der Code-Regeln, die die Baseline nicht hält, je Snapshot. Kein Quelltext.
projects-db-about-file-check-data = Was die Code-Regeln von den Funktionen einer Datei lesen, je Dateiinhalt gespeichert, damit die Prüfung nach dem Scan die Dateien nicht noch einmal liest. Kein Quelltext.
projects-db-about-scan-log = Eine Zeile für jeden gelaufenen Scan: Start, Ende und Ergebnis.
projects-db-about-scan-reports = Was der neueste Scan über sich sagt: Zeit, Stufe und Herkunft.
projects-db-about-scan-steps = Wie lange jeder Schritt beim Speichern eines Scans gedauert hat.
projects-db-about-scope-folders = Die Ordner, die dieses Projekt vom Scan ausnimmt.
projects-db-about-scope-languages = Die Sprachen, die dieses Projekt vom Scan ausnimmt.
projects-db-about-snapshot-left-out = Dateien, die der Scan ausgelassen hat, weil sie sich nicht analysieren ließen.
projects-db-about-snapshot-skipped-files = Dateien, die dauerhaft ausgelassen wurden, mit dem Code des Fehlers.
projects-db-about-snapshot-statistics = Für welche Testordner die Statistik gezählt wurde.
projects-db-about-snapshot-warnings = Die Warnungen eines Scans, eine Zeile je Fehlercode mit Anzahl.
projects-db-about-sqlite-schema = Die Liste aller Tabellen und Indizes, die SQLite selbst führt.
projects-db-about-sqlite-sequence = Zähler, die SQLite für automatische Nummern führt.
projects-db-about-tool-findings = Die auf diesem Rechner gefundenen Sprachwerkzeuge mit Version und Zustand.
projects-db-about-tool-reports = Wann die Sprachwerkzeuge zuletzt geprüft wurden.
projects-db-about-crate-roots = Die Cargo-Pakete eines Workspaces mit dem Modulsymbol ihrer Wurzeldatei; Imports anderer Pakete, die kein Symbol nennen, zählen als Verwendung dieses Moduls.
projects-db-about-references-by-target = Findet die Verwendungen eines Symbols schnell.
projects-db-about-references-by-source = Findet, was ein Symbol verwendet.
projects-db-about-references-by-file = Findet die Verweise einer Datei; der Scan braucht ihn, um sie zu ersetzen oder zu löschen.
projects-db-about-references-verified = Listet nur die geprüften Verweise, nach Datei.
projects-db-about-fingerprints-by-hash = Findet Code mit gleichem Fingerabdruck (Duplikate).
projects-db-about-pending-references-by-file = Findet die Namen einer Datei und ihrer Symbole.
projects-db-about-index-of = Ein Index der Tabelle {$table}: Er macht das Suchen dort schnell und braucht eigenen Platz.
projects-db-about-autoindex = Von SQLite angelegt, damit die Werte der Tabelle {$table} eindeutig bleiben.
projects-left-behind = Das Projekt ist entfernt, aber die Kopie des Git-Projekts konnte nicht gelöscht werden. Vermutlich hält ein anderes Programm eine Datei darin offen. Schließen Sie das Programm und löschen Sie diesen Ordner von Hand:
projects-repo-file-ignored-title = Die .codeskimr.toml im Repository wird ignoriert
projects-repo-file-ignored-text = Im Repository dieses Projekts liegt eine .codeskimr.toml. CodeSkimr liest sie nicht: Schichten, Regeln, Brücken und Einstellungen eines Git-Projekts stehen in einer lokalen Projektdatei von CodeSkimr. Lege sie auf den Seiten Schichten, Regeln und Konventionen an, oder lass einen Agenten sie über MCP schreiben. Oder übernimm die Datei aus dem Repository einmalig in die lokale Projektdatei.
projects-repo-file-adopt = Repo-Datei übernehmen
projects-repo-file-adopted = Übernommen. Das Projekt wird neu gescannt, damit Schichten und Regeln gelten.
projects-place-file-adopted = Aus Git einmalig übernommen
projects-place-file-adopted-title = Die .codeskimr.toml aus dem Repository wurde einmalig in die lokale Projektdatei übernommen. Die Datei im Repository wird nicht mehr gelesen.

projects-layout-label = Was liegt in diesem Ordner?
projects-layout-single-title = Ein Projekt
projects-layout-single-text = Der ganze Ordner wird als ein Projekt gescannt.
projects-layout-group-title = Mehrere Unterprojekte
projects-layout-group-text = Hauptprojekt „{ $name }“ mit eigenen Projekten, zum Beispiel backend und web.
projects-layout-next = Weiter: Ordner wählen
projects-group-title = Unterprojekte wählen
projects-group-searched = { $source } · durchsucht, noch nichts gescannt
projects-group-loading = Der Ordner wird durchsucht.
projects-group-filter = Ordner filtern
projects-group-suggestions = Alle Vorschläge
projects-group-will-create = Wird angelegt
projects-group-none-chosen = Wähle links einen oder mehrere Ordner.
projects-group-project-number = Projekt { $number }
projects-group-name-of = Name von Projekt { $number }
projects-group-new = neu
projects-group-main = Hauptprojekt „{ $name }“
projects-group-main-chip = Klammer
projects-group-main-text = Die übrigen Dateien werden nicht gescannt. Das Hauptprojekt hat keine eigenen Symbole; Suche, Explorer und Statistik arbeiten je Unterprojekt.
projects-group-block-same = gewählt
projects-group-block-inside = liegt in { $by }
projects-group-block-contains = enthält { $by }
projects-group-back = Zurück
projects-group-create = Anlegen und scannen ({ $count })
projects-list-subs = { $count } Unterprojekte
projects-list-fold = Unterprojekte von { $name } einklappen
projects-list-unfold = Unterprojekte von { $name } ausklappen
projects-main-label = Hauptprojekt
projects-summary-subs = { $projects } Projekte (davon { $subs } Unterprojekte)
projects-main-scan = Scannen
projects-main-scan-all = Alle scannen
projects-main-add-sub = Unterprojekt hinzufügen
projects-main-subs-title = Unterprojekte
projects-main-column-name = Unterprojekt
projects-main-column-folder = Ordner
projects-main-column-languages = Sprachen
projects-main-column-lines = Zeilen
projects-main-column-scan = Letzter Scan
projects-main-column-state = Zustand
projects-main-column-actions = Aktionen
projects-main-note = Das Hauptprojekt hat keine eigenen Symbole. Suche, Explorer und Statistik arbeiten je Unterprojekt; über Unterprojekte hinweg gibt es nur die Brücken.

projects-card-credential = Zugangsdaten
projects-credential-card-none = Keine Zugangsdaten: Es lässt sich nur ein öffentliches Repository laden.
projects-credential-card-named = Meldet sich mit { $name } an.
projects-credential-card-hint = Ein privates Repository braucht gespeicherte Zugangsdaten, sonst scheitert der Scan.
projects-credential-change = Zugangsdaten wählen
projects-credential-dialog-title = Zugangsdaten von { $name }
projects-credential-dialog-note = Wählen Sie gespeicherte Zugangsdaten aus den Einstellungen. Im Projekt wird nur der Name gespeichert, das Geheimnis bleibt im Schlüsselspeicher dieses Rechners.
projects-credential-dialog-subs = Die Unterprojekte dieses Projekts nutzen dieselben Zugangsdaten.
projects-credential-dialog-settings = Gespeicherte Zugangsdaten öffnen
projects-credential-dialog-save = Speichern
projects-credential-dialog-saving = Speichert
projects-credential-dialog-cancel = Abbrechen
projects-credential-dialog-running = Für dieses Projekt läuft gerade ein Scan. Die Zugangsdaten lassen sich danach ändern.

projects-tab-git = Git-Verlauf
projects-git-read = Git-Verlauf lesen
projects-git-read-hint = Liest Commits (Autor, Zeit, Nachricht, geänderte Dateien). CodeSkimr schreibt nie ins Repository und kopiert keinen Quelltext. Standardmäßig aus und je Projekt einstellbar.
projects-git-depth = Verlauf
projects-git-depth-months = letzte { $months } Monate
projects-git-depth-all = alles
projects-git-display = Autoren anzeigen als
projects-git-display-off = Aus
projects-git-display-pseudonym = Pseudonym
projects-git-display-initials = Kürzel
projects-git-display-name = Name
projects-git-display-hint = Gilt nur in der Oberfläche. Exporte, REST, MCP und Berichte tragen nie Namen, es sei denn, Sie erlauben es unten.
projects-git-display-erases = Diese Anzeige behält keine Namen: die gespeicherten Namen werden endgültig gelöscht.
projects-git-names-in-exports = Namen in Exporten und MCP erlauben
projects-git-names-ask-title = Namen in Exporten erlauben
projects-git-names-ask = Namen von Personen verlassen dann dieses Programm in Exporten, über REST und über MCP. Erlauben Sie das nur, wenn alle Betroffenen sie sehen dürfen.
projects-git-names-allow = Namen erlauben
projects-git-cancel = Abbrechen
projects-git-stored = Gespeichert in der Projektdatenbank
projects-git-counts = { $commits } Commits von { $authors } Autoren
projects-git-update = Jetzt lesen
projects-git-update-off = Schalten Sie zuerst das Lesen ein.
projects-git-clear = Verlauf löschen
projects-git-clear-ask-title = Gespeicherten Verlauf löschen
projects-git-clear-ask = Löscht alle gespeicherten Commits, Änderungen, Tickets und Autoren. Die Einstellungen bleiben, ein neues Lesen ergibt also dieselben Pseudonyme.
projects-git-clear-confirm = Endgültig löschen
projects-git-started = Das Lesen läuft im Hintergrund. Es steht bei den Hintergrundprozessen.
projects-git-not-started = Es wurde nichts gestartet: Für dieses Projekt läuft schon ein Lesen, oder es konnte nicht starten.
projects-git-off-keeps = Das Ausschalten löscht nichts. Dafür gibt es „Verlauf löschen“.
projects-git-hashes = Autoren werden als gesalzene Hashes der E-Mail-Adresse gespeichert. Wer den Verlauf löscht, entfernt die gespeicherten Autoren; ein neues Lesen ergibt dieselben Pseudonyme.
projects-git-erase-ask-title = Gespeicherte Namen löschen
projects-git-erase-ask = Diese Anzeige behält keine Namen. Die jetzt gespeicherten Namen werden endgültig gelöscht. Zeigen Sie später wieder Namen an und lesen den Verlauf erneut, werden die Namen noch einmal aus dem Repository übernommen.
projects-git-erase-confirm = Namen löschen
projects-git-tickets = Tickets
projects-git-ticket-patterns = Eigene Ticketmuster
projects-git-ticket-patterns-hint = Höchstens 5 Muster, jedes ein regulärer Ausdruck. Eine Gruppe in Klammern ist die Ticketnummer, ohne Gruppe der ganze Treffer. Ohne Muster gilt die eingebaute Regel für #123 und KEY-123. Beim Hinzufügen oder Entfernen eines Musters werden alle gespeicherten Betreffzeilen neu gelesen.
projects-git-ticket-link = Link-Vorlage
projects-git-ticket-link-hint = Zum Beispiel https://tracker.example/browse/{"{id}"}. Nur https und http, {"{id}"} erst nach dem Host. Das Programm baut den Link aus der Nummer und fragt den Tracker nie ab. Leer heißt kein Link.
projects-git-ticket-link-save = Link-Vorlage speichern
projects-git-ticket-pattern-remove = Muster { $pattern } entfernen
projects-git-ticket-pattern-add = Muster hinzufügen
projects-git-ticket-pattern-new = Neues Ticketmuster
projects-tab-mcp = MCP
