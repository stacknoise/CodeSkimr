# Abhängigkeitsgraph.

graph-title = Abhängigkeiten
graph-level-label = Ebene
graph-mode-layers = Schichten
graph-mode-namespaces = Namespaces
graph-mode-type-focus = Typ-Fokus
graph-depth-one = 1 Stufe
graph-depth-two = 2 Stufen
graph-toggle-weak = alle Verbindungen schwach
graph-toggle-violations-only = nur Verstöße
graph-hint-navigation = Mausrad zoomt · Ziehen oder Mittelmaustaste verschiebt · Doppelklick setzt den Fokus
graph-action-fit = Einpassen
graph-legend-uses = nutzt
graph-legend-used-by = wird genutzt
graph-legend-violation = gegen Schichtung ({ $count })
graph-summary = { $nodes } Knoten · { $edges } Kanten
graph-violation-title =
    { $count ->
        [one] 1 Verstoß im Projekt:
       *[other] { $count } Verstöße im Projekt:
    }
graph-violation-show = Ansehen

nav-graph = Abhängigkeiten
graph-aria-map = Abhängigkeitskarte
graph-aria-selection = Auswahl
graph-selected-kind = Schicht
graph-stat-references = Verweise
graph-stat-uses = Nutzt
graph-stat-used-by = Genutzt von
graph-uses-title = Nutzt · { $count }
graph-used-by-title = Wird genutzt von · { $count }
graph-link-references = { $count } Verweise
graph-violation-pair = { $from } → { $to } ({ $count })
graph-empty-title = Keine Schichten zu zeigen
graph-empty-text = Dieses Projekt hat noch keine Schichten. Lege sie fest, dann baut die Karte sich beim nächsten Scan auf.
graph-no-project = Öffne zuerst ein Projekt, dann erscheinen hier seine Schichten.
graph-no-edges = Zwischen den Schichten wurden noch keine Abhängigkeiten gefunden.
graph-no-namespaces = In diesem Projekt wurden keine Namensräume mit Typen gefunden.
graph-single-layer = Für eine Abhängigkeitskarte braucht es mindestens zwei Schichten. Mit der Ansicht „Namespaces“ siehst du die Namensräume dieser Schicht.
graph-failed = Die Karte konnte nicht geladen werden.
graph-fit-key = F
graph-open-key = Enter
graph-display-label = Anzeige
graph-display-count = Anzeige ({ $count })
graph-depth-label = Tiefe
graph-depth-off = Die Tiefe gilt für Namespaces und Module. Wähle zuerst die Ebene „Namespaces“ oder „Module“.
graph-depth-all = alle
graph-depth-1 = 1 Stufe
graph-depth-2 = 2 Stufen
graph-selected-type = Typ
graph-types-more = { $count } weitere Typen sind nicht gezeigt.
graph-unresolved-uses = { $count } Importe nennen Pakete des Workspace ({ $packages }), aber kein eindeutiges Symbol daraus: der Name kommt im Paket mehrfach vor, ist ein Mitglied eines Typs oder entsteht erst beim Build. Sie zählen als Abhängigkeit auf das Paket als Ganzes.
graph-legend-probable = nur wahrscheinlich (Zahl = Stellen; gelb an der ausgewählten Box)
graph-legend-weak = übrige Abhängigkeit
graph-legend-weak-hint = Dünne graue Linien sind Abhängigkeiten, die den Regeln entsprechen und die ausgewählte Box nicht berühren. Sie sind blass gezeichnet, damit die Auswahl hervortritt.
graph-panel-empty = Nichts ausgewählt. Klicke eine Box der Karte an, um hier ihre Details zu sehen.
graph-probable-note = Gestrichelte Linien sind keine Abhängigkeiten im Sinn der Regeln. Sie sind grau, bis eine Box ausgewählt ist; dann werden die an der Box gelb. Sie zeigen, wohin Namen mit mehreren möglichen Zielen zeigen.
graph-types-pick = Wähle im Explorer zuerst einen Typ.
graph-namespaces-more = { $count } weitere Namensräume werden nicht gezeigt.
graph-namespace-alone = Dieser Namensraum nutzt keinen anderen und wird von keinem genutzt.
graph-selected-namespace = Namensraum
graph-toggle-critical = Kritische hervorheben
graph-toggle-critical-level = Auf der Ebene „Schichten“ und „Module“ gibt es keine kritischen Symbole zu markieren. Wähle die Ebene „Namespaces“ oder „Typ-Fokus“.
graph-toggle-critical-no-annotations = Dieser Server liefert keine Anmerkungen, daher gibt es keine kritischen Symbole.
graph-toggle-critical-only = nur Kritische und ihre Nachbarn
graph-legend-critical = Systemkritisch
graph-critical-none = Auf dieser Karte ist kein Symbol kritisch.
graph-mode-modules = Module
graph-selected-module = Modul
graph-modules-more = { $count } weitere Module werden hier nicht gezeigt; Zyklen und Auffälligkeiten zählen trotzdem alle Module.
graph-modules-table-title = Module
graph-modules-col-module = Modul
graph-modules-col-layer = Schicht
graph-modules-col-in = ein
graph-modules-col-out = aus
graph-modules-col-stability = Stabilität
graph-modules-col-types = Typen
graph-modules-badge-cycle = im Zyklus
graph-modules-badge-violations = { $count ->
    [one] 1 Verstoß
   *[other] { $count } Verstöße
}
graph-modules-col-in-hint = So viele Stellen in anderen Modulen nutzen dieses Modul.
graph-modules-col-out-hint = So viele Stellen in diesem Modul nutzen andere Module.
graph-modules-col-stability-hint = Stabilität = aus ÷ (ein + aus). 0 heißt: Viele hängen davon ab und es hängt von wenig ab, es ändert sich besser selten. 1 heißt das Gegenteil.
graph-modules-cycles-title = Zyklen
graph-modules-cycles-none = Keine Zyklen zwischen Modulen.
graph-modules-cycle-edge = { $from } → { $to }: { $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}
graph-modules-cycle-resolve = Den Zyklus beendet man mit der schwächsten Kante: { $from } → { $to } ({ $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}).
graph-modules-violations-title = Gegen die Schichtung
graph-modules-violation = { $from } ({ $fromLayer }) → { $to } ({ $toLayer }): { $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}
graph-modules-risks-title = Auffällig
graph-modules-risk = { $module } (Stabilität { $stability }) wird von { $incoming ->
    [one] 1 Stelle
   *[other] { $incoming } Stellen
} genutzt und hängt selbst von { $other } ab (Stabilität { $otherStability }), das sich häufiger ändert.
graph-modules-places-show = { $count ->
    [one] Die Stelle zeigen
   *[other] Die { $count } Stellen zeigen
}
graph-modules-places-hide = Stellen ausblenden
graph-modules-place-uses = { $from } → { $to }
graph-modules-places-more = { $count ->
    [one] 1 weitere Stelle wird nicht gezeigt.
   *[other] { $count } weitere Stellen werden nicht gezeigt.
}
graph-modules-places-col-file = Datei
graph-modules-places-col-from = Von
graph-modules-places-col-to = Nach
graph-modules-places-col-folder = Ordner
graph-modules-places-failed = Die Stellen ließen sich nicht laden.
graph-modules-legend-cycle = im Zyklus
graph-toggle-violations-only-hint = Nur in der Ansicht „Schichten“ verfügbar: Nur dort werden Verstöße gegen die Schichtung als Verbindungen gezeichnet. Bei Modulen zeigt die Seitenleiste sie unter „Gegen die Schichtung“.
graph-modules-badge-cycle-hint = Zyklus: Dieses Modul hängt über andere Module von sich selbst ab (A braucht B, B braucht A). Die Seitenleiste nennt die schwächste Kante, mit der man den Zyklus beendet.

