# Die Ansicht "Änderung": was der Unterschied zwischen zwei Snapshots trifft (ADR 0097, Mocks 29 und erw-auswirkung).

nav-change = Änderung
change-view-title = Änderung
change-view-subtitle = Was trifft diese Änderung?
change-view-no-project = Zuerst ein Projekt wählen, dessen Snapshots verglichen werden sollen.
change-view-load-failed = Der Vergleich konnte nicht gelesen werden.
change-view-no-base = Für den neuesten Snapshot gibt es noch keine passende Basis: Die älteren Snapshots haben andere Namensregeln benutzt. Wählen Sie links einen Snapshot, der nach dem Wechsel der Namensregeln entstanden ist, oder scannen Sie das Projekt noch einmal vollständig.
change-view-reading = Die Snapshots werden verglichen …
change-view-too-few = Das Projekt hat weniger als zwei Snapshots, also gibt es noch nichts zu vergleichen.
change-view-tabs-label = Ansichten der Änderung
change-view-tab-impact = Auswirkung
change-view-tab-compare = Vergleich
change-view-panel-label = Der Vergleich zweier Snapshots

change-view-base = Basis (vorher)
change-view-target = Ziel (nachher)
change-view-run = Vergleichen
change-view-scan-option = Snapshot vom { $time }
change-view-scan-current = Aktueller Snapshot ({ $time })

change-view-kind-in-between = zwischendurch
change-view-kind-in-between-hint = Das Symbol war nur in einem älteren der gewählten Ziel-Snapshots vorhanden, im neuesten nicht.
change-view-timeline-label = Gewählte Snapshots in Zeitfolge
change-view-timeline-count = { $count } Snapshots verglichen
change-view-timeline-explain = { $steps } Schritte. Das Ziel fasst die { $newer } neueren Snapshots zusammen, der neueste Stand gewinnt.
change-view-timeline-change = Auswahl ändern
change-view-timeline-change-hint = Öffnet die Projektseite mit der Snapshot-Liste, dort lassen sich die Haken ändern.

change-view-copy = Als Markdown kopieren
change-view-copy-done = Kopiert
change-view-copy-failed = Nicht kopiert

change-view-tile-symbols = geänderte Symbole
change-view-tile-public = davon öffentlich
change-view-tile-usages = betroffene Verwendungen
change-view-tile-usages-certain = { $count } sicher
change-view-tile-open = nicht angepasste Stellen
change-view-tile-open-probable = + { $count } wahrscheinlich
change-view-tile-open-hint = Gezählt werden die sicheren Stellen. Wahrscheinliche Treffer (oft nur gleiche Namen) stehen daneben und gelten nicht als sicher offen.
change-view-tile-files = betroffene Dateien

change-view-col-symbol = Symbol
change-view-col-change = Änderung
change-view-col-visibility = Sichtbar
change-view-col-usages = Verw.
change-view-col-state = Zustand
change-view-col-owner = Pfad
change-view-col-file = Datei
change-view-col-code = Code
change-view-col-path = Datei
change-view-col-from = Stand aus

change-view-kind-removed = entfernt
change-view-kind-added = neu
change-view-kind-moved = verschoben
change-view-kind-signature = Signatur
change-view-kind-visibility = Sichtbarkeit
change-view-kind-content = Inhalt
change-view-kind-value = Wert
change-view-kind-by-shape = Nach Name und Form

change-view-visibility-public = öffentlich
change-view-visibility-protected = geschützt
change-view-visibility-internal = intern
change-view-visibility-private = privat

change-view-state-open = { $count } offen
change-view-state-open-split = { $certain } sicher, { $probable } wahrscheinlich offen
change-view-state-open-probable = { $count } wahrscheinlich offen
change-view-state-cut-hint = Die Liste der Verwendungen ist abgeschnitten: Es können mehr Stellen offen sein, als hier gezählt.
change-view-state-adapted = angepasst
change-view-state-none = keine Prüfliste

change-view-table-label = Symbole, die die Änderung trifft
change-view-none = Die beiden Snapshots unterscheiden sich in keinem Symbol.
change-view-same = Nichts geändert: beide Snapshots haben denselben Inhalt, weil zwischen ihnen keine Datei geändert wurde.

