# The screen "Change": what the difference between two snapshots hits (ADR 0097, mocks 29 and erw-auswirkung).

nav-change = Change
change-view-title = Change
change-view-subtitle = What does this change hit?
change-view-no-project = Pick a project first, the one whose snapshots you want to compare.
change-view-load-failed = The comparison could not be read.
change-view-no-base = The newest snapshot has no matching base yet: the older snapshots used different naming rules. Pick a snapshot on the left that was written after the naming rules changed, or scan the project fully once more.
change-view-reading = Comparing the snapshots …
change-view-too-few = The project has fewer than two snapshots, so there is nothing to compare yet.
change-view-tabs-label = Views of the change
change-view-tab-impact = Impact
change-view-tab-compare = Comparison
change-view-panel-label = The comparison of two snapshots

change-view-base = Base (before)
change-view-target = Target (after)
change-view-run = Compare
change-view-scan-option = Snapshot of { $time }
change-view-scan-current = Current snapshot ({ $time })

change-view-kind-in-between = in between
change-view-kind-in-between-hint = The symbol was only in an older one of the chosen target snapshots, not in the newest.
change-view-timeline-label = Chosen snapshots in order of time
change-view-timeline-count = { $count } snapshots compared
change-view-timeline-explain = { $steps } steps. The target combines the { $newer } newer snapshots, the newest state wins.
change-view-timeline-change = Change selection
change-view-timeline-change-hint = Opens the project page with the list of snapshots, where the ticks can be changed.

change-view-copy = Copy as Markdown
change-view-copy-done = Copied
change-view-copy-failed = Not copied

change-view-tile-symbols = changed symbols
change-view-tile-public = of them public
change-view-tile-usages = affected usages
change-view-tile-usages-certain = { $count } sure
change-view-tile-open = places not adapted
change-view-tile-open-probable = + { $count } probable
change-view-tile-open-hint = The sure places are counted. Probable hits (often only the same name) stand next to it and do not count as open for sure.
change-view-tile-files = affected files

change-view-col-symbol = Symbol
change-view-col-change = Change
change-view-col-visibility = Visible
change-view-col-usages = Uses
change-view-col-state = State
change-view-col-owner = Path
change-view-col-file = File
change-view-col-code = Code
change-view-col-path = File
change-view-col-from = State from

change-view-kind-removed = removed
change-view-kind-added = new
change-view-kind-moved = moved
change-view-kind-signature = Signature
change-view-kind-visibility = Visibility
change-view-kind-content = Content
change-view-kind-value = Value
change-view-kind-by-shape = By name and shape

change-view-visibility-public = public
change-view-visibility-protected = protected
change-view-visibility-internal = internal
change-view-visibility-private = private

change-view-state-open = { $count } open
change-view-state-open-split = { $certain } sure, { $probable } probable open
change-view-state-open-probable = { $count } probable open
change-view-state-cut-hint = The list of usages is cut: more places than counted here can be open.
change-view-state-adapted = adapted
change-view-state-none = no checklist

change-view-table-label = Symbols the change touches
change-view-none = The two snapshots have no difference in symbols.
change-view-same = Nothing changed: both snapshots have the same content, because no file changed between them.

change-view-detail-signature = Changed signature
change-view-detail-visibility = Changed visibility
change-view-detail-removed = Removed symbol
change-view-detail-added = New symbol
change-view-detail-content = Changed content
change-view-detail-moved = Moved symbol
change-view-detail-narrowed = The visibility got narrower.
change-view-detail-no-checklist = Only the content changed, or the symbol is new: its usages cannot break by this change, so no checklist is made.
change-view-detail-label = Usages of the selected symbol
change-view-usages-count = { $count ->
    [one] { NUMBER($count) } usage
   *[other] { NUMBER($count) } usages
}
change-view-usages-certain = { $count } sure
change-view-certainty-tip = Level 2 has not checked these places: they are found by name only and may be wrong or incomplete.
change-view-usages-probable = { $count } probable
change-view-usages-cut = { $shown } of { $total } usages are listed.
change-view-usages-all-adapted = No place is still open: every usage was adapted in the change.
change-view-filter-open = Only open · { $count }
change-view-filter-all = All · { $count }
change-view-filter-label = Which usages are listed
change-view-group-open = { $count ->
    [one] { NUMBER($count) } place open
   *[other] { NUMBER($count) } places open
}
change-view-times-title = Used { $count } times in this line, in the columns { $columns }
change-view-group-adapted = adapted
change-view-status-not-touched = not touched
change-view-status-adapted = adapted in the change
change-view-confidence-certain = sure
change-view-confidence-probable = probable
change-view-checklist-note = "Not touched" is the checklist: places that use the changed symbol but were not changed in this difference. A line that uses the symbol several times is listed once, with "×n"; the places are what is counted.
change-view-lines-note = The lines of the usages belong to the older snapshot of { $time }. If a file changed since, the place is elsewhere in the current file or no longer exists.

