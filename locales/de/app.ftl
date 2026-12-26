# Gemeinsame Texte der Anwendungshülle: Kopfzeile, Statusleiste, allgemeine Aktionen.

app-name = CodeSkimr
app-workspace = Arbeitsbereich
app-workspace-local = Lokal
app-search-placeholder = Typ, Member oder Befehl
app-search-advanced = Erweiterte Suche
app-search-advanced-hint = Mit Filtern, Dateien und Erklärungen (Strg Umschalt K)
app-search-shortcut = Strg K
app-chip-folder = Arbeitsordner
app-watching = Beobachtung aktiv
app-sample-data = Beispieldaten
app-help = Handbuch öffnen (neuer Tab)
app-language = Sprache
app-startup-time = Start { $ms } ms
app-query-time = Abfrage { $ms } ms
app-memory-usage = RAM { $mb } MB
app-status-projects = { $count ->
    [one] { $count } Projekt
   *[other] { $count } Projekte
}
app-status-types = { $count ->
    [one] { $count } Typ
   *[other] { $count } Typen
}
app-status-references = Referenz-Index { $count }
app-action-cancel = Abbrechen
app-action-open-in-editor = Im Editor öffnen
app-action-open-in-explorer = Im Explorer öffnen
app-action-show-in-graph = Im Graph zeigen
app-action-copy-name = Namen kopieren
app-resize-width = Breite ändern (ziehen oder Pfeiltasten)
app-resize-height = Höhe ändern (ziehen oder Pfeiltasten)
table-col-resize = Breite der Spalte { $name } ändern (ziehen oder Pfeiltasten)
table-col-fit-tip = Pos1: alle Spalten dieser Tabelle auf die Ausgangsbreiten. Doppelklick oder Eingabetaste: diese Spalte auf ihren längsten Inhalt
table-col-reset-tip = Pos1 oder Doppelklick: alle Spalten dieser Tabelle auf die Ausgangsbreiten
app-error-title = Etwas ist schiefgelaufen
app-error-copy = Details kopieren
app-error-copied = Kopiert
app-error-retry = Erneut versuchen
app-error-details = Details zum Kopieren
app-load-failed-offline = Keine Verbindung zu CodeSkimr. Die App läuft vielleicht nicht mehr oder wurde neu gestartet.
app-load-failed-status = Der Server antwortete mit Status { $status } ohne Fehlercode.

loading-slow = Lädt noch. Ein großes Projekt braucht einen Moment, weil CodeSkimr zuerst eine Übersicht aufbaut.

# Head of every column of buttons in a table.
table-column-actions = Aktionen

# The column menu of a table (gear in the head): which columns are shown and in which order.
table-columns-button = Spalten
table-columns-title = Spalten dieser Tabelle
table-columns-first-fixed = Diese Spalte bleibt immer sichtbar und vorn.
table-columns-move = Spalte { $name } verschieben (Pfeiltaste hoch oder runter, oder ziehen)
table-columns-show-all = Alle zeigen
table-columns-hidden = { $count ->
    [one] { $count } Spalte ausgeblendet
   *[other] { $count } Spalten ausgeblendet
}
table-columns-saved = Gespeichert je Tabelle
table-empty = Keine Daten verfügbar
language-filter-label = Sprache
language-filter-all = Alle Sprachen