change-view-detail-signature = Geänderte Signatur
change-view-detail-visibility = Geänderte Sichtbarkeit
change-view-detail-removed = Entferntes Symbol
change-view-detail-added = Neues Symbol
change-view-detail-content = Geänderter Inhalt
change-view-detail-moved = Verschobenes Symbol
change-view-detail-narrowed = Die Sichtbarkeit wurde enger.
change-view-detail-no-checklist = Nur der Inhalt hat sich geändert oder das Symbol ist neu: Seine Verwendungen können durch diese Änderung nicht brechen, darum gibt es keine Prüfliste.
change-view-detail-label = Verwendungen des gewählten Symbols
change-view-usages-count = { $count ->
    [one] { NUMBER($count) } Verwendung
   *[other] { NUMBER($count) } Verwendungen
}
change-view-usages-certain = { $count } sicher
change-view-certainty-tip = Stufe 2 hat diese Stellen nicht geprüft: Sie sind nur über den Namen gefunden und können falsch oder unvollständig sein.
change-view-usages-probable = { $count } wahrscheinlich
change-view-usages-cut = { $shown } von { $total } Verwendungen sind aufgelistet.
change-view-usages-all-adapted = Keine Stelle ist mehr offen: Jede Verwendung wurde in der Änderung angepasst.
change-view-filter-open = Nur offene · { $count }
change-view-filter-all = Alle · { $count }
change-view-filter-label = Welche Verwendungen aufgelistet werden
change-view-group-open = { $count ->
    [one] { NUMBER($count) } Stelle offen
   *[other] { NUMBER($count) } Stellen offen
}
change-view-times-title = { $count }-mal in dieser Zeile verwendet, in den Spalten { $columns }
change-view-group-adapted = angepasst
change-view-status-not-touched = nicht angefasst
change-view-status-adapted = in der Änderung angepasst
change-view-confidence-certain = sicher
change-view-confidence-probable = wahrscheinlich
change-view-checklist-note = „Nicht angefasst“ ist die Prüfliste: Stellen, die das geänderte Symbol verwenden, aber in diesem Unterschied nicht geändert wurden. Eine Zeile, die das Symbol mehrmals verwendet, steht einmal da, mit „×n“; gezählt werden die Stellen.
change-view-lines-note = Die Zeilen der Verwendungen gelten für den älteren Snapshot vom { $time }. Hat sich eine Datei seitdem geändert, steht die Stelle in der aktuellen Datei woanders oder gibt es sie nicht mehr.

change-view-violations = { $count ->
    [one] { NUMBER($count) } neuer Schichtverstoß
   *[other] { NUMBER($count) } neue Schichtverstöße
}
change-view-cycles = { $count ->
    [one] { NUMBER($count) } neuer Schichtzyklus
   *[other] { NUMBER($count) } neue Schichtzyklen
}
change-view-edge = { $from } nutzt { $to } ({ $count } Verweise)
change-view-critical = Systemkritisch
change-view-critical-outcome = ist als systemkritisch markiert und wurde { $outcome }.
change-view-outcome-removed = entfernt
change-view-outcome-moved = verschoben
change-view-outcome-changed = geändert
change-view-cut = Die Antwort wurde auf die eingestellte Grenze gekürzt; die Zahlen zählen die aufgelisteten Einträge.

change-view-card-added = Neu
change-view-card-added-hint = Symbole
change-view-card-changed = Geändert
change-view-card-changed-hint = Signatur { $signature } · Sichtbarkeit { $visibility } · Inhalt { $content }
change-view-card-changed-hint-cut = Von den { $shown } aufgelisteten: Signatur { $signature } · Sichtbarkeit { $visibility } · Inhalt { $content }
change-view-card-removed = Entfernt
change-view-card-removed-hint = Aufrufer prüfen
change-view-card-moved = Verschoben
change-view-card-moved-hint = in eine andere Datei
change-view-list-label = Die Symbole des Unterschieds
change-view-compare-note = Zwei Snapshots desselben Projekts. „Auswirkung“ zeigt die betroffenen Stellen.

change-view-filter-bar-label = Symbole filtern
change-view-filter-query-label = Nach Pfad suchen
change-view-filter-query-placeholder = Symbol oder Pfad suchen
change-view-filter-cause-label = Art der Änderung
change-view-filter-cause-all = Alle Änderungen
change-view-filter-cause-added = Neu
change-view-filter-cause-changed = Geändert
change-view-filter-cause-removed = Entfernt
change-view-filter-cause-moved = Verschoben
change-view-filter-kind-label = Art des Symbols
change-view-filter-kind-all = Alle Arten
change-view-filter-public = Nur öffentliche
change-view-filter-in-between = Nur zwischendurch
change-view-filter-in-between-off = Nur bei mehreren Ziel-Snapshots: Haken Sie in der Snapshot-Liste mehr als einen neueren Snapshot an.
change-view-filter-only-open = Nur mit offenen Stellen
change-view-filter-reset = Filter zurücksetzen
change-view-filter-reset-off = Es ist kein Filter gesetzt, also gibt es nichts zurückzusetzen.
change-view-filter-only-open-off = Der Vergleich hat keine Checkliste, also keine offenen Stellen.
change-view-filter-count = { $shown } von { $listed }
change-view-filter-count-cut = { $shown } von { $listed } aufgelisteten ({ $total } insgesamt)
change-view-filter-empty = Kein Symbol passt zum Filter.

