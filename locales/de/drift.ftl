# Texte der Architektur-Drift (ADR 0219).

cli-cmd-drift = Zeigt, wie sich Schichtverstöße, Zyklen zwischen Modulen und Kopplung von Scan zu Scan entwickeln, mit Markierungen für eine neue Programmversion und für geänderte Regeln (die Antwort des Befehls stats.drift)
cli-arg-drift-window = Nur die Scans der letzten N Tage (alle Scans, wenn nicht angegeben)
cli-arg-drift-group = Punkte zusammenfassen: scan (jeder Scan), day oder week (der letzte Scan je Tag oder Woche)

drift-head = Architektur-Drift: { $scans } Scans im Zeitraum, ein Punkt je { $grouping }.
drift-none = Das Projekt hat noch keinen Scan mit Kennzahlen. Die Reihe beginnt mit dem ersten Scan nach dem Update.
drift-row = { $figure }: jetzt { $now }, vor 30 Tagen { $month }, vor 6 Monaten { $half }  { $verdict }
drift-markers = Markierungen:
drift-marker-version = { $time }  neue Programmversion { $version }
drift-marker-rules = { $time }  Schichten, Regeln oder Baseline geändert
drift-figure-layer-new = Schichtverstöße (neu)
drift-figure-layer-old = Schichtverstöße (Altlast)
drift-figure-cycles = Zyklen zwischen Modulen
drift-figure-coupling = Kopplung (Ce, Summe)
drift-verdict-better = besser
drift-verdict-worse = schlechter
drift-verdict-same = gleich
drift-verdict-unknown = noch kein Vergleich
drift-gap = -
