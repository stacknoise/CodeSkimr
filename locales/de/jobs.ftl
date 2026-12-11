# Das Panel „Hintergrundprozesse“ (ADR 0123): alles, was im Hintergrund läuft oder lief.
jobs-button-none = Hintergrundprozesse, keine laufen
jobs-button-label = Hintergrundprozesse, { $count } laufen
jobs-button-failed = Hintergrundprozesse, { $count } laufen, ein Prozess ist fehlgeschlagen
jobs-title = Hintergrundprozesse
jobs-close = Schließen
jobs-tabs-label = Hintergrundprozesse nach Stand
jobs-tab-running = Laufend
jobs-tab-waiting = Wartend
jobs-tab-ended = Beendet
jobs-kind-scan = Scan
jobs-kind-scan-full = Scan (voll)
jobs-kind-scan-incremental = Scan (inkrementell)
jobs-kind-level2 = Stufe 2 prüfen
jobs-kind-level2-language = Stufe 2 prüfen ({ $language })
jobs-kind-stats = Statistik laden
jobs-kind-export = Export als HTML
jobs-kind-rules = Regeln prüfen
jobs-kind-compact = Datei verkleinern
jobs-kind-sweep = Alte Snapshots löschen
jobs-kind-ai-explain = KI-Erklärung
jobs-state-waiting = wartet
jobs-project = Projekt { $project }
jobs-since = seit { $time }
jobs-ago = vor { $time }
jobs-after = nach { $time }
jobs-count = { $done } von { $total }
jobs-count-unknown = Menge noch unbekannt
jobs-span-seconds = { $value } s
jobs-span-minutes = { $value } min
jobs-span-hours = { $value } h
jobs-cancel = Abbrechen
jobs-retry = Erneut
jobs-retry-why-running = Diese Arbeit läuft schon.
jobs-cancel-asked = Wird abgebrochen …
jobs-cancel-why-agent = Dieser Scan läuft in einem Agenten (MCP) und lässt sich von hier nicht abbrechen.
jobs-cancel-why-stopping = Das Abbrechen wurde angefragt; der Prozess hört am nächsten sicheren Punkt auf.
jobs-cancel-why-none = Dieser Prozess hat keine sichere Stelle zum Abbrechen.
jobs-cancel-failed = Das Abbrechen hat nicht geklappt.
jobs-empty-running = Gerade läuft nichts im Hintergrund.
jobs-empty-waiting = Es wartet nichts auf seinen Platz.
jobs-empty-ended = Noch ist nichts beendet.
jobs-scans-hint = Den Verlauf der Scans eines Projekts zeigt der Reiter „Scan“.
jobs-footer-running = Tipp: Abbrechen lässt bereits gespeicherte Daten unberührt.
jobs-footer-esc = Esc schließt
jobs-clear = Liste leeren
jobs-clear-note = Die letzten { $count } werden gemerkt
jobs-clear-failed = Die Liste ließ sich nicht leeren.
jobs-status-running =
    { $count ->
        [one] { $count } Hintergrundprozess läuft
       *[other] { $count } Hintergrundprozesse laufen
    }
jobs-status-none = keine Hintergrundprozesse
jobs-status-open = Panel der Hintergrundprozesse öffnen
jobs-details = Details
jobs-details-hide = Details ausblenden
jobs-details-none = Zu diesem Fehler sind keine Details gespeichert. Die Projektseite zeigt den letzten Stufe-2-Lauf im Reiter „Genaue Prüfung (Stufe 2)“; das Terminal zeigt mehr mit codeskimr scan.
