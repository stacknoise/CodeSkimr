tickets-title = Explorer · Tickets zu Symbolen
tickets-subtitle = Ticketnummern aus den Commit-Nachrichten. Das Programm liest nur die Nummer und fragt nie einen Tracker ab.
tickets-off = Der Git-Verlauf ist aus, deshalb gibt es keine Tickets. Im Reiter Git-Verlauf der Projekteinstellungen einschalten.
tickets-none = In den gelesenen Commits wurde keine Ticketnummer gefunden.
tickets-failed = Die Tickets konnten nicht gelesen werden.
tickets-col-ticket = Ticket
tickets-col-commits = Commits
tickets-col-files = Dateien
tickets-col-symbols = Symbole
tickets-col-authors = Autoren
tickets-authors = { $count ->
    [one] 1 Person
   *[other] { $count } Personen
}
tickets-without = ohne Ticketnummer
tickets-col-last = Letzter Commit
tickets-open-link = { $ticket } im Tracker öffnen
tickets-commits-title = Commits mit { $ticket }
tickets-commits-none = Kein Commit nennt dieses Ticket.
tickets-files = { $count ->
    [one] 1 Datei
   *[other] { $count } Dateien
}
tickets-note-title = Nur die Nummer, kein Abruf
tickets-note-link = Das Programm nimmt die Nummer aus der Nachricht und baut mit der Link-Vorlage des Projekts eine Adresse, zum Beispiel https://tracker.example/{"{id}"}. Es fragt den Tracker nie ab, der Titel stammt aus der Commit-Nachricht.
tickets-note-no-link = Das Programm nimmt die Nummer aus der Nachricht. Ohne Link-Vorlage in den Einstellungen des Projekts gibt es keinen Link.
tickets-open-tickets = Tickets
tickets-search-label = Tickets durchsuchen
tickets-search-placeholder = Ticketnummer, zum Beispiel 412
tickets-search-none = Kein Ticket passt zur Suche, zum Zeitraum und zum Muster.
tickets-period-label = Zeitraum
tickets-period-all = Alle
tickets-pattern-label = Muster
tickets-pattern-all = Alle
tickets-period-months = { $count ->
    [one] Letzter Monat
   *[other] Letzte { $count } Monate
}
tickets-symbols-title = Symbole zu { $ticket }
tickets-symbols-none = Kein Symbol gefunden. Die Zeilen der Commits liegen in keinem Symbol des neuesten Scans.
tickets-symbols-not-scanned = Es gibt noch keinen Scan, aus dem Symbole genommen werden könnten.
tickets-symbols-more = Es gibt weitere Symbole, die hier nicht stehen.
tickets-symbols-note = Die Zuordnung läuft über die Zeilen der Commits. Verschobene Zeilen können falsch zugeordnet sein.
tickets-symbol-commits = { $count ->
    [one] 1 Commit
   *[other] { $count } Commits
}
tickets-panel-title = Symbol
tickets-panel-none = Kein Commit dieses Symbols nennt ein Ticket.
tickets-panel-tickets = Tickets
tickets-panel-last = Letzter
tickets-panel-commits = Commits mit Ticket
