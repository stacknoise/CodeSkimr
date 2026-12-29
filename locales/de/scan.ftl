# Scan und Leistung.

scan-title = Scan und Leistung
scan-state-running = Scan läuft
scan-state-done = Scan abgeschlossen
scan-state-level1-done = Stufe 1 abgeschlossen · Stufe 2 läuft
scan-state-cancelled = Scan abgebrochen
scan-mode-full = voll
scan-mode-first = voll (erster Scan)
scan-mode-incremental = inkrementell
scan-progress = { $done } von { $total } Dateien · noch ca. { $remaining } s
scan-metric-files-per-second = Dateien/s
scan-metric-lines-per-second = Zeilen/s
scan-action-cancel = Abbrechen
scan-action-cancelling = Wird abgebrochen
scan-cancel-failed = Der Scan ließ sich nicht abbrechen.
scan-cancel-key = Esc
scan-metric-cores = Kerne aktiv
scan-metric-memory = Speicher
scan-progress-label = Fortschritt des Scans
scan-pipeline = Pipeline
scan-progress-step = Schritt { $number } von { $of }: { $name }
scan-parse-languages = Anteil an der Parsezeit je Sprache (letzter Voll-Scan)
scan-parse-share-note = Die Zeit je Sprache ist Rechenzeit, summiert über alle Kerne. Sie ist deshalb größer als die Dauer des Schritts „Parsen“. Maßgeblich ist der Anteil in Prozent.
scan-column-language = Sprache
scan-column-tier = Stufe
scan-column-files = Dateien
scan-column-symbols = Symbole
scan-budgets-title = Leistungsziele
scan-budgets-hint = Gemessen bei jedem Build; „—“ heißt: in dieser Sitzung noch nicht gemessen
scan-recent-title = Letzte Scans
scan-hint-unchanged = Unveränderte Dateien werden per Hash erkannt und übersprungen.
scan-hint-responsive = Scan läuft · Oberfläche bleibt bedienbar
scan-hint-incremental-results = Ergebnisse erscheinen schrittweise

