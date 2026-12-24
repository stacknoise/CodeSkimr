# Meldungen über geänderte systemkritische Symbole und das Aufgabenbrett (ADR 0068, Mocks 15 und 16).

nav-annotations = Anmerkungen
alerts-bell-label = Meldungen, { $count } offen
alerts-bell-none = Meldungen, keine offen
alerts-title = Meldungen
alerts-open-chip = { $count } offen
alerts-close = Meldungen schließen
alerts-dismiss-all = Alle offenen Meldungen entfernen
alerts-dismiss-all-ask = Alle { $count } Meldungen dieses Reiters entfernen?
alerts-dismiss-all-yes = Ja, alle entfernen
alerts-tabs-label = Arten von Meldungen
alerts-tab-open = Offen
alerts-tab-changed = Geändert
alerts-tab-removed = Entfernt
alerts-tab-done = Erledigt
alerts-kind-changed = GEÄNDERT
alerts-kind-removed = ENTFERNT
alerts-kind-orphaned = VERWAIST
alerts-text-changed = Geändert: { $what }.
alerts-text-changed-plain = Das Symbol hat sich geändert.
alerts-change-content = Inhalt
alerts-change-signature = Signatur
alerts-change-cc = Komplexität
alerts-change-loc = Zeilenzahl
alerts-text-removed = Das Symbol gibt es nicht mehr. { $count ->
    [one] Eine Stelle verweist noch darauf.
   *[other] { $count } Stellen verweisen noch darauf.
}
alerts-text-removed-plain = Das Symbol gibt es nicht mehr.
alerts-text-orphaned = Ziel nicht gefunden. Ähnliches Symbol: { $closest }.
alerts-text-orphaned-plain = Ziel nicht gefunden.
alerts-seen = { $count } Mal gesehen
alerts-trigger-scan = Scan
alerts-trigger-watcher = Dateiwächter
alerts-trigger-fetch = Git-Prüfung
alerts-reason = Begründung: { $reason }
alerts-reassign = Neu zuordnen
alerts-remove-mark = Markierung entfernen
alerts-dismiss = Meldung entfernen: { $name }
alerts-dismissed-on = erledigt { $when }
alerts-baseline = Vergleich gegen: zuletzt bestätigter Stand des Symbols
alerts-footer = Verwaiste Ziele stehen im Reiter „Entfernt“. Ein Klick springt zum Member, das Kreuz entfernt die Meldung.
alerts-empty = Hier gibt es keine Meldungen.
alerts-loading = Meldungen werden gelesen ...
alerts-failed = Die Meldungen konnten nicht gelesen werden.
alerts-action-failed = Die Meldung konnte nicht geändert werden.
board-title = Anmerkungen
board-chip-tasks = Aufgaben { $count } offen
board-chip-notes = Notizen { $count }
board-chip-critical = Kritisch { $count }
board-notes-more = Mehr Notizen zeigen ({ $shown } von { $total })
board-notes-more-failed = Weitere Notizen konnten nicht gelesen werden.
board-filters-label = Filter der Aufgaben
board-filter-mine = Meine
board-filter-mine-unknown = Ihr Name ist noch nicht bekannt, weil der Server ihn nicht genannt hat.
board-filter-critical = Nur Kritische
board-filter-due = Fällig
board-column = { $name } ({ $count })
board-empty-column = Keine Aufgaben
board-empty = Noch keine Aufgaben. Im Explorer mit T anlegen.
board-empty-notes = Noch keine Notizen. Im Explorer mit N anlegen.
board-empty-critical = Noch nichts als kritisch markiert. Im Explorer mit K markieren.
board-delete-failed = Der Eintrag konnte nicht gelöscht werden.
board-view-label = Aufgaben oder Notizen anzeigen
board-loading = Aufgaben werden gelesen ...
board-failed = Die Aufgaben konnten nicht gelesen werden.
board-open-symbol = Im Explorer zeigen: { $name }
board-done-on = erledigt { $date }

review-entry-section = KI Codereview
review-entry-done = KI Codereview fertig
review-entry-running = KI Codereview läuft
review-entry-failed = KI Codereview fehlgeschlagen
review-entry-cancelled = KI Codereview abgebrochen
review-entry-done-line = { $symbol } · { $count ->
    [one] 1 Befund
   *[other] { $count } Befunde
} · nicht gespeichert
review-entry-running-line = { $symbol } · seit { $time }
review-entry-ended-line = { $symbol }
review-entry-view = Ansehen
review-entry-cancel = Abbrechen
review-entry-close = Schließen
review-entry-close-label = Meldung zu { $symbol } schließen
review-entry-copy = Details kopieren

waiting-instructions-section = Anweisungen zur Freigabe
waiting-instructions-line = Anweisung wartet auf Freigabe
waiting-instructions-open = Prüfen

decided-instruction-approved = Anweisung freigegeben { $when }
decided-instruction-rejected = Anweisung abgelehnt { $when }

other-waiting-line = { $count ->
    [one] 1 Anweisung wartet in diesem Projekt auf Freigabe
   *[other] { $count } Anweisungen warten in diesem Projekt auf Freigabe
}
other-waiting-open = Öffnen
