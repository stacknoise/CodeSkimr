# Texte des Vergleichs zweier Scans und der Auswirkung des Unterschieds (ADR 0097).

compare-direct-only-note = Bekannt sind nur direkte Verwendungen; Reflection, Zeichenketten und andere Repositories sieht der Vergleich nicht.

compare-scans-head = Scans des Projekts: { $count } aufbewahrt (bis zu { $keep }), durchschnittliche Dauer { $average }.
compare-scans-none = Das Projekt hat noch keinen Scan.
compare-scans-line = { $snapshot }  { $created }  { $mode }  { $files } Dateien, { $changed } geändert, { $duration }  { $commit }  { $version }  { $origin }
compare-scans-steps = Das Speichern dauerte: { $steps }
compare-scans-step = { $step } { $ms } ms
compare-snapshots-head = Snapshots des Projekts: { $count } aufbewahrt.
compare-snapshots-none = Das Projekt hat noch keinen Snapshot.
compare-snapshots-line = { $snapshot }  { $created }  { $mode }  { $files } Dateien, { $symbols } Symbole, { $changed } geändert, von { $confirmed } Scans bestätigt  { $commit }  { $branch }  { $tag }
compare-snapshots-languages = Sprachen: { $languages }
compare-snapshots-language = { $language } { $files } Dateien, { $loc } Zeilen
compare-duration = { $ms } ms
compare-unknown = -

compare-head = Vergleich von Snapshot { $base } ({ $base_time }) mit Snapshot { $target } ({ $target_time }).
compare-counts = { $added } hinzugekommen, { $removed } entfernt, { $changed } geändert, { $moved } verschoben.
compare-added = Hinzugekommen ({ $shown } von { $total }):
compare-removed = Entfernt ({ $shown } von { $total }):
compare-changed = Geändert ({ $shown } von { $total }):
compare-moved = Verschoben ({ $shown } von { $total }):
compare-symbol-line = { $kind } { $name }  { $path }
compare-changed-line = { $kind } { $name }  { $path }  ({ $reasons })
compare-moved-line = { $kind } { $name }  { $from } -> { $path }
compare-narrowed = eingeschränkt
compare-critical = Kritische Symbole, die der Unterschied berührt:
compare-critical-line = { $kind } { $name }  { $outcome }
compare-violations = Neue Schichtverstöße:
compare-cycles = Neue Schichtzyklen:
compare-edge-line = { $from } -> { $to }  ({ $count } Verweise)
compare-cut = Die Listen wurden auf die eingestellte Grenze gekürzt; --json nennt die Gesamtzahlen.

change-head = Änderung von Snapshot { $base } zu Snapshot { $target }: { $changed } Symbole geändert oder entfernt, davon { $public } öffentlich.
change-usages = Verwendungen: { $certain } sicher, { $probable } wahrscheinlich; nicht angefasst: { $open_certain } sicher, { $open_probable } wahrscheinlich.
change-symbol = { $kind } { $name }  { $path }  ({ $cause })
change-usage-line = { $line }{ $times ->
    [1] { "" }
   *[other] { " " }×{ $times }
}  ({ $status })
change-cause-removed = entfernt
change-cause-changed = geändert: { $reasons }
change-status-adapted = angepasst
change-status-not-touched = nicht angefasst
change-status-not-touched-probable = nicht angefasst, wahrscheinlich
change-bridged = Über Brücke, deklariert und nicht geprüft: { $bridged } Stellen, davon { $open_bridged } nicht angefasst.
change-bridge-line = { $name }  { $path }  Brücken-Regel { $rule }: { $contract }  ({ $status })
change-no-impact = Der Unterschied ändert keine Signatur oder Sichtbarkeit und entfernt kein Symbol: keine Verwendung kann dadurch brechen.