nav-scan = Scans und Leistung
scan-state-failed = Scan fehlgeschlagen
scan-state-idle = Kein Scan läuft
scan-idle-hint = Starte einen Scan auf dem Projektbildschirm; sein Fortschritt erscheint hier.
scan-state-starting = Scan startet
scan-starting-hint = Der Scan läuft. Der Fortschritt erscheint mit der nächsten Meldung des Servers.
scan-stage-unmeasured = Läuft; der Fortschritt dieses Schritts lässt sich nicht messen
scan-no-project = Lege zuerst ein Projekt an, dann stehen seine Scans hier.
scan-files-done = { $done } von { $total } Dateien
scan-pending = wartet
scan-joined-late = Eingestiegen mitten im Scan: Zahlen und Zeiten der früheren Schritte fehlen hier
scan-column-lines = Zeilen
scan-unavailable = —
scan-stage-fetch = Quelle holen
scan-stage-fetch-detail = Quelle lokal verfügbar machen
scan-stage-discover = Dateien finden
scan-stage-discover-detail = .gitignore beachten, Sprachen erkennen, Inhalte hashen
scan-stage-analyze = Parsen
scan-stage-analyze-detail = Tree-sitter, parallel
scan-stage-resolve = Abhängigkeiten auflösen
scan-stage-resolve-detail = Importe, Namensauflösung, Schichten
scan-stage-measure = Metriken
scan-stage-measure-detail = Zeilen, Komplexität, Wartbarkeit
scan-stage-persist = Speichern
scan-stage-persist-detail = SQLite, Suchindex
scan-step-line = { $step } · { $number } / { $of } · seit { $time }
scan-steps-title = Dauer der Teilschritte beim Speichern
scan-steps-total = Zusammen
scan-step-header = Scan anlegen
scan-step-prune-before-load = Alte Scans vorab entfernen
scan-step-facts = Dateien und Symbole speichern
scan-step-references = Verweise speichern
scan-step-reference-indexes = Verweis-Indizes anlegen
scan-step-fingerprints = Ähnlichkeitsmerkmale speichern
scan-step-details = Regeln, Warnungen und Parse-Zeiten speichern
scan-step-integrity = Ergebnis prüfen
scan-step-read-models = Auswertungen und Summen berechnen
scan-step-prune = Überzählige alte Scans ausblenden
scan-step-commit = Abschließen
scan-budget-cold-start = Programmstart
scan-budget-search-keystroke = Suche (Tastendruck)
scan-budget-explorer-switch = Typ wechseln
scan-budget-usages-query = Verwendungsabfrage
scan-budget-graph-layout = Graph-Layout
scan-budget-full-scan = Scan 100k Zeilen
scan-budget-incremental = Inkrementell
scan-budget-target = Ziel < { $ms } ms
scan-budget-measured = { $ms } ms
scan-recent-line = { $name } · { $mode }
scan-recent-result = { $files ->
    [one] { NUMBER($files) } Datei
   *[other] { NUMBER($files) } Dateien
} · { $when }
scan-memory-value = { $mb } MB
scan-stage-counts = { $text } · { $done } / { $total }
scan-stage-time = { $seconds } s
scan-tier-full = voll
scan-tier-basic = Basis
scan-left-out-title = Ausgelassene Dateien
scan-left-out-hint = Diese Dateien konnten nicht analysiert werden. Der Rest des Projekts wurde gescannt.
scan-left-out-missing = fehlt im Ergebnis
scan-left-out-kept = Eintrag aus dem vorigen Snapshot bleibt
scan-left-out-more = { $count ->
    [one] und eine weitere Datei
   *[other] und { $count } weitere Dateien
}
scan-left-out-unnamed = { $count ->
    [one] Eine Datei wurde ausgelassen. Ihr Name erscheint nach dem nächsten Scan.
   *[other] { $count } Dateien wurden ausgelassen. Ihre Namen erscheinen nach dem nächsten Scan.
}
scan-syntax-title = Dateien mit Syntaxfehlern
scan-syntax-hint = Der Parser hat diese Dateien mit Syntaxfehlern gelesen. Symbole und Verwendungen nach der Fehlerstelle können fehlen. Der Rest des Projekts ist vollständig gescannt.
scan-syntax-column-path = Datei
scan-syntax-column-language = Sprache
scan-syntax-column-lines = Zeilen
scan-syntax-column-symbol = Erstes Symbol
scan-syntax-column-line = Zeile
scan-syntax-column-problem = Problem
scan-syntax-column-code = Code
scan-syntax-problem-missing = Erwartet `{ $detail }`
scan-syntax-problem-unexpected = Unerwartet `{ $detail }`
scan-syntax-problem-unknown = Stelle nicht gespeichert. Ein neuer Scan der Datei zeigt sie.
scan-syntax-more = +{ $count }
scan-syntax-less = Weniger
scan-syntax-more-hint = Zeigt oder verbirgt die weiteren Probleme dieser Datei, die der Scan gemerkt hat.
scan-syntax-no-symbol = Der Parser hat in dieser Datei kein Symbol gefunden, der Explorer hat nichts zu zeigen.
scan-syntax-failed = Die Liste der Dateien mit Syntaxfehlern konnte nicht gelesen werden.
scan-files-unchanged = Keine Datei geändert · { $checked } geprüft

