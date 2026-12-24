# Explorer-Ansicht.

explorer-title = Explorer
explorer-freshness = Arbeitsordner · { $age } alt
explorer-filter-tree = Baum filtern
explorer-action-uses = Verwendungen
explorer-action-graph = Schicht-Graph
explorer-tab-members = Member { $count }
explorer-tab-dependencies = Abhängigkeiten { $count }
explorer-filter-all = Alle
explorer-filter-properties = Properties
explorer-filter-methods = Methoden
explorer-filter-public-only = nur public
explorer-column-name = Name
explorer-column-signature = Typ / Signatur
explorer-column-access = Zugriff
explorer-column-uses = Verw.
explorer-column-lines = Zeilen
explorer-status-totals = { $types } Typen · { $methods } Methoden · { $properties } Properties
explorer-status-virtualised = Baum virtualisiert: { $rendered } von { $total } Zeilen gerendert
explorer-action-editor = Im Editor öffnen
explorer-back-to-members = ← Zurück zu den Members
explorer-collapse-all = Alles einklappen
explorer-reveal-selection = Auswahl im Baum zeigen
explorer-structure-label = Struktur
explorer-tree-column-languages = Sprachen
explorer-tree-column-count = Anzahl
explorer-details-label = Details
explorer-column-complexity = CC
explorer-column-complexity-tip = Zyklomatische Komplexität: bis { $good } gut, bis { $medium } mittel, darüber hoch
explorer-column-uses-tip = Stellen, an denen der Member verwendet wird
explorer-layer-other = (ohne Schicht)
explorer-namespace-root = (Wurzel)
explorer-group-fields = Properties & Felder
explorer-group-methods = Methoden
explorer-overview-title = Übersicht
explorer-overview-counts =
    { $layers ->
        [one] { NUMBER($layers) } Schicht
       *[other] { NUMBER($layers) } Schichten
    } · { $namespaces ->
        [one] { NUMBER($namespaces) } Namensraum
       *[other] { NUMBER($namespaces) } Namensräume
    } · { $types ->
        [one] { NUMBER($types) } Typ
       *[other] { NUMBER($types) } Typen
    }