change-view-violations = { $count ->
    [one] { NUMBER($count) } new layer violation
   *[other] { NUMBER($count) } new layer violations
}
change-view-cycles = { $count ->
    [one] { NUMBER($count) } new layer cycle
   *[other] { NUMBER($count) } new layer cycles
}
change-view-edge = { $from } uses { $to } ({ $count } references)
change-view-critical = System critical
change-view-critical-outcome = is marked as system critical and was { $outcome }.
change-view-outcome-removed = removed
change-view-outcome-moved = moved
change-view-outcome-changed = changed
change-view-cut = The answer was cut to the configured limit; the numbers count the listed entries.

change-view-card-added = New
change-view-card-added-hint = symbols
change-view-card-changed = Changed
change-view-card-changed-hint = Signature { $signature } · Visibility { $visibility } · Content { $content }
change-view-card-changed-hint-cut = Of the { $shown } listed: Signature { $signature } · Visibility { $visibility } · Content { $content }
change-view-card-removed = Removed
change-view-card-removed-hint = check the callers
change-view-card-moved = Moved
change-view-card-moved-hint = to another file
change-view-list-label = The symbols of the difference
change-view-compare-note = Two snapshots of the same project. "Impact" shows the places that are hit.

change-view-filter-bar-label = Filter the symbols
change-view-filter-query-label = Search by path
change-view-filter-query-placeholder = Search symbol or path
change-view-filter-cause-label = Kind of change
change-view-filter-cause-all = All changes
change-view-filter-cause-added = New
change-view-filter-cause-changed = Changed
change-view-filter-cause-removed = Removed
change-view-filter-cause-moved = Moved
change-view-filter-kind-label = Kind of symbol
change-view-filter-kind-all = All kinds
change-view-filter-public = Only public
change-view-filter-in-between = Only in between
change-view-filter-in-between-off = Only with several target snapshots: choose more than one newer snapshot in the snapshot list.
change-view-filter-only-open = Only with open places
change-view-filter-reset = Reset filter
change-view-filter-reset-off = No filter is set, so there is nothing to reset.
change-view-filter-only-open-off = The comparison has no checklist, so it has no open places.
change-view-filter-count = { $shown } of { $listed }
change-view-filter-count-cut = { $shown } of { $listed } listed ({ $total } in all)
change-view-filter-empty = No symbol matches the filter.

# The view "Metrics" (ADR 0114, mock 43 a).
change-view-tab-metrics = Metrics
change-metrics-reading = Reading the metrics …
change-metrics-load-failed = The metrics could not be read.
change-metrics-card-worse = Got worse
change-metrics-card-worse-hint = objects, { $crossing } past a limit
change-metrics-card-better = Got better
change-metrics-card-better-hint = objects, { $crossing } back under a limit
change-metrics-card-same = Unchanged
change-metrics-card-same-hint = not listed
change-metrics-card-same-unknown = a list was cut
change-metrics-card-new = Not comparable
change-metrics-card-new-hint = new { $added } · removed { $removed }
change-metrics-filter-label = Metric
change-metrics-filter-all = All
change-metrics-metric-loc = Lines
change-metrics-metric-cc = Complexity
change-metrics-metric-mi = Maintainability
change-metrics-metric-ce = Coupling out
change-metrics-metric-instability = Stability
change-metrics-level-label = Level
change-metrics-level-member = Members
change-metrics-level-type = Types
change-metrics-level-module = Modules
change-metrics-list-worse = Got worse
change-metrics-list-better = Got better
change-metrics-col-object = Object
change-metrics-col-values = From → to
change-metrics-unavailable = Members have no such metric; it exists for types and modules.
change-metrics-card-new-unknown = comparison not read
change-metrics-copy-waiting = Available once the metrics are read.
change-metrics-copy-failed = The metrics could not be read, so there is nothing to copy.
change-metrics-list-label = Objects whose metrics moved
change-metrics-crossing-into = past the limit
change-metrics-crossing-out = back under the limit
change-metrics-none = No object moved by its threshold.
change-metrics-note = Compared are types, members and modules that exist in both snapshots (the same key as in the comparison). New and removed objects are in the view "Comparison". A move counts only from a threshold (settings compare.metric_*), so that a change of one line is not a decline.
change-jump-open = Show { $name } in the explorer
change-jump-gone = Not in the last snapshot, so the explorer cannot show it: { $name }
change-jump-missing = "{ $name }" is not in the last snapshot (any more), so the explorer cannot show it. Scan again.
change-jump-failed = The symbol could not be opened in the explorer.