# Die Ansicht „Kennzahlen“ (ADR 0114, Mock 43 a).
change-view-tab-metrics = Kennzahlen
change-metrics-reading = Die Kennzahlen werden gelesen …
change-metrics-load-failed = Die Kennzahlen konnten nicht gelesen werden.
change-metrics-card-worse = Verschlechtert
change-metrics-card-worse-hint = Objekte, { $crossing } über einer Grenze
change-metrics-card-better = Verbessert
change-metrics-card-better-hint = Objekte, { $crossing } unter die Grenze
change-metrics-card-same = Gleich geblieben
change-metrics-card-same-hint = nicht aufgelistet
change-metrics-card-same-unknown = eine Liste wurde gekürzt
change-metrics-card-new = Nicht vergleichbar
change-metrics-card-new-hint = neu { $added } · entfernt { $removed }
change-metrics-filter-label = Kennzahl
change-metrics-filter-all = Alle
change-metrics-metric-loc = Zeilen
change-metrics-metric-cc = Komplexität
change-metrics-metric-mi = Wartbarkeit
change-metrics-metric-ce = Kopplung aus
change-metrics-metric-instability = Stabilität
change-metrics-level-label = Ebene
change-metrics-level-member = Member
change-metrics-level-type = Typen
change-metrics-level-module = Module
change-metrics-list-worse = Verschlechtert
change-metrics-list-better = Verbessert
change-metrics-col-object = Objekt
change-metrics-col-values = Von → nach
change-metrics-unavailable = Diese Kennzahl gibt es nur für Typen und Module.
change-metrics-card-new-unknown = Vergleich nicht gelesen
change-metrics-copy-waiting = Erst wenn die Kennzahlen gelesen sind.
change-metrics-copy-failed = Die Kennzahlen konnten nicht gelesen werden, daher gibt es nichts zu kopieren.
change-metrics-list-label = Objekte, deren Kennzahlen sich bewegt haben
change-metrics-crossing-into = über der Grenze
change-metrics-crossing-out = unter der Grenze
change-metrics-none = Kein Objekt hat sich über seine Schwelle hinaus bewegt.
change-metrics-note = Verglichen werden Typen, Member und Module, die in beiden Snapshots vorkommen (gleicher Schlüssel wie im Vergleich). Neue und entfernte Objekte stehen in der Ansicht „Vergleich“. Gezählt wird erst ab einer Schwelle (Einstellung compare.metric_*), damit ein Zeilenwechsel nicht als Verschlechterung gilt.
change-jump-open = { $name } im Explorer zeigen
change-jump-gone = Nicht im letzten Snapshot, der Explorer kann es nicht zeigen: { $name }
change-jump-missing = „{ $name }“ gibt es im letzten Snapshot nicht (mehr), der Explorer kann es nicht zeigen. Neu scannen.
change-jump-failed = Das Symbol konnte nicht im Explorer geöffnet werden.