explorer-overview-hint = Öffne eine Schicht und wähle einen Typ, dann siehst du seine Metriken und Members.
explorer-no-project-title = Kein Projekt geöffnet
explorer-no-project-text = Öffne zuerst in der Projektliste ein Projekt, dann erscheint hier seine Struktur.
explorer-not-scanned = Dieses Projekt wurde noch nicht gescannt. Scanne es in der Projektliste.
explorer-no-types = Der neueste Snapshot hat keine Typen gefunden.
explorer-no-members = Dieses Symbol hat keine Members.
explorer-load-failed = Die Struktur konnte nicht geladen werden.
explorer-metric-loc = Codezeilen
explorer-metric-loc-tip = Zeilen ohne Leer- und Kommentarzeilen
explorer-metric-cc = Σ zykl. Komplexität
explorer-metric-cc-tip = Summe der zyklomatischen Komplexität der Members: bis { $good } je Member gut, bis { $medium } mittel
explorer-metric-cc-max = Max. zykl. Komplexität
explorer-metric-cc-max-tip = Höchste zyklomatische Komplexität eines einzelnen Members: bis { $good } gut, bis { $medium } mittel
explorer-metric-mi = Wartbarkeit
explorer-metric-mi-tip = Wartbarkeitsindex 0 bis 100: ab { $good } gut, ab { $medium } mittel
explorer-metric-members = Members
explorer-metric-members-tip = Direkte Members des Typs
explorer-metric-ce = nutzt (Ce)
explorer-metric-ce-tip = Ausgehende Kopplung
explorer-metric-ca = genutzt von (Ca)
explorer-metric-ca-tip = Eingehende Kopplung
explorer-metric-instability = Instabilität
explorer-metric-instability-tip = Ce / (Ca + Ce): bis { $good } stabil, bis { $medium } mittel
explorer-metric-bound = Obergrenze
explorer-metric-bound-tip = Stufe 1 zählt jeden Verweis, auch die wahrscheinlichen, und Stufe 2 hat diese Sprache des Projekts nicht bestätigt: Der Wert ist eine Obergrenze.
explorer-group-types = Verschachtelte Typen
explorer-group-aliases = Typaliase
explorer-loading = Die Struktur wird gelesen …
explorer-metric-properties = Properties
explorer-metric-properties-tip = Properties des Typs
explorer-metric-fields = Felder u. a.
explorer-metric-fields-tip = Felder, Konstanten, Ereignisse und Enum-Werte
explorer-metric-methods = Methoden
explorer-metric-methods-tip = Methoden, Konstruktoren und Funktionen
explorer-source-name-hint = Alt+Klick: Verwendungen
explorer-source-label = Quelltext
explorer-source-loading = Quelltext wird gelesen …
explorer-source-failed = Der Quelltext konnte nicht gelesen werden.
explorer-source-unavailable = Der Quelltext eines Git-Projekts wird hier noch nicht gezeigt.
explorer-source-empty = Die Datei ist kürzer als beim letzten Snapshot. Scanne das Projekt neu.
explorer-source-truncated = Zeigt die ersten { $count } Zeilen der Deklaration.
explorer-source-no-colours = Zu lang für Syntaxfarben: der Code wird ohne Farben gezeigt.
explorer-source-cut = { $shown } von { $total } Zeilen gezeigt
explorer-source-pick = Wähle einen Typ oder ein Member, um den Quelltext zu sehen.
explorer-uses-open = Verwendungen anzeigen
explorer-source-excluded = Der Quelltext ist nicht Teil dieses Exports.
explorer-source-copy = Code kopieren
explorer-source-copied = Kopiert
explorer-source-copy-failed = Nicht kopiert
explorer-link-open = { $name } im Explorer zeigen
explorer-link-no-project = Öffne zuerst ein Projekt, dann kann das Symbol im Explorer gezeigt werden.
explorer-link-failed = Der Explorer konnte nicht geöffnet werden.
explorer-action-graph-off = Dieses Symbol gehört zu keiner Schicht, daher gibt es im Schichtgraphen nichts zu zeigen.
source-stale = Die Datei hat sich seit dem letzten Scan geändert, die Zeilen und Markierungen passen deshalb vielleicht nicht mehr zum Symbol. Bitte das Projekt neu scannen.
explorer-git-title = Git-Verlauf
explorer-git-source = Git
explorer-git-last = Letzte Änderung
explorer-git-changes = Commits
explorer-git-changes-count = { $count }
explorer-git-changes-more = mehr als { $count }
explorer-git-author = Hauptautor
explorer-git-author-share = { $name } ({ $share } %)
explorer-git-author-none = Keine Person zählt (Zeilen älter als der Verlauf, oder Bots)
explorer-git-author-hidden = Das Projekt zeigt keine Autoren
explorer-git-author-too-big = Nicht berechnet: Die Datei ist zu groß
explorer-git-author-too-slow = Nicht berechnet: Es hat zu lange gedauert
explorer-git-author-busy = Andere Dateien werden gerade berechnet, öffne diese gleich noch einmal
explorer-git-author-unavailable = Für diese Datei nicht verfügbar
explorer-git-none = Kein Commit im gelesenen Verlauf hat diese Zeilen geändert.
explorer-git-approximate = Die Commits werden dem Symbol über die Zeilen zugeordnet, die sie geändert haben (Näherung): Zeilen, die sich seit einem Commit verschoben haben, können falsch zugeordnet werden. Autoren erscheinen so, wie das Projekt sie anzeigt.
explorer-git-off-open = Einstellungen öffnen
explorer-git-off = Git-Verlauf ist aus. Im Reiter Git-Verlauf der Projekteinstellungen einschalten.
explorer-column-changed = Zuletzt geändert
explorer-column-changed-tip = Wann ein Commit die Zeilen des Mitglieds zuletzt berührt hat. Über die Zeilen der Commits zugeordnet, also eine Näherung.
explorer-column-changes = Änd. 12 M.
explorer-column-changes-tip = Wie viele Commits die Zeilen des Mitglieds in den letzten 12 Monaten berührt haben.
explorer-column-trend = Verlauf
explorer-column-trend-tip = Die Commits jedes der letzten 12 Monate, links der älteste. Sortiert nach der jüngsten Aktivität.
explorer-trend-label = Commits je Monat, der älteste zuerst: { $months }
