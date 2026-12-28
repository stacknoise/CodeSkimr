tickets-title = Explorer · Tickets to symbols
tickets-subtitle = Ticket numbers found in commit messages. The program only reads the number and never asks a tracker.
tickets-off = The Git history is off, so there are no tickets. Switch it on in the settings of the project (tab Git history).
tickets-none = No ticket number was found in the commits read.
tickets-failed = The tickets could not be read.
tickets-col-ticket = Ticket
tickets-col-commits = Commits
tickets-col-files = Files
tickets-col-symbols = Symbols
tickets-col-authors = Authors
tickets-authors = { $count ->
    [one] 1 person
   *[other] { $count } people
}
tickets-without = No ticket number
tickets-col-last = Last commit
tickets-open-link = Open { $ticket } in the tracker
tickets-commits-title = Commits with { $ticket }
tickets-commits-none = No commit names this ticket.
tickets-files = { $count ->
    [one] 1 file
   *[other] { $count } files
}
tickets-note-title = Only the number, no request
tickets-note-link = The program takes the number from the message and builds an address from the link template of the project, for example https://tracker.example/{"{id}"}. It never asks the tracker, the title comes from the commit message.
tickets-note-no-link = The program takes the number from the message. Without a link template in the settings of the project there is no link.
tickets-open-tickets = Tickets
tickets-search-label = Search tickets
tickets-search-placeholder = Ticket number, such as 412
tickets-search-none = No ticket matches the search, the period and the pattern.
tickets-period-label = Period
tickets-period-all = All
tickets-pattern-label = Pattern
tickets-pattern-all = All
tickets-period-months = { $count ->
    [one] Last month
   *[other] Last { $count } months
}
tickets-symbols-title = Symbols of { $ticket }
tickets-symbols-none = No symbol found. The lines of the commits are in no symbol of the newest scan.
tickets-symbols-not-scanned = There is no scan yet to take symbols from.
tickets-symbols-more = There are more symbols that are not listed here.
tickets-symbols-note = The match is made over the lines of the commits. Lines that moved since can be matched wrongly.
tickets-symbol-commits = { $count ->
    [one] 1 commit
   *[other] { $count } commits
}
tickets-panel-title = Symbol
tickets-panel-none = No commit of this symbol names a ticket.
tickets-panel-tickets = Tickets
tickets-panel-last = Latest
tickets-panel-commits = Commits with a ticket