scan-history-column-time = Zeitpunkt
scan-history-column-mode = Art
scan-history-column-duration = Dauer
scan-history-column-files = Dateien
scan-history-column-version = Version
scan-history-version-other = Mit einer anderen Version gemacht als das laufende Programm ({ $version }); die Ergebnisse können abweichen.
scan-history-column-changed = Dateien geändert
scan-history-current = aktuell
scan-history-empty = Noch kein Scan.
scan-history-compare = Mit aktuellem vergleichen
scan-history-compare-title = Diesen Snapshot mit dem aktuellen in der Ansicht Änderung vergleichen
scan-history-compare-current = Das ist der aktuelle Snapshot; es gibt nichts Neueres zum Vergleichen.
scan-history-steps-show = Teilschritte beim Speichern anzeigen
scan-history-steps-hide = Teilschritte beim Speichern ausblenden
scan-history-steps-none = Zu diesem Scan sind keine Teilschritte gespeichert (z. B. bei einem inkrementellen Scan oder einem Scan aus einer älteren Version).
scan-history-failed = Die letzten Scans konnten nicht gelesen werden.
scan-new = Neuer Scan
scan-settings = Einstellungen
scan-settings-title = Einstellungen für die Snapshots dieses Projekts
scan-settings-close = Schließen
scan-unsaved-scope = Der Umfang dieses Projekts hat ungespeicherte Änderungen. Speichern und scannen?
scan-unsaved-save = Speichern und scannen
scan-unsaved-skip = Ohne die Änderungen scannen
scan-unsaved-cancel = Abbrechen
scan-new-incremental = Inkrementell
scan-new-incremental-hint = Liest nur die geänderten Dateien. Stufe 2 läuft, wo sie erlaubt ist.
scan-recent-count = { $count ->
    [one] { NUMBER($count) } Scan
   *[other] { NUMBER($count) } Scans
}
scan-recent-column-result = Ergebnis
scan-recent-column-version = Version
scan-recent-column-origin = Gestartet von
scan-recent-result-new = Neuer Snapshot { $snapshot }
scan-recent-result-confirmed = Snapshot { $snapshot } bestätigt
scan-snapshots-title = Gespeicherte Snapshots
scan-snapshots-count = { $count ->
    [one] { NUMBER($count) } Snapshot
   *[other] { NUMBER($count) } Snapshots
}
scan-snapshots-empty = Noch kein Snapshot.
scan-snapshots-failed = Die gespeicherten Snapshots konnten nicht gelesen werden.
scan-snapshots-column-branch = Zweig
scan-snapshots-column-commit = Commit
scan-snapshots-column-tag = Tag
scan-snapshots-column-scans = Scans
scan-snapshots-column-lines = Zeilen
scan-snapshots-pick = Snapshot { $snapshot } auswählen
scan-since-label = Änderung seit
scan-since-kind = Was die Basis benennt
scan-since-kind-tag = Tag
scan-since-kind-commit = Commit
scan-since-kind-branch = Zweig
scan-since-value = Name der Basis
scan-since-show = Änderung anzeigen
scan-since-hint = Vergleicht die Basis mit dem aktuellen Snapshot in der Ansicht Änderung. Die Basis muss gescannt sein; sonst scannen Sie diesen Stand zuerst.
scan-since-current = Dieser Stand ist der aktuelle Snapshot, seitdem hat sich nichts geändert.
scan-since-failed = Die Basis konnte nicht gesucht werden.
scan-snapshots-compare-selected = Gewählte vergleichen
scan-snapshots-compare-selected-hint = Die gewählten Snapshots in der Ansicht Änderung vergleichen: der älteste ist die Basis, die neueren bilden das Ziel.
scan-snapshots-compare-pick-two = Hake mindestens zwei Snapshots an, um sie zu vergleichen. Der älteste ist die Basis, alle neueren bilden das Ziel.
scan-snapshots-delete = Ausgewählte löschen
scan-snapshots-delete-hint = Löscht die ausgewählten Snapshots endgültig. Der neueste Snapshot bleibt.
scan-snapshots-delete-pick = Hake die Snapshots an, die gelöscht werden sollen.
scan-snapshots-delete-newest = Der neueste Snapshot kann nicht gelöscht werden. Nimm seinen Haken weg.
scan-snapshots-delete-ask-title = Snapshots löschen
scan-snapshots-delete-ask = { $count ->
    [one] Ein Snapshot wird endgültig gelöscht.
   *[other] { $count } Snapshots werden endgültig gelöscht.
  } Die Datei wird erst durch „Datei verkleinern“ kleiner.
scan-snapshots-delete-confirm = Endgültig löschen
scan-snapshots-delete-cancel = Abbrechen
scan-snapshots-delete-failed = Die Snapshots konnten nicht gelöscht werden.
scan-snapshots-created-by = Erzeugt vom Scan von { $when }
scan-snapshots-confirmed = { $count ->
    [one] Von { NUMBER($count) } Scan bestätigt, zuletzt am { $when }
   *[other] Von { NUMBER($count) } Scans bestätigt, zuletzt am { $when }
}
scan-snapshots-not-confirmed = Seitdem hat ihn kein Scan bestätigt.
scan-snapshots-languages = Sprachen des Snapshots
scan-snapshots-version = Gemacht mit Version