# Matrix view of the dependencies (ADR 0192, mock 78).
graph-view-label = Ansicht
graph-view-map = Karte
graph-view-matrix = Matrix
graph-view-matrix-off = Die Matrix zeigt Module. Wähle zuerst die Ebene „Module“.
graph-view-picture = Bild
graph-view-picture-off = Das Bild zeigt die Schichten. Wähle zuerst die Ebene „Schichten“.
graph-matrix-aria = Abhängigkeitsmatrix der Module
graph-matrix-search = Modul suchen
graph-matrix-group = Nach Schichten gruppieren
graph-matrix-copy = Als Markdown kopieren
graph-matrix-copied = Kopiert
graph-matrix-copy-failed = Nicht kopiert
graph-matrix-corner = Zeile nutzt Spalte
graph-matrix-no-layer = (ohne Schicht)
graph-matrix-cell = { $from } nutzt { $to }: { $count }
graph-matrix-none = Es gibt keine Abhängigkeiten zwischen Modulen zu zeigen.
graph-matrix-how-title = Wie man liest
graph-matrix-how = Eine Zeile nutzt eine Spalte, die Zahl sind die Verwendungen. Unter der Diagonale nutzt ein Modul eines, das vor ihm steht, wie gewollt. Über der Diagonale geht eine Abhängigkeit zurück, das ist ein Verstoß. Ein oranger Rahmen markiert einen Zyklus.
graph-matrix-legend-title = Legende
graph-matrix-legend-few = wenige Verwendungen
graph-matrix-legend-many = viele Verwendungen
graph-matrix-legend-violation = Verstoß gegen Schichten oder Regeln
graph-matrix-legend-cycle = Teil eines Zyklus
graph-matrix-side-kind = Beziehung
graph-matrix-side-empty = Wähle ein Feld, um die Beziehung und ihre Stellen zu sehen.
graph-matrix-fact-uses = Verwendungen
graph-matrix-fact-reverse = Gegenrichtung
graph-matrix-fact-kind = Art
graph-matrix-kind-cycle = Zyklus
graph-matrix-kind-violation = Verstoß
graph-matrix-kind-plain = Erlaubt
graph-matrix-reverse-none = keine
graph-matrix-fact-layers = Schichten
graph-matrix-summary = { $modules } Module · { $relations } Beziehungen · { $violations } Verstöße · { $cycles } Zyklen
graph-matrix-violations-title = Verstöße in dieser Ansicht
graph-matrix-cell-violation = { $from } nutzt { $to }: { $count }, Verstoß
graph-matrix-cell-cycle = { $from } nutzt { $to }: { $count }, im Zyklus
graph-matrix-collapse = Diese Schicht einklappen
graph-matrix-expand = Diese Schicht wieder zeigen