change-md-title = ## CodeSkimr: Änderung von Snapshot { $base } zu Snapshot { $target }
change-md-changed = - Geänderte Symbole: { $changed }, davon öffentlich: { $public }
change-md-usages = - Verwendungen: { $certain } sicher, { $probable } wahrscheinlich
change-md-open = - Nicht angefasst: { $open_certain } sicher, { $open_probable } wahrscheinlich
change-md-bridged = - Über Brücke (deklariert, nicht geprüft): { $bridged }, nicht angefasst: { $open_bridged }
change-md-checklist = ### Nicht angefasst: diese Stellen prüfen
change-md-item = - [ ] `{ $path }:{ $line }`{ $times ->
    [1] { "" }
   *[other] { " " }×{ $times }
} { $kind } von `{ $symbol }` ({ $cause }), in `{ $holder }`
change-md-item-probable = - [ ] `{ $path }:{ $line }`{ $times ->
    [1] { "" }
   *[other] { " " }×{ $times }
} { $kind } von `{ $symbol }` ({ $cause }), in `{ $holder }` (wahrscheinlich, oft nur gleicher Name)
change-md-item-bridge = - [ ] `{ $path }` von `{ $symbol }` ({ $cause }), in `{ $holder }` (über Brücken-Regel `{ $rule }`, deklariert, nicht geprüft)
change-md-none = Jede Verwendung, die die Änderung brechen kann, ist in derselben Änderung angepasst.
change-md-violations = ### Neue Schichtverstöße
change-md-cycles = ### Neue Schichtzyklen
change-md-edge = - `{ $from }` -> `{ $to }` ({ $count } Verweise)
change-md-critical = ### Kritische Symbole, die die Änderung berührt
change-md-critical-line = - { $kind } `{ $name }`: { $outcome }
change-md-cut = Die Antwort wurde auf die eingestellte Grenze gekürzt; die Zahlen zählen die aufgelisteten Einträge.
change-md-note = > { $note }

metrics-head = Kennzahlen-Änderungen von Snapshot { $base } ({ $base_time }) zu Snapshot { $target } ({ $target_time }), Ebene { $level }: { $worse } schlechter, { $better } besser, { $looked } Objekte angesehen.
metrics-worse = Schlechter ({ $shown } von { $total }):
metrics-better = Besser ({ $shown } von { $total }):
metrics-line = { $kind } { $name }  { $path }  { $moves }
metrics-move = { $metric } { $from } -> { $to }
metrics-move-crossing = { $move } ({ $crossing })
metrics-name-loc = Zeilen
metrics-name-cc = Komplexität
metrics-name-mi = Wartbarkeit
metrics-name-ce = Kopplung aus
metrics-name-instability = Instabilität
metrics-into-poor = jetzt als schlecht bewertet
metrics-out-of-poor = nicht mehr als schlecht bewertet
metrics-none = Kein Objekt hat sich um seine Schwelle bewegt.

metrics-md-title = ## CodeSkimr: Kennzahlen von Snapshot { $base } zu Snapshot { $target }, Ebene { $level }
metrics-md-counts = - Verschlechtert: { $worse }, verbessert: { $better }, betrachtete Objekte: { $looked }
metrics-md-worse = ### Verschlechtert ({ $shown } von { $total })
metrics-md-better = ### Verbessert ({ $shown } von { $total })
metrics-md-line = - { $kind } `{ $name }` (`{ $path }`): { $moves }
metrics-md-none = Kein Objekt hat sich über seine Schwelle hinaus bewegt.

change-md-risk = ### Zuerst ansehen
change-md-risk-line = - { $kind } `{ $name }`: { $reasons }
change-md-risk-reason = { $reason ->
    [critical] als kritisch markiert
    [layer_break] verletzt eine Schichtregel
    [open_usages] { $count ->
        [one] { $count } Verwendung nicht angepasst
       *[other] { $count } Verwendungen nicht angepasst
    }
    [many_callers] { $count } Aufrufer
    [complexity] komplexer Rumpf
    [new_finding] neuer Konventionsbefund
    [untested] kein Test gefunden
    [hotspot] Hotspot
   *[other] { $reason }
}