# Scans anderer Programme (ADR 0120): ein Scan in einer Konsole, im Beobachtungsmodus oder durch einen Agenten.
scan-state-running-in = Scan läuft · { $origin }
scan-origin-browser = im Browser
scan-origin-terminal = in der Konsole
scan-origin-watch = im Beobachtungsmodus der Konsole
scan-origin-mcp = durch einen Agenten (MCP)
scan-external-reason = Ein Scan dieses Projekts läuft { $origin }. Starte einen neuen, wenn er beendet ist.
scan-external-cancel-hint = Dieser Scan läuft { $origin } und lässt sich von hier nicht abbrechen. Beende ihn dort.
scan-external-unmeasured = wird im anderen Programm gemessen
scan-jobs-title = Scans anderer Programme
scan-jobs-count = { $count ->
    [one] { NUMBER($count) } Scan
   *[other] { NUMBER($count) } Scans
}
scan-jobs-hint = Konsole, Watch-Modus oder Agent in den letzten 24 Stunden
scan-jobs-note = Scans, die zuletzt in einer Konsole oder durch einen Agenten liefen, 24 Stunden lang aufbewahrt. Ein Scan ohne Lebenszeichen seit 10 Sekunden gilt als beendet.
scan-jobs-table-label = Scans anderer Programme
scan-jobs-empty = Zuletzt lief kein Scan eines anderen Programms.
scan-jobs-column-started = Gestartet
scan-jobs-column-origin = Gestartet durch
scan-jobs-column-mode = Art
scan-jobs-column-status = Zustand
scan-jobs-column-progress = Fortschritt
scan-jobs-column-duration = Dauer
scan-jobs-status-running = läuft
scan-jobs-status-finished = fertig
scan-jobs-status-failed = fehlgeschlagen
scan-jobs-status-cancelled = abgebrochen
scan-jobs-status-lost = ohne Lebenszeichen beendet
scan-jobs-status-lost-level2 = ohne Lebenszeichen beendet, Stufe 1 gespeichert, Stufe 2 fehlt
scan-jobs-status-skipped = übersprungen
scan-jobs-progress = { $stage }: { $done } von { $total }
scan-jobs-progress-unknown = { $stage }
scan-syntax-running = Ein Scan läuft. Die Liste gehört zum Scan davor und lässt sich öffnen, wenn der Scan fertig ist.
scan-syntax-none = Der neueste Snapshot hat keine Datei mit Syntaxfehlern gelesen.
scan-syntax-editor = Öffnen
scan-syntax-editor-hint = Öffnet die Datei im Editor aus den Einstellungen, in der Zeile des ersten Problems.
scan-syntax-editor-unavailable = Braucht den Editor aus den Einstellungen und ein Projekt aus einem Ordner auf diesem Rechner.
scan-syntax-notice = { $count ->
    [one] Eine Datei wurde mit Syntaxfehlern gelesen.
   *[other] { $count } Dateien wurden mit Syntaxfehlern gelesen.
}
scan-syntax-notice-link = Dateien anzeigen
scan-syntax-hide-tests = Dateien in Testordnern ausblenden ({ $count })
scan-syntax-hide-tests-hint = Dateien in Ordnern wie tests sind oft absichtlich kaputt, zum Beispiel als Testdaten eines Parser-Tests.
scan-syntax-only-tests = Alle Dateien mit Syntaxfehlern liegen in Testordnern und sind ausgeblendet.
scan-busy-reason = Während des Scans nicht möglich.
scan-busy-stats = Während des Scans nicht möglich. Die Statistik wird geladen, sobald er beendet ist.
scan-retention-title = Letzte Scans und Snapshots
scan-retention-note = Snapshots löscht keine Zahl: Sie löschen nicht mehr gebrauchte in der Liste der Snapshots. Der Reiter warnt, wenn die Datei des Projekts größer als { $limit } ist.
scan-retention-save = Speichern
scan-retention-default = Standard verwenden
scan-size-warning = Die Datei dieses Projekts ist { $size } groß und liegt über der Warngrenze von { $limit }. Löschen Sie nicht mehr gebrauchte Snapshots in der Liste unten und nutzen Sie dann „Datei verkleinern“ in der Speicherbelegung der Datenbank.
scan-retention-shrink-hint = Gelöschte Snapshots machen die Datei nicht von selbst kleiner: der Platz wird von den nächsten Scans wieder belegt. „Datei verkleinern“ in der Speicherbelegung der Datenbank gibt ihn zurück.
scan-recent-label = So viele letzte Scans in der Liste behalten
scan-recent-source-own = Letzte Scans: Zahl dieses Projekts
scan-recent-source-default = Letzte Scans: Standard der Konfiguration ({ $count })
scan-recent-hint = Die Liste zeigt nie mehr Scans als eingestellt, auch wenn ein Scan etwas geändert hat; Snapshots bleiben unberührt. Bis zu { $max } sind einstellbar.
scan-retention-failed = Die Zahl konnte nicht gelesen oder gespeichert werden.
scan-retention-invalid = Eine Zahl von 1 bis { $max } eingeben.
scan-retention-saved-already = Diese Zahl ist schon gespeichert.
scan-retention-default-already = Das Projekt verwendet schon den Standard.
scan-ambiguous-notice = { $count ->
    [one] An einer Stelle lässt sich der Name nicht auf ein Ziel eingrenzen.
   *[other] An { $count } Stellen lässt sich der Name nicht auf ein Ziel eingrenzen.
}
scan-ambiguous-link = Stellen anzeigen
scan-ambiguous-title = Mehrdeutige Stellen
scan-ambiguous-close = Schließen
scan-ambiguous-hint = Hier gilt mehr als ein Symbol. Stufe 1 hat sie als vermutet gespeichert (RES-301). Stufe 2 hat sie nicht eingegrenzt. Häufige Gründe: Stufe 2 hat die Sprache nicht geprüft (das Werkzeug fehlt), die Datei gehört zu keiner Konfiguration des Indexers, der Wert an der Stelle hat keinen bekannten Typ, sodass der Indexer kein Ziel nennt, der Code gilt für ein anderes Betriebssystem, oder die Stelle liegt absichtlich in einem Test oder Beispiel.
scan-ambiguous-loading = Die Stellen werden gelesen.
scan-ambiguous-failed = Die Stellen konnten nicht gelesen werden.
scan-ambiguous-empty = Der neueste Snapshot hat keine mehrdeutigen Stellen.
scan-ambiguous-cut = Es werden { $shown } von { $total } Stellen gezeigt, zuerst der Code, dann Tests und Beispiele, je in der Reihenfolge der Dateien.
scan-ambiguous-split = Im Code: { $code }. In Tests und Beispielen: { $examples }, die oft absichtlich mehrdeutig sind. Der Code steht zuerst.
scan-ambiguous-column-path = Datei
scan-ambiguous-column-line = Zeile
scan-ambiguous-column-symbol = Symbol
scan-ambiguous-column-candidates = Mögliche Ziele

