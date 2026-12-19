# Anmerkungen an Symbolen: Markierung "systemkritisch", Notizen und Aufgaben (ADR 0068).

annotations-critical-label = Kritisch
annotations-critical-initial = K
annotations-panel-label = Seitenleiste
annotations-tabs-label = Anmerkungen des Symbols
annotations-tab-info = Info
annotations-tab-critical = Kritisch
annotations-tab-notes = Notizen
annotations-tab-tasks = Aufgaben
annotations-column = Anmerkungen
annotations-notes-count = { $count ->
    [one] 1 Notiz
   *[other] { $count } Notizen
}
annotations-tasks-count = { $done } von { $total } Aufgaben erledigt
annotations-critical-below = { $count ->
    [one] 1 kritisches Symbol darunter
   *[other] { $count } kritische Symbole darunter
}
annotations-show-text = Anmerkungen einblenden
annotations-inline-note = Notiz:
annotations-inline-task = Aufgabe:
annotations-inline-due = fällig { $date }
annotations-by = { $author } · { $date }
annotations-add-note = Notiz hinzufügen
annotations-add-task = Aufgabe hinzufügen
annotations-note-label = Text der Notiz
annotations-note-hint = Notizen werden als einfacher Text auf diesem Rechner gespeichert. Keine Passwörter oder Schlüssel hineinschreiben.
annotations-task-title = Titel
annotations-task-text = Beschreibung (optional)
annotations-task-due = Fällig am
annotations-task-assignee = Zuständig
annotations-task-status = Status
annotations-tasks-summary = Aufgaben ({ $done } von { $total } erledigt)
annotations-task-done-toggle = Erledigt: { $title }
annotations-task-due-line = fällig { $date }
annotations-task-late = überfällig seit { $date }
annotations-task-no-due = ohne Termin
annotations-task-assigned = { $name }
annotations-status-open = Offen
annotations-status-in-progress = In Arbeit
annotations-status-done = Erledigt
annotations-save = Speichern
annotations-cancel = Abbrechen
annotations-edit = Bearbeiten
annotations-delete = Löschen
annotations-delete-confirm = Endgültig löschen?
annotations-empty-notes = An diesem Symbol gibt es noch keine Notizen.
annotations-empty-tasks = An diesem Symbol gibt es noch keine Aufgaben.
annotations-loading = Anmerkungen werden gelesen …
annotations-load-failed = Die Anmerkungen konnten nicht gelesen werden.
annotations-save-failed = Die Änderung konnte nicht gespeichert werden.
annotations-critical-on = Dieses Symbol ist als systemkritisch markiert.
annotations-critical-off = Dieses Symbol ist nicht als systemkritisch markiert.
annotations-critical-explain = Eine Änderung an einem kritischen Symbol löst nach dem nächsten Scan einen Alarm aus.
annotations-critical-reason = Grund (optional)
annotations-mark = Als kritisch markieren
annotations-unmark = Markierung entfernen
annotations-notice-marked = Als systemkritisch markiert.
annotations-notice-unmarked = Markierung entfernt.
annotations-keys-hint = Tasten: K kritisch, N Notiz, T Aufgabe
annotations-info-qualified = Qualifizierter Name
annotations-info-kind = Art
annotations-info-location = Ort
annotations-info-signature = Signatur
annotations-info-layer = Schicht
annotations-command-critical = Auswahl als kritisch markieren oder Markierung entfernen
annotations-command-note = Neue Notiz zur Auswahl
annotations-command-task = Neue Aufgabe zur Auswahl

annotations-origin-ai-review = Aus KI Codereview
annotations-origin-ai-review-hint = Die Worte dieser Aufgabe hat eine KI aus einem Befund eines Code-Reviews geschrieben. Niemand hat sie bestätigt.
review-task-title = Aufgabe anlegen
review-task-for = Für das Symbol { $symbol }
review-task-field-title = Titel
review-task-field-text = Beschreibung
review-task-lines = Zeilen { $first }–{ $last }
review-task-line = Zeile { $line }
review-task-source = { $lines } · Quelle: KI Codereview, { $date }
review-task-source-plain = Quelle: KI Codereview, { $date }
review-task-note = Gespeichert wird nur diese Aufgabe am Symbol. Der übrige Review bleibt ungespeichert. Der Text stammt von einer KI und kann Fehler enthalten.
review-task-create = Aufgabe anlegen
review-task-saving = Speichern
review-task-cancel = Abbrechen
review-task-failed = Die Aufgabe konnte nicht gespeichert werden.