change-view-kind-removed-hint = Das Symbol gibt es im neueren Snapshot nicht mehr. Eine Umbenennung zählt als entfernt plus neu.
change-view-kind-added-hint = Das Symbol gibt es erst im neueren Snapshot.
change-view-kind-moved-hint = Das Symbol liegt in einer anderen Datei oder einem anderen Ordner als vorher.
change-view-kind-signature-hint = Die Signatur hat sich geändert: Aufrufer können brechen, darum gibt es eine Prüfliste.
change-view-kind-visibility-hint = Die Sichtbarkeit hat sich geändert: Aufrufer können brechen, darum gibt es eine Prüfliste.
change-view-kind-content-hint = Nur der Rumpf hat sich geändert, Name, Signatur und Sichtbarkeit sind gleich. Aufrufer können dadurch nicht brechen.
change-view-kind-value-hint = Nur der Wert einer Konstante hat sich geändert (gleicher Typ und gleiche Art von Wert). Stellen, die sie lesen, können dadurch nicht brechen; die Verwendungen sind nur ein Hinweis.
change-view-kind-by-shape-hint = Nicht am Schlüssel erkannt: Name, Art und Form stimmen mit genau einem entfernten und einem neuen Symbol überein. Eine begründete Annahme, keine Gewissheit.
change-view-state-none-hint = Keine Prüfliste, weil die Verwendungen durch diese Änderung nicht brechen können (nur der Inhalt geändert oder das Symbol ist neu).
change-view-usages-none-hint = Keine Zahl: Das Symbol ist neu, oder die Zahl wird nur für die ersten aufgelisteten Symbole gelesen.
change-view-usages-info-hint = Direkte Verwendungen im älteren Snapshot. Nur zur Information: Weil nur der Inhalt geändert wurde, können sie nicht brechen, darum gibt es keine Prüfliste.
change-view-detail-content-hint = Gespeichert ist nur ein Hash des Inhalts, nicht der alte Code. Darum ist erkennbar, dass sich der Rumpf geändert hat, aber nicht was.
change-view-tile-open-bridged = + { $count } über Brücke
change-view-state-open-bridged = { $count } über Brücke offen
change-view-bridge-count = Über Brücke: { $count }
change-view-bridge-open = { $count } offen
change-view-bridge-pill = über Brücke
change-view-bridge-hint = Diese Stellen legt eine Brücken-Regel der Projektdatei fest. Kein Scan hat sie im Code gefunden; sie werden getrennt von den sicheren und wahrscheinlichen Verwendungen gezählt.
change-view-timeline-point-hint = Zeigt nur Symbole, deren Zielstand aus diesem Snapshot stammt. Noch einmal klicken hebt die Auswahl auf.
change-view-timeline-point-off = Nicht im Reiter Kennzahlen.

change-view-col-risk = Risiko
change-view-risk-high = Hoch
change-view-risk-medium = Mittel
change-view-risk-routine = Routine
change-view-risk-high-hint = Zuerst ansehen: mindestens ein harter Grund trifft zu, zum Beispiel ein kritisches Symbol, ein Schichtverstoß oder eine geänderte Schnittstelle mit offenen Verwendungen.
change-view-risk-medium-hint = Einen Blick wert: mehrere weiche Gründe treffen zu, zum Beispiel viele Aufrufer, ein komplexer Rumpf oder kein Test.
change-view-risk-routine-hint = Kein Grund, genauer hinzusehen. Änderungen nur an Inhalt oder Wert bleiben Routine, solange kein harter Grund zutrifft.
change-view-risk-reason-critical = Als kritisch markiert
change-view-risk-reason-layer-break = Verletzt eine Schichtregel
change-view-risk-reason-open-usages = { $count ->
    [one] { NUMBER($count) } Verwendung nicht angepasst
   *[other] { NUMBER($count) } Verwendungen nicht angepasst
}
change-view-risk-reason-many-callers = { $count ->
    [one] { NUMBER($count) } Aufrufer
   *[other] { NUMBER($count) } Aufrufer
}
change-view-risk-reason-complexity = Komplexer Rumpf
change-view-risk-reason-new-finding = Neuer Konventionsbefund
change-view-risk-reason-untested = Kein Test gefunden
change-view-risk-reason-hotspot = Hotspot
change-view-risk-none = Kein Grund
change-view-risk-unread = { $count ->
    [one] { NUMBER($count) } Symbol hat eine geänderte Schnittstelle, deren Verwendungen nicht gelesen wurden, daher kann die Stufe zu niedrig sein.
   *[other] { NUMBER($count) } Symbole haben eine geänderte Schnittstelle, deren Verwendungen nicht gelesen wurden, daher kann die Stufe zu niedrig sein.
}
change-view-risk-findings-unchecked = Der Grund „Neuer Befund der Konventionsprüfung“ wurde für dieses Paar nicht geprüft: Die Befunde der Code-Regeln sind für die Basis oder das Ziel nicht gespeichert, ein fehlender Grund heißt also nicht, dass es keinen neuen Befund gibt.
change-view-filter-only-high = Nur Hoch
change-view-group-releases = Releases
change-view-group-snapshots = Snapshots

