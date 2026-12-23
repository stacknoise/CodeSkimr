# Die Seite „Brücken“: Verknüpfungen über Sprachgrenzen (ADR 0126).

nav-bridges = Brücken
bridges-title = Brücken
bridges-subtitle = Verknüpfungen über Sprachgrenzen, die Sie in .codeskimr.toml festlegen. Sie gelten als „deklariert“, nie als geprüft.
bridges-no-project = Wählen Sie zuerst ein Projekt, dessen Brücken Sie sehen möchten.
bridges-invalid = Die Verknüpfungen über die Unterprojekte lassen sich nicht berechnen. Korrigieren Sie die Regeln unten oder die Datei `.codeskimr.toml` des Hauptprojekts; bis dahin zeigt die Seite die Regeln ohne Verknüpfungen.
bridges-not-scanned = Das Projekt wurde noch nicht gescannt, deshalb gibt es noch keine Verknüpfungen.
bridges-load-failed = Die Brücken des Projekts konnten nicht gelesen werden.
bridges-none = Die Projektdatei enthält noch keine Brücken-Regeln. Legen Sie eine an oder übernehmen Sie einen Vorschlag.
bridges-tab-rules = Regeln
bridges-tab-links = Verknüpfungen
bridges-add = Regel hinzufügen
bridges-git = Ein Git-Projekt hat keine Projektdatei, in die die Regel geschrieben werden könnte.
bridges-running = Während ein Scan läuft, gehört die Anzeige zum Scan davor. Warten Sie, bis er fertig ist.
bridges-change = Ändern
bridges-delete = Löschen
bridges-link-count = { $count } Verknüpfungen
bridges-too-wide = { $code } · zu breit, verknüpft nichts
bridges-too-wide-hint = Die Regel würde mehr Stellen verknüpfen, als die Grenze erlaubt. Machen Sie eine Seite genauer.
bridges-provider = Anbieter
bridges-consumer = Nutzer
bridges-kind-command = Kommando
bridges-kind-key = Schlüssel
bridges-kind-name = Name
bridges-kind-route = Route
bridges-col-rule = Regel
bridges-col-kind = Art
bridges-col-consumer = Nutzer
bridges-col-provider = Anbieter
bridges-col-consumer-path = Datei des Nutzers
bridges-col-provider-path = Datei des Anbieters
bridges-col-contract = Vertrag
bridges-col-source = Datei
bridges-symbol-explorer = { $name } im Explorer zeigen
bridges-links-foot = { $shown } von { $total } Verknüpfungen gezeigt. Ein Klick auf den Symbolnamen springt in den Explorer.
bridges-suggest-title = Vorschläge aus den Dateien des Projekts
bridges-suggest-source = aus { $file }
bridges-suggest-cut = Die Suche hat eine Grenze erreicht; es können weitere Dateien fehlen.
bridges-suggest-left-out =
    { $count ->
        [one] Eine Datei wurde nicht gelesen, weil sie zu groß oder zu tief verschachtelt ist.
       *[other] { $count } Dateien wurden nicht gelesen, weil sie zu groß oder zu tief verschachtelt sind.
    }
bridges-accept = Übernehmen
bridges-accept-hint = Öffnet den Vorschlag als neue Regel; Sie wählen noch die Sprachen.
bridges-dialog-new = Regel hinzufügen
bridges-dialog-edit = Regel ändern: { $name }
bridges-dialog-delete = Regel löschen: { $name }
bridges-delete-text = Die Regel „{ $name }“ wird aus .codeskimr.toml entfernt. Ihre Verknüpfungen verschwinden.
bridges-field-name = Name
bridges-field-kind = Art
bridges-field-contract = Vertrag
bridges-field-language = Sprache
bridges-field-paths = Dateien (ein Muster je Zeile)
bridges-field-symbols = Symbole (ein Muster je Zeile)
bridges-field-reason = Grund (frei)
bridges-any-language = beliebig
bridges-preview-checking = Vorschau wird berechnet …
bridges-preview-invalid = Vorschau nicht möglich: Name, Vertrag und je eine Bedingung pro Seite fehlen oder der Name ist schon vergeben.
bridges-preview-unscanned = Das Projekt wurde noch nicht gescannt; die Vorschau gibt es nach dem ersten Scan.
bridges-preview-links = Vorschau: { $count } Verknüpfungen, Grenze { $limit }.
bridges-preview-wide = Vorschau: { $count } Verknüpfungen wären mehr als die Grenze { $limit }; die Regel verknüpfte nichts.
bridges-promise = Wird in .codeskimr.toml geschrieben
bridges-cancel = Abbrechen
bridges-save = Speichern
bridges-save-off = Name, Vertrag und je eine Bedingung pro Seite sind nötig; der Name darf nicht doppelt sein.
bridges-delete-confirm = Löschen
bridges-save-failed = Die Regeln konnten nicht gespeichert werden.
bridges-subtitle-main = Verknüpfungen über Sprach- und Projektgrenzen. Sie gelten als „deklariert“, nie als geprüft. Die Regeln stehen in der .codeskimr.toml des Hauptprojekts.
bridges-project-all = alle
bridges-stale-label = Stand
bridges-stale = { $oldest } wurde zuletzt {$oldest_ago} gescannt, {$newest} {$newest_ago}. Verknüpfungen lesen den jeweils letzten Snapshot jedes Unterprojekts.
bridges-rescan = { $name } neu scannen
bridges-waiting = Noch kein Scan: { $names }. Bis dahin gibt es keine Verknüpfungen.
bridges-field-project = Unterprojekt
bridges-project-choose = Unterprojekt wählen
bridges-tab-diagram = Diagramm
bridges-flow-join = {" · "}
bridges-flow-command =
    { $count ->
        [one] { $count } Kommando
       *[other] { $count } Kommandos
    }
bridges-flow-key =
    { $count ->
        [one] { $count } Schlüssel
       *[other] { $count } Schlüssel
    }
bridges-flow-name =
    { $count ->
        [one] { $count } Name
       *[other] { $count } Namen
    }
bridges-flow-route =
    { $count ->
        [one] { $count } Route
       *[other] { $count } Routen
    }
bridges-diagram-pair = { $consumer } → { $provider } · { $count } Verknüpfungen
bridges-diagram-scan = Scan { $when }
bridges-diagram-not-scanned = Noch nicht gescannt
bridges-diagram-legend = Ein Pfeil heißt „nutzt“. Je deckender er ist, desto mehr Verknüpfungen hat er im Vergleich zum stärksten Pfeil. Wo kein Pfeil läuft, verbindet keine Regel die beiden Unterprojekte. Verknüpfungen innerhalb eines Unterprojekts sind nicht gezeichnet. Ein Klick auf einen Pfeil füllt die Tabelle darunter, ein zweiter Klick hebt die Wahl wieder auf.
bridges-diagram-pick = Wählen Sie einen Pfeil, um seine Verknüpfungen zu sehen.
bridges-diagram-none = Noch keine Regel verbindet zwei Unterprojekte.