release-title = Releases
release-count = { $count ->
    [one] { NUMBER($count) } Release
   *[other] { NUMBER($count) } Releases
}
release-hint = Sie bleiben, bis du sie von Hand löschst.
release-failed = Die Releases konnten nicht gelesen werden.
release-column-name = Name
release-column-created = Erstellt
release-column-origin = Herkunft
release-column-scope = Umfang
release-origin-tag = Tag { $tag } · { $commit }
release-origin-no-tag = { $commit } · ohne Git-Tag
release-scope-files = { $count ->
    [one] { NUMBER($count) } Datei
   *[other] { NUMBER($count) } Dateien
}
release-scope-symbols = { $count ->
    [one] { NUMBER($count) } Symbol
   *[other] { NUMBER($count) } Symbole
}
release-flag = Release
release-compare = Vergleichen
release-compare-title = Dieses Release mit dem Release davor in der Ansicht Änderung vergleichen
release-compare-first = Es gibt kein früheres Release zum Vergleichen.
release-clear = Namen entfernen
release-clear-title = Das Release wird wieder ein gewöhnlicher Snapshot. Es wird nichts gelöscht.
release-clear-failed = Der Name konnte nicht entfernt werden.
release-delete = Löschen
release-delete-title = Dieses Release und seinen Snapshot endgültig löschen
release-delete-heading = Release { $name } löschen
release-delete-newest = Das ist der neueste Snapshot des Projekts; er lässt sich nicht löschen. Mit „Namen abnehmen“ wird er wieder ein gewöhnlicher Snapshot.
release-delete-body = Das löscht das Release und seinen Snapshot endgültig. Tippe zur Bestätigung den Namen des Releases.
release-delete-label = Name des Releases
release-delete-confirm = Löschen
release-delete-cancel = Abbrechen
release-delete-failed = Das Release konnte nicht gelöscht werden.
release-create = Release-Scan erstellen
release-create-title = Den ganzen Stand des Projekts unter einem Namen behalten
release-dialog-title = Release-Scan erstellen
release-mode-scan = Neu und vollständig scannen
release-mode-scan-hint = Empfohlen. Liest den ganzen aktuellen Stand neu ein (Stufe 1 und 2), unabhängig von früheren Scans. Dauert etwa so lange wie ein Vollscan.
release-mode-adopt = Vorhandenen Snapshot übernehmen
release-mode-adopt-hint = Sofort fertig, es wird nichts neu gelesen. Nur sinnvoll, wenn dieser Snapshot ein Vollscan war oder der Stand stimmt.
release-snapshot-label = Snapshot zum Übernehmen
release-snapshot-none = Es gibt keinen Snapshot, den du übernehmen kannst.
release-incremental-warning = Dieser Snapshot stammt aus einem inkrementellen Scan. Er kann sich von einem Vollscan unterscheiden.
release-name-label = Name
release-name-rule = Der Name muss je Projekt eindeutig sein.
release-note-label = Notiz (optional)
release-suggest = Vorschlag aus Git:
release-submit = Release erstellen
release-cancel = Abbrechen
release-scanning = Der Scan läuft. Das Release entsteht, wenn er fertig ist.
release-scan-cancel = Scan abbrechen
release-scan-failed = Der Scan wurde nicht fertig, daher entstand kein Release.
release-create-failed = Das Release konnte nicht erstellt werden.
release-make = Zum Release machen
release-make-title = Diesem Snapshot einen Namen geben und ihn als Release behalten

