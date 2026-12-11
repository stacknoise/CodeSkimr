# Texts of the architecture drift (ADR 0219).

cli-cmd-drift = Show how layer violations, module cycles and coupling develop from scan to scan, with markers for a new program version and for changed rules (the answer of the command stats.drift)
cli-arg-drift-window = Only the scans of the last N days (all scans if left out)
cli-arg-drift-group = Put the points together: scan (every scan), day or week (the last scan of each)

drift-head = Architecture drift: { $scans } scans in the window, one point per { $grouping }.
drift-none = The project has no scan with figures yet. The series starts with the first scan after the update.
drift-row = { $figure }: now { $now }, 30 days ago { $month }, 6 months ago { $half }  { $verdict }
drift-markers = Markers:
drift-marker-version = { $time }  new program version { $version }
drift-marker-rules = { $time }  layers, rules or baseline changed
drift-figure-layer-new = Layer violations (new)
drift-figure-layer-old = Layer violations (old burdens)
drift-figure-cycles = Cycles between modules
drift-figure-coupling = Coupling (Ce, sum)
drift-verdict-better = better
drift-verdict-worse = worse
drift-verdict-same = the same
drift-verdict-unknown = no comparison yet
drift-gap = -