change-view-kind-removed-hint = The symbol is not in the newer snapshot any more. A rename counts as removed plus new.
change-view-kind-added-hint = The symbol exists only in the newer snapshot.
change-view-kind-moved-hint = The symbol is in another file or folder than before.
change-view-kind-signature-hint = The signature changed: callers can break, so there is a checklist.
change-view-kind-visibility-hint = The visibility changed: callers can break, so there is a checklist.
change-view-kind-content-hint = Only the body changed; name, signature and visibility are the same. Callers cannot break by this.
change-view-kind-value-hint = Only the value of a constant changed (same type and same kind of value). Places that read it cannot break by this; its usages are a hint only.
change-view-kind-by-shape-hint = Not found by the key: name, kind and shape match exactly one removed and one new symbol. A well-founded guess, not a certainty.
change-view-state-none-hint = No checklist, because the usages cannot break by this change (only the content changed, or the symbol is new).
change-view-usages-none-hint = No number: the symbol is new, or the number is read only for the first listed symbols.
change-view-usages-info-hint = Direct usages in the older snapshot. For information only: as only the content changed they cannot break, so there is no checklist.
change-view-detail-content-hint = Only a hash of the content is stored, not the old code. So it is known that the body changed, but not what changed.
change-view-tile-open-bridged = + { $count } via bridge
change-view-state-open-bridged = { $count } open via bridge
change-view-bridge-count = Via bridge: { $count }
change-view-bridge-open = { $count } open
change-view-bridge-pill = via bridge
change-view-bridge-hint = These places are declared by a bridge rule of the project file. No scan found them in the code and they are counted apart from the sure and the probable usages.
change-view-timeline-point-hint = Shows only symbols whose target state comes from this snapshot. Click again to clear.
change-view-timeline-point-off = Not in the tab Metrics.

change-view-col-risk = Risk
change-view-risk-high = High
change-view-risk-medium = Medium
change-view-risk-routine = Routine
change-view-risk-high-hint = Look at these first: at least one hard reason holds, for example a critical symbol, a layer break or a changed interface with open usages.
change-view-risk-medium-hint = Worth a look: several soft reasons hold, for example many callers, a complex body or no test.
change-view-risk-routine-hint = No reason to look closer. Changes of content or value only stay routine unless a hard reason holds.
change-view-risk-reason-critical = Marked as critical
change-view-risk-reason-layer-break = Breaks a layer rule
change-view-risk-reason-open-usages = { $count ->
    [one] { NUMBER($count) } usage not adapted
   *[other] { NUMBER($count) } usages not adapted
}
change-view-risk-reason-many-callers = { $count ->
    [one] { NUMBER($count) } caller
   *[other] { NUMBER($count) } callers
}
change-view-risk-reason-complexity = Complex body
change-view-risk-reason-new-finding = New convention finding
change-view-risk-reason-untested = No test found
change-view-risk-reason-hotspot = Hotspot
change-view-risk-none = No reason
change-view-risk-unread = { $count ->
    [one] { NUMBER($count) } symbol has a changed interface whose usages were not read, so its level may be too low.
   *[other] { NUMBER($count) } symbols have a changed interface whose usages were not read, so their level may be too low.
}
change-view-risk-findings-unchecked = The reason “New convention finding” was not checked for this pair: the findings of the code rules were not stored for the base or the target, so a missing reason does not mean that there is no new finding.
change-view-filter-only-high = Only high
change-view-group-releases = Releases
change-view-group-snapshots = Snapshots