scan-base-missing = Der Stand von { $name } wurde noch nie gescannt.
scan-base-offer = CodeSkimr liest ihn in einem eigenen Arbeitsordner aus, ohne den Projektordner oder den Klon zu verändern. Der Scan dauert etwa so lange wie ein erster Vollscan. Danach erscheint der Vergleich hier von selbst.
scan-base-commit-note = Den Anfang eines Hashs findet CodeSkimr nur, wenn der Klon des Projekts den Commit schon hat: Beim Remote kann es einen Commit nicht über den Hash-Anfang erfragen. Für einen Commit, der im Klon fehlt, geben Sie den ganzen Hash, einen Tag oder einen Zweig an.
scan-base-storage = Ein Basis-Scan erscheint nur im Vergleich und in der Liste der Scans, mit der Marke „Basis“. Es bleiben höchstens drei erhalten.
scan-base-scan = Basis zuerst scannen
scan-base-scan-hint = Scannt den Stand von { $name } in einem Arbeitsordner und zeigt danach die Änderung.
scan-base-other = Anderen Stand wählen
scan-base-running = Basis { $name } wird gescannt ...
scan-base-stop = Beenden
scan-base-done = Basis { $name } gescannt, Vergleich bereit.
scan-base-done-note = Gelesen wurde mit dem heutigen Programm und der heutigen Projektdatei, nicht mit der Datei aus dem alten Stand. Der Scan steht in der Liste der Scans mit der Marke „Basis“.
scan-base-failed = Die Basis konnte nicht gescannt werden.
scan-base-delete-failed = Die Basis-Scans konnten nicht gelöscht werden.
scan-base-progress = Fortschritt des Basis-Scans
scan-snapshots-base-mark = Basis
scan-snapshots-delete-base = Basis-Scans löschen
scan-snapshots-delete-base-hint = Entfernt alle Basis-Scans des Projekts. Die Scans des Verlaufs bleiben.
scan-snapshots-delete-base-failed = Die Basis-Scans konnten nicht gelöscht werden.
scan-base-storage-title = Was dabei gespeichert wird
scan-base-done-commit = Gelesen wurde Commit { $commit }.