# Bundled edges view of the dependencies (ADR 0193, mock 82).
graph-view-bundled = Gebündelt
graph-unit-label = Ebene
graph-unit-modules = Module
graph-unit-files = Dateien
graph-unit-files-places = Die Stellen einer Abhängigkeit zwischen zwei Dateien werden noch nicht aufgelistet. Wähle die Ebene „Module“, um einer Abhängigkeit bis zum Code zu folgen.
graph-files-more = { $count } weitere Dateien werden hier nicht gezeigt; Zyklen und Verstöße zählen trotzdem alle Dateien.
graph-files-matrix-summary = { $modules } Dateien · { $relations } Beziehungen · { $violations } Verstöße · { $cycles } Zyklen
graph-files-bundled-summary = { $modules } Dateien · { $relations } Beziehungen · { $violations } Verstöße
graph-bundled-aria = Gebündelte Abhängigkeiten der Module
graph-bundled-title = Gebündelte Kanten
graph-bundled-summary = { $modules } Module · { $relations } Beziehungen · { $violations } Verstöße
graph-bundled-only-violations = Nur Verstöße
graph-bundled-strength = Glättung der Bündel
graph-bundled-loose = locker
graph-bundled-tight = fest gebündelt
graph-bundled-how-title = Wie man liest
graph-bundled-how = Außen die Module, nach Schichten gruppiert. Eine Linie ist eine Abhängigkeit zwischen zwei Modulen; Linien mit ähnlichem Weg laufen als Strang durch die Mitte. Wähle ein Modul, um zu sehen, was es nutzt und wer es nutzt. Verstöße bleiben rot. Für genaue Zahlen gibt es die Matrix.
graph-bundled-legend-out = das gewählte Modul nutzt
graph-bundled-legend-in = nutzt das gewählte Modul
graph-bundled-legend-violation = Verstoß
graph-bundled-legend-other = übrige Abhängigkeiten (abgeblendet)
graph-bundled-side-kind = Modul
graph-bundled-side-empty = Wähle ein Modul im Bild oder in der Liste, um seine Beziehungen zu sehen.
graph-bundled-list-title = Module
graph-bundled-fact-uses = Nutzt
graph-bundled-fact-used-by = Genutzt von
graph-bundled-fact-violations = Verstöße
graph-bundled-fact-cycle = Zyklus
graph-bundled-yes = im Zyklus
graph-bundled-none = keine
graph-bundled-strongest = Stärkste Beziehungen
graph-bundled-relation-out = { $module } →
graph-bundled-relation-in = ← { $module }
graph-bundled-clear = Kein Modul wählen
# Die Matrix für große Projekte (ADR 0198, Mocks 84 bis 86).
graph-matrix-fold = Nach Ordnern gruppieren
graph-matrix-fold-off = Die Ordner gelten nur, solange „Nach Ordnern gruppieren“ an ist und kein Modul im Fokus steht.
graph-matrix-only-used = Nur Module mit Beziehungen
graph-matrix-open-all = Alle Ordner aufklappen
graph-matrix-close-all = Alle Ordner zuklappen
graph-matrix-folder-close = Ordner { $path } zuklappen
graph-matrix-folder-open = Ordner { $path } aufklappen ({ $count } Module)
graph-matrix-cell-tip = { $from } nutzt { $to }: { $count }
graph-matrix-zoom = Zoom
graph-matrix-zoom-value = { $percent } %
graph-matrix-mode = Zeigen
graph-matrix-mode-all = Ganze Matrix
graph-matrix-mode-focus = Fokus auf ein Modul
graph-matrix-focus-none = Klicke auf den Namen eines Moduls im Zeilen- oder Spaltenkopf oder wähle ein Feld, um das Modul festzulegen.
graph-matrix-focus-head = Fokus auf { $name }
graph-matrix-focus-button = Fokus auf { $name }
graph-matrix-focus-summary = { $shown } von { $all } Modulen: { $name }, was es nutzt und wer es nutzt
graph-matrix-overview = Übersicht der ganzen Matrix; ein Klick springt an die Stelle
graph-matrix-parts-title = Hinter diesem Feld ({ $count })
graph-matrix-part = { $from } → { $to }: { $count }
graph-matrix-parts-hint = Ein Klick auf ein Paar klappt beide Ordner auf und wählt es.
graph-matrix-inner-violation = ! Verstoß im Ordner
graph-matrix-inner-cycle = ! Zyklus im Ordner

graph-possible-title = Mögliche Zyklen
graph-possible-badge = nicht gezählt
graph-possible-note = Sie entstehen erst, wenn man wahrscheinliche Verweise mitzählt. Sie ändern keine Zahl und keine Regel.
graph-possible-via = über
graph-possible-mark = möglich
graph-toggle-possible = Mögliche Zyklen zeigen
graph-toggle-possible-hint = Nur auf der Ebene „Module“ verfügbar: Dort stehen die Zyklen zwischen Modulen.
graph-possible-more = … und { $count } weitere. Das Werkzeug get_dependencies listet alle.
