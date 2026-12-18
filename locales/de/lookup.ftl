# Die Seite „Gibt es das schon?“: die Fragen der MCP-Werkzeuge find_constants und find_similar_code
# in der Oberfläche (Issue #892, ADR 0099).

nav-lookup = Gibt es das schon?
lookup-title = Gibt es das schon?
lookup-subtitle = Such vor dem Schreiben, ob es eine Konstante, einen Schlüssel oder eine ähnliche Funktion im Projekt schon gibt. Die Antworten sind dieselben wie bei `codeskimr constants` und `codeskimr similar` und bei einem Agenten.
lookup-no-project = Wähle zuerst ein Projekt, in dem du suchen willst.
lookup-tabs-label = Art der Suche
lookup-tab-constants = Konstanten und Schlüssel
lookup-tab-similar = Ähnlicher Code
lookup-find = Suchen
lookup-finding = Suche
lookup-failed = Die Suche konnte nicht gemacht werden.
lookup-snapshot = Letzter Scan { $when }
lookup-cut = Es gibt mehr Treffer; gezeigt werden die ersten { $limit }.
lookup-explorer-hint = Zeigt „{ $name }“ im Explorer.
lookup-col-name = Name
lookup-col-owner = Pfad
lookup-col-path = Datei
lookup-col-signature = Deklaration
lookup-col-kind = Art
lookup-col-place = Datei
lookup-col-similarity = Ähnlich
lookup-col-function = Funktion
lookup-col-lines = Zeilen
lookup-constants-query-label = Teil des Namens
lookup-constants-placeholder = Teil des Namens, zum Beispiel timeout
lookup-need-query = Gib zuerst einen Teil des Namens ein.
lookup-constants-result = { $constants ->
    [one] { NUMBER($constants) } Konstante
   *[other] { NUMBER($constants) } Konstanten
}, { $keys ->
    [one] { NUMBER($keys) } Schlüssel
   *[other] { NUMBER($keys) } Schlüssel
}
lookup-constants-heading = Konstanten
lookup-constants-none = Keine Konstante mit diesem Namen. Was du vorhast, gibt es im Code noch nicht.
lookup-constants-table = Konstanten mit diesem Namen
lookup-keys-heading = Schlüssel
lookup-keys-table = Schlüssel mit diesem Namen
lookup-keys-none = Kein Schlüssel einer Konfigurationsdatei oder einer Übersetzung mit diesem Namen.
lookup-keys-not-searched = Schlüssel werden nur gesucht, wenn das Projekt ein Ordner auf diesem Rechner ist und du Quelltext lesen darfst.
lookup-key-config = Konfiguration
lookup-key-i18n = Übersetzung
lookup-mode-label = Ausgangspunkt
lookup-mode-snippet = Code einfügen
lookup-mode-symbol = Funktion aus dem Projekt
lookup-language-label = Sprache
lookup-language-choose = Sprache wählen
lookup-snippet-label = Code, zu dem du Ähnliches suchst
lookup-snippet-placeholder = Füge hier den Code ein, den du schreiben willst oder gerade geschrieben hast.
lookup-symbol-label = Funktion
lookup-symbol-placeholder = Name der Funktion, zum Beispiel formatMoney; ein Teil des Namens genügt
lookup-symbol-list-label = Gefundene Funktionen
lookup-symbol-pick = Funktion auswählen
lookup-symbol-pick-title = Funktion für die Suche nach ähnlichem Code auswählen
lookup-symbol-choose = Mehrere Funktionen passen zu diesem Namen. Wähle in der Liste die Funktion, zu der du Ähnliches suchst.
lookup-need-snippet = Füge zuerst Code ein.
lookup-need-language = Wähle zuerst die Sprache des Codes.
lookup-need-symbol = Gib zuerst den Namen einer Funktion ein.
lookup-similar-result = { $count ->
    [one] { NUMBER($count) } ähnliche Funktion
   *[other] { NUMBER($count) } ähnliche Funktionen
} ab { $min } %
lookup-similar-none = Keine Funktion ist dem so ähnlich, dass sie die Schwelle von { $min } % erreicht.
lookup-similar-table = Ähnliche Funktionen