change-review-tab = Prüfung
change-review-none = Noch keine Prüfung dieser Änderung. Geben Sie ihr einen Namen und starten Sie eine: Jedes Symbol und jede Datei der Änderung wird zu einem Eintrag, den Sie abhaken.
change-review-name-label = Name der neuen Prüfung
change-review-name-placeholder = Name der Prüfung
change-review-scope-title = Was soll geprüft werden?
change-review-scope-release = Alles seit Release { $name }
change-review-scope-release-note = Die Basis ist das Release. Gezeigt wird nur, was danach dazukam.
change-review-scope-last = Alles seit meiner letzten Prüfung
change-review-scope-last-note = Die Basis ist der Stand der Prüfung „{ $name }“. Gezeigt wird nur, was seitdem neu ist oder sich geändert hat.
change-review-scope-own = Meine eigene Auswahl von Snapshots
change-review-scope-own-note = Nimmt die Snapshots, die in dieser Ansicht angehakt sind. Der älteste ist die Basis.
change-review-default-name = Seit { $name }
change-review-default-name-own = Prüfung meiner Auswahl
change-review-start = Prüfung starten
change-review-choose = Prüfung
change-review-delete = Prüfung löschen
change-review-search = Symbol oder Pfad suchen
change-review-filter-label = Was die Liste zeigt
change-review-filter-left = Offen und wieder geändert
change-review-filter-all = Alle
change-review-filter-later = Zurückgestellt
change-review-filter-checked = Geprüft
change-review-table-label = Einträge der Prüfung
change-review-head-name = Symbol oder Datei
change-review-head-state = Zustand
change-review-tick = { $name } abhaken
change-review-later = Später
change-review-later-undo = Nicht später
change-review-later-pill = später
change-review-again-content = wieder geändert
change-review-again-signature = Signatur wieder geändert
change-review-again-both = wieder geändert, mit Signatur
change-review-gone = entfernt
change-review-card-checked = Geprüft
change-review-card-of = von { $total } ({ $percent } %)
change-review-card-again = Wieder geändert
change-review-card-again-hint = Schon geprüft, aber das Symbol oder die Datei hat sich seitdem geändert. Nach dem Ansehen erneut abhaken.
change-review-card-later = Zurückgestellt
change-review-card-later-hint = Einträge, zu denen Sie zurückkommen wollen.
change-review-head-level = Stufe
change-review-mode-work = Arbeitsmodus
change-review-mode-overview = Überblick
change-review-card-level = { $checked } von { $total }
change-review-work-queue = Warteschlange der Prüfung
change-review-work-why = Warum steht das hier
change-review-work-group-high = Zuerst ansehen
change-review-work-group-medium = Danach ansehen
change-review-work-group-routine = Routine
change-review-work-group-objected = Beanstandet, wartet auf den Agenten
change-review-work-hard = hart
change-review-work-soft = weich
change-review-work-position = { $position } von { $total }
change-review-work-unread = Die Verwendungen dieses Symbols wurden dort, wo es zählt, nicht gelesen. Seine Stufe kann daher zu niedrig sein.
change-review-work-next = Geprüft, weiter
change-review-work-keys = Enter prüft und geht weiter, J und K gehen durch die Warteschlange
change-review-md-head = # Prüfung: { $name }
change-review-md-progress = { $checked } von { $total } geprüft, { $later } zurückgestellt, { $again } wieder geändert.
change-review-md-open = ## Noch offen
change-review-md-name = `{ $name }`
change-review-md-plain = - { $name }
change-review-md-line = - { $name } · { $level } · { $reasons }
change-review-work-task = Aufgabe für den Agenten
change-review-task-title = { $name } erneut prüfen
change-review-task-text = Bitte { $name } erneut prüfen. Darum steht es auf der Liste: { $reasons }
change-review-work-done = Alles in dieser Prüfung ist geprüft.
change-review-failed = Die Prüfung konnte nicht gelesen werden.
change-review-mine-title = Meine Prüfungen
change-review-mine-name = Prüfung
change-review-mine-size = Einträge
change-review-mine-progress-head = Fortschritt
change-review-mine-progress = Fortschritt von { $name }
change-review-mine-stand = Stand
change-review-mine-open = offen
change-review-mine-done = abgeschlossen
change-review-mine-again = { $count } wieder geändert
change-review-scope-recommended = empfohlen
change-review-code = Code vorher und nachher
change-review-code-reading = Der Code wird gelesen
change-review-code-failed = Der Code konnte nicht gelesen werden. Dafür ist das Recht zum Lesen des Quelltexts nötig.
change-review-code-not-git = Den Code vorher und nachher gibt es nur bei Git-Projekten.
change-review-code-no-commit = Ein Scan dieser Prüfung hat keinen Commit, der alte Code kann daher nicht gelesen werden.
change-review-code-no-code = Für diesen Eintrag gibt es im Klon keinen Code zu zeigen.
change-review-code-cut = (gekürzt)
change-review-code-old = Vorher
change-review-code-new = Nachher
change-review-scope-change = Umfang ändern
change-review-scope-change-title = Was soll diese Prüfung umfassen?
change-review-scope-change-note = Haken und Notizen bleiben. Was der neue Umfang dazunimmt, kommt offen dazu; Einträge, die nicht mehr dazugehören, bleiben ohne Stufe in der Liste.
change-review-scope-change-apply = Umfang übernehmen
change-review-scope-change-cancel = Abbrechen