change-review-tab = Review
change-review-none = No review of this change yet. Give it a name and start one: every symbol and file the change touches becomes an item that you tick off.
change-review-name-label = Name of the new review
change-review-name-placeholder = Name of the review
change-review-scope-title = What should be reviewed?
change-review-scope-release = Everything since release { $name }
change-review-scope-release-note = The base is the release. Only what came after it is shown.
change-review-scope-last = Everything since my last review
change-review-scope-last-note = The base is the state of the review "{ $name }". Only what is new or changed since then is shown.
change-review-scope-own = My own choice of snapshots
change-review-scope-own-note = Uses the snapshots that are ticked in this view. The oldest one is the base.
change-review-default-name = Since { $name }
change-review-default-name-own = Review of my choice
change-review-start = Start review
change-review-choose = Review
change-review-delete = Delete review
change-review-search = Search symbol or path
change-review-filter-label = What the list shows
change-review-filter-left = Open and changed again
change-review-filter-all = All
change-review-filter-later = Put off
change-review-filter-checked = Checked
change-review-table-label = Items of the review
change-review-head-name = Symbol or file
change-review-head-state = State
change-review-tick = Check { $name }
change-review-later = Later
change-review-later-undo = Not later
change-review-later-pill = later
change-review-again-content = changed again
change-review-again-signature = signature changed again
change-review-again-both = changed again, with signature
change-review-gone = gone
change-review-card-checked = Checked
change-review-card-of = of { $total } ({ $percent } %)
change-review-card-again = Changed again
change-review-card-again-hint = Checked before, but the symbol or file changed since then. Tick it again after the look.
change-review-card-later = Put off
change-review-card-later-hint = Items you want to come back to.
change-review-head-level = Level
change-review-mode-work = Working mode
change-review-mode-overview = Overview
change-review-card-level = { $checked } of { $total }
change-review-work-queue = Queue of the review
change-review-work-why = Why it is here
change-review-work-group-high = Look at first
change-review-work-group-medium = Look at next
change-review-work-group-routine = Routine
change-review-work-group-objected = Objected, waits for the agent
change-review-work-hard = hard
change-review-work-soft = soft
change-review-work-position = { $position } of { $total }
change-review-work-unread = The usages of this symbol were not read where they matter, so its level may be too low.
change-review-work-next = Checked, next
change-review-work-keys = Enter checks and goes on, J and K walk through the queue
change-review-md-head = # Review: { $name }
change-review-md-progress = { $checked } of { $total } checked, { $later } put off, { $again } changed again.
change-review-md-open = ## Still open
change-review-md-name = `{ $name }`
change-review-md-plain = - { $name }
change-review-md-line = - { $name } · { $level } · { $reasons }
change-review-work-task = Task for the agent
change-review-task-title = Check { $name } again
change-review-task-text = Please check { $name } again. Why it is on the list: { $reasons }
change-review-work-done = Everything in this review is checked.
change-review-failed = The review could not be read.
change-review-mine-title = My reviews
change-review-mine-name = Review
change-review-mine-size = Items
change-review-mine-progress-head = Progress
change-review-mine-progress = Progress of { $name }
change-review-mine-stand = State
change-review-mine-open = open
change-review-mine-done = completed
change-review-mine-again = { $count } changed again
change-review-scope-recommended = recommended
change-review-code = Code before and after
change-review-code-reading = Reading the code
change-review-code-failed = The code could not be read. Reading it needs the right to read source.
change-review-code-not-git = The code before and after is shown for Git projects only.
change-review-code-no-commit = A scan of this review has no commit, so the old code cannot be read.
change-review-code-no-code = There is no code to show for this item in the clone.
change-review-code-cut = (cut)
change-review-code-old = Before
change-review-code-new = After
change-review-scope-change = Change scope
change-review-scope-change-title = What should this review cover?
change-review-scope-change-note = Ticks and notes stay. What the new scope adds comes in open; items that are not in it any more stay in the list without a level.
change-review-scope-change-apply = Apply scope
change-review-scope-change-cancel = Cancel
