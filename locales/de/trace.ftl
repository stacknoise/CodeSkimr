# Der Bildschirm „Stacktrace“: Ein eingefügter .NET- oder Java-Stacktrace zeigt seinen Weg durch
# den Code (ADR 0311, Mocks 154 bis 156).

nav-trace = Stacktrace
trace-title = Stacktrace einfügen
trace-subtitle = Zeigt den Weg eines Fehlers durch den Code. Es wird nichts gebaut und nichts ausgeführt.
trace-no-project = Wähle zuerst ein Projekt.
trace-input-label = Stacktrace
trace-input-hint = Einfügen mit Strg+V: jede Fehlermeldung aus Log, Konsole oder Testlauf.
trace-text-label = Text des Stacktrace
trace-run = Weg zeigen
trace-clear = Leeren
trace-running = Stacktrace wird gelesen
trace-privacy = Der Text bleibt in diesem Fenster: Er wird weder gespeichert noch protokolliert.
trace-language-label = Sprache
trace-language-auto = Aus dem Text erkannt
trace-language-csharp = C# (.NET)
trace-language-java = Java
trace-scan-label = Stand
trace-scan-newest = Neuester Scan
trace-scan-option = Scan { $scan }, { $date }
trace-scan-option-tag = Scan { $scan }, { $date } · { $tag }
trace-scan-hint = Zeilennummern gehören zu dem Stand, der gebaut wurde. Bei einem anderen Stand zeigt CodeSkimr die Abweichung an.
trace-failed = Der Stacktrace konnte nicht gelesen werden.
trace-cut = Der Text war länger als die Grenzen, der Rest wurde abgeschnitten.
trace-result-title = Weg des Fehlers
trace-result-sub = { $language } · { $frames } Frames, { $found } im Projekt gefunden
trace-list-head = Vom Einstieg (oben) zur Fehlerstelle (unten)
trace-another = Anderer Stacktrace
trace-frame-label = Frame { $number }
trace-frame-detail = Frame { $number } von { $total }
trace-status-sure = sicher
trace-status-probable = wahrscheinlich
trace-status-choice = Auswahl
trace-status-not-found = nicht gefunden
trace-status-outside = außerhalb
trace-basis-line = Über Datei und Zeile gefunden
trace-basis-name = Nur über den Namen gefunden; die Zeile ist unbekannt
trace-basis-bridge = Brückenmethode des Compilers: die gleichnamige Methode in der Klasse
trace-line-moved = Die Zeile { $line } des Stacktrace liegt nicht im Symbol: Die Datei hat sich seit dem Scan geändert.
trace-line-unknown = Zeile unbekannt: Das ganze Symbol wird gezeigt.
trace-open-explorer = Im Explorer öffnen
trace-choose-head = Mehrere Symbole passen. Wähle das gemeinte aus.
trace-choose-pick = Dieses zeigen
trace-not-found-note = Der Scan hat kein Symbol mit diesem Namen. Es wurde gelöscht oder umbenannt, oder der Stand ist ein anderer.
trace-outside-note = Code eines Frameworks oder einer Bibliothek: Er gehört nicht zum Scan.
trace-source-unavailable = Der Code dieses Symbols lässt sich nicht aus dem Projektordner lesen.
trace-source-stale = Die Datei hat sich seit dem Scan geändert, die Zeilen passen womöglich nicht.
trace-source-loading = Code wird gelesen
trace-hint = Mit den Pfeiltasten wechselst du den Frame.
trace-frames-list = Frames des Stacktrace
trace-marked-line = Zeile des Fehlers

trace-fact-layer = Schicht
trace-fact-callers = Aufgerufen von
trace-fact-no-callers = kein Aufrufer im Scan
trace-fact-more-callers = { $count ->
    [one] { " " }und eine weitere Stelle
   *[other] { " " }und { $count } weitere Stellen
}
trace-fact-tests = Tests
trace-fact-no-tests = kein Test erreicht es
trace-fact-tests-count = { $count ->
    [one] von einem Test erreicht
   *[other] von { $count } Tests erreicht
}
trace-fact-changed = Zuletzt geändert
trace-fact-by = { " " }von { $who }
trace-called-by = wird von { $caller } aufgerufen, also vermutlich dieses
trace-other-version = Anderen Stand wählen
trace-view-label = Ansicht
trace-view-list = Liste
trace-view-diagram = Diagramm
trace-diagram-label = Der Weg des Fehlers nach Schicht
trace-diagram-layers = Schichten: { $layers }
trace-diagram-line = Zeile { $line }
trace-diagram-note = Die Zahlen sind die Reihenfolge der Aufrufe, wie in der Liste. Rot: Woher der Fehler im Projekt kommt. Grau: Code außerhalb des Projekts oder nicht im Scan.
trace-column-none = Ohne Schicht
trace-column-outside = Framework
trace-column-missing = Nicht im Scan
