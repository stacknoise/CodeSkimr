# Scan and performance screen.

scan-title = Scan and performance
scan-state-running = Scan running
scan-state-done = Scan finished
scan-state-level1-done = Stage 1 finished · stage 2 running
scan-state-cancelled = Scan cancelled
scan-mode-full = full
scan-mode-first = full (first scan)
scan-mode-incremental = incremental
scan-progress = { $done } of { $total } files · about { $remaining } s left
scan-metric-files-per-second = Files/s
scan-metric-lines-per-second = Lines/s
scan-action-cancel = Cancel
scan-action-cancelling = Cancelling
scan-cancel-failed = The scan could not be stopped.
scan-cancel-key = Esc
scan-metric-cores = Cores active
scan-metric-memory = Memory
scan-progress-label = Progress of the scan
scan-pipeline = Pipeline
scan-progress-step = Step { $number } of { $of }: { $name }
scan-parse-languages = Share of the parse time per language (last full scan)
scan-parse-share-note = The time per language is compute time added up over all cores. It is therefore larger than the duration of the "Parse" step. The share in percent is what counts.
scan-column-language = Language
scan-column-tier = Tier
scan-column-files = Files
scan-column-symbols = Symbols
scan-budgets-title = Performance targets
scan-budgets-hint = Measured on every build; “—” means not measured yet in this session
scan-recent-title = Recent scans
scan-hint-unchanged = Unchanged files are detected by hash and skipped.
scan-hint-responsive = Scan running · the interface stays usable
scan-hint-incremental-results = Results appear step by step

nav-scan = Scans and performance
scan-state-failed = Scan failed
scan-state-idle = No scan running
scan-idle-hint = Start a scan on the projects screen; its progress shows up here.
scan-state-starting = Scan starting
scan-starting-hint = The scan is running. The progress shows up with the next report of the server.
scan-stage-unmeasured = Running; the progress of this step cannot be measured
scan-no-project = Add a project first, then its scans are listed here.
scan-files-done = { $done } of { $total } files
scan-pending = waiting
scan-joined-late = Joined in the middle of the scan: counts and times of the earlier steps are missing here
scan-column-lines = Lines
scan-unavailable = —
scan-stage-fetch = Fetch source
scan-stage-fetch-detail = Make the source available locally
scan-stage-discover = Find files
scan-stage-discover-detail = Respect .gitignore, detect languages, hash contents
scan-stage-analyze = Parse
scan-stage-analyze-detail = Tree-sitter, in parallel
scan-stage-resolve = Resolve dependencies
scan-stage-resolve-detail = Imports, name resolution, layers
scan-stage-measure = Metrics
scan-stage-measure-detail = Lines, complexity, maintainability
scan-stage-persist = Save
scan-stage-persist-detail = SQLite, search index
scan-step-line = { $step } · { $number } / { $of } · { $time } so far
scan-steps-title = Time per step of saving
scan-steps-total = Total
scan-step-header = Create the scan
scan-step-prune-before-load = Remove old scans first
scan-step-facts = Save files and symbols
scan-step-references = Save references
scan-step-reference-indexes = Build reference indexes
scan-step-fingerprints = Save similarity features
scan-step-details = Save rules, warnings and parse times
scan-step-integrity = Check the result
scan-step-read-models = Compute overviews and totals
scan-step-prune = Hide surplus old scans
scan-step-commit = Finish
scan-budget-cold-start = Program start
scan-budget-search-keystroke = Search (keystroke)
scan-budget-explorer-switch = Switch type
scan-budget-usages-query = Usages query
scan-budget-graph-layout = Graph layout
scan-budget-full-scan = Scan 100k lines
scan-budget-incremental = Incremental
scan-budget-target = Target < { $ms } ms
scan-budget-measured = { $ms } ms
scan-recent-line = { $name } · { $mode }
scan-recent-result = { $files ->
    [one] { NUMBER($files) } file
   *[other] { NUMBER($files) } files
} · { $when }
scan-memory-value = { $mb } MB
scan-stage-counts = { $text } · { $done } / { $total }
scan-stage-time = { $seconds } s
scan-tier-full = full
scan-tier-basic = basic
scan-left-out-title = Files left out
scan-left-out-hint = These files could not be analysed. The rest of the project was scanned.
scan-left-out-missing = missing in the result
scan-left-out-kept = shown as the previous snapshot saw it
scan-left-out-more = { $count ->
    [one] and one more file
   *[other] and { $count } more files
}
scan-left-out-unnamed = { $count ->
    [one] One file was left out. Its name shows after the next scan.
   *[other] { $count } files were left out. Their names show after the next scan.
}
scan-syntax-title = Files with syntax errors
scan-syntax-hint = The parser read these files with syntax errors. Symbols and usages after the error may be missing. The rest of the project is scanned completely.
scan-syntax-column-path = File
scan-syntax-column-language = Language
scan-syntax-column-lines = Lines
scan-syntax-column-symbol = First symbol
scan-syntax-column-line = Line
scan-syntax-column-problem = Problem
scan-syntax-column-code = Code
scan-syntax-problem-missing = Expected `{ $detail }`
scan-syntax-problem-unexpected = Unexpected `{ $detail }`
scan-syntax-problem-unknown = Place not stored. A new scan of the file shows it.
scan-syntax-more = +{ $count }
scan-syntax-less = Fewer
scan-syntax-more-hint = Shows or hides the other problems of this file that the scan kept.
scan-syntax-no-symbol = The parser found no symbol in this file, so the explorer has nothing to show.
scan-syntax-failed = The list of files with syntax errors could not be read.
scan-files-unchanged = No file changed · { $checked } checked

scan-history-column-time = Time
scan-history-column-mode = Kind
scan-history-column-duration = Duration
scan-history-column-files = Files
scan-history-column-version = Version
scan-history-version-other = Made by another version than the running program ({ $version }); its results can differ.
scan-history-column-changed = Files changed
scan-history-current = current
scan-history-empty = No scan yet.
scan-history-compare = Compare with current
scan-history-compare-title = Compare this snapshot with the current one in the view Change
scan-history-compare-current = This is the current snapshot; there is nothing newer to compare it with.
scan-history-steps-show = Show the steps of saving
scan-history-steps-hide = Hide the steps of saving
scan-history-steps-none = No steps are stored for this scan (for example an incremental scan, or a scan from an older version).
scan-history-failed = The last scans could not be read.
scan-new = New scan
scan-settings = Settings
scan-settings-title = Settings for the snapshots of this project
scan-settings-close = Close
scan-unsaved-scope = The scope of this project has unsaved changes. Save and scan?
scan-unsaved-save = Save and scan
scan-unsaved-skip = Scan without the changes
scan-unsaved-cancel = Cancel
scan-new-incremental = Incremental
scan-new-incremental-hint = Reads only the changed files. Stage 2 runs where it is allowed.
scan-recent-count = { $count ->
    [one] { NUMBER($count) } scan
   *[other] { NUMBER($count) } scans
}
scan-recent-column-result = Result
scan-recent-column-version = Version
scan-recent-column-origin = Started by
scan-recent-result-new = New snapshot { $snapshot }
scan-recent-result-confirmed = Confirmed snapshot { $snapshot }
scan-snapshots-title = Stored snapshots
scan-snapshots-count = { $count ->
    [one] { NUMBER($count) } snapshot
   *[other] { NUMBER($count) } snapshots
}
scan-snapshots-empty = No snapshot yet.
scan-snapshots-failed = The stored snapshots could not be read.
scan-snapshots-column-branch = Branch
scan-snapshots-column-commit = Commit
scan-snapshots-column-tag = Tag
scan-snapshots-column-scans = Scans
scan-snapshots-column-lines = Lines
scan-snapshots-pick = Select snapshot { $snapshot }
scan-since-label = Change since
scan-since-kind = What the base names
scan-since-kind-tag = Tag
scan-since-kind-commit = Commit
scan-since-kind-branch = Branch
scan-since-value = Name of the base
scan-since-show = Show change
scan-since-hint = Compares the base with the current snapshot in the view Change. The base must have been scanned; otherwise scan that state first.
scan-since-current = This state is the current snapshot, so nothing changed since.
scan-since-failed = The base could not be looked up.
scan-snapshots-compare-selected = Compare selected
scan-snapshots-compare-selected-hint = Compare the selected snapshots in the view Change: the oldest is the base, the newer ones form the target.
scan-snapshots-compare-pick-two = Tick at least two snapshots to compare them. The oldest is the base, all newer ones form the target.
scan-snapshots-delete = Delete selected
scan-snapshots-delete-hint = Delete the selected snapshots for good. The newest snapshot stays.
scan-snapshots-delete-pick = Tick the snapshots to delete.
scan-snapshots-delete-newest = The newest snapshot cannot be deleted. Remove its tick.
scan-snapshots-delete-ask-title = Delete snapshots
scan-snapshots-delete-ask = { $count ->
    [one] One snapshot is deleted for good.
   *[other] { $count } snapshots are deleted for good.
  } The file gets smaller only through "Shrink file".
scan-snapshots-delete-confirm = Delete for good
scan-snapshots-delete-cancel = Cancel
scan-snapshots-delete-failed = The snapshots could not be deleted.
scan-snapshots-created-by = Created by the scan of { $when }
scan-snapshots-confirmed = { $count ->
    [one] Confirmed by { NUMBER($count) } scan, the last one on { $when }
   *[other] Confirmed by { NUMBER($count) } scans, the last one on { $when }
}
scan-snapshots-not-confirmed = No scan has confirmed it since.
scan-snapshots-languages = Languages of the snapshot
scan-snapshots-version = Made by version

# Scans of other programs (ADR 0120): a scan in a console, in watch mode or by an agent.
scan-state-running-in = Scan running · { $origin }
scan-origin-browser = in the browser
scan-origin-terminal = in the console
scan-origin-watch = watch mode of the console
scan-origin-mcp = by an agent (MCP)
scan-external-reason = A scan of this project runs { $origin }. Start another one when it has ended.
scan-external-cancel-hint = This scan runs { $origin } and cannot be stopped from here. End it there.
scan-external-unmeasured = measured in the other program
scan-jobs-title = Scans of other programs
scan-jobs-count = { $count ->
    [one] { NUMBER($count) } scan
   *[other] { NUMBER($count) } scans
}
scan-jobs-hint = Console, watch mode or agent in the last 24 hours
scan-jobs-note = Scans that ran lately in a console or through an agent, kept for 24 hours. A scan without a sign of life for 10 seconds counts as ended.
scan-jobs-table-label = Scans of other programs
scan-jobs-empty = No scan of another program lately.
scan-jobs-column-started = Started
scan-jobs-column-origin = Started by
scan-jobs-column-mode = Kind
scan-jobs-column-status = State
scan-jobs-column-progress = Progress
scan-jobs-column-duration = Duration
scan-jobs-status-running = running
scan-jobs-status-finished = finished
scan-jobs-status-failed = failed
scan-jobs-status-cancelled = cancelled
scan-jobs-status-lost = ended without a sign of life
scan-jobs-status-lost-level2 = ended without a sign of life, level 1 saved, level 2 missing
scan-jobs-status-skipped = skipped
scan-jobs-progress = { $stage }: { $done } of { $total }
scan-jobs-progress-unknown = { $stage }
scan-syntax-running = A scan is running. The list belongs to the scan before and can be opened when the scan is done.
scan-syntax-none = The newest snapshot read no file with syntax errors.
scan-syntax-editor = Open
scan-syntax-editor-hint = Opens the file in the editor of the settings, at the line of the first problem.
scan-syntax-editor-unavailable = Needs the editor of the settings and a project from a folder on this machine.
scan-syntax-notice = { $count ->
    [one] One file was read with syntax errors.
   *[other] { $count } files were read with syntax errors.
}
scan-syntax-notice-link = Show the files
scan-syntax-hide-tests = Hide files in test folders ({ $count })
scan-syntax-hide-tests-hint = Files in folders such as tests are often broken on purpose, for example as fixtures of a parser test.
scan-syntax-only-tests = All files with syntax errors lie in test folders and are hidden.
scan-busy-reason = Not possible while a scan is running.
scan-busy-stats = Not possible while a scan is running. The statistics load when it has ended.
scan-retention-title = Last scans and snapshots
scan-retention-note = Snapshots are never deleted by a number: you delete the ones you no longer need in the list of snapshots. The tab warns when the file of the project is larger than { $limit }.
scan-retention-save = Save
scan-retention-default = Use the default
scan-size-warning = The file of this project is { $size } and larger than the warning limit of { $limit }. Delete snapshots you no longer need in the list below, then use "Shrink file" in the storage usage of the database.
scan-retention-shrink-hint = Deleting snapshots does not make the file smaller by itself: the room is used again by the next scans. "Shrink file" in the storage usage of the database gives it back.
scan-recent-label = Keep this many last scans in the list
scan-recent-source-own = Last scans: number of this project
scan-recent-source-default = Last scans: default of the configuration ({ $count })
scan-recent-hint = The list never shows more scans than set, also when a scan changed something; snapshots are not touched. Up to { $max } can be set.
scan-retention-failed = The number could not be read or saved.
scan-retention-invalid = Enter a number from 1 to { $max }.
scan-retention-saved-already = This number is already saved.
scan-retention-default-already = The project already uses the default.
scan-ambiguous-notice = { $count ->
    [one] At one place the name cannot be narrowed down to one target.
   *[other] At { $count } places the name cannot be narrowed down to one target.
}
scan-ambiguous-link = Show the places
scan-ambiguous-title = Ambiguous places
scan-ambiguous-close = Close
scan-ambiguous-hint = More than one symbol fits at these places. Level 1 stored them as probable (RES-301). Level 2 did not narrow them down. Common reasons: level 2 did not check the language (its tool is missing), the file belongs to no configuration of the indexer, the value at the place has no known type so the indexer names no target, the code is for another operating system, or the place is in a test or an example on purpose.
scan-ambiguous-loading = Reading the places.
scan-ambiguous-failed = The places could not be read.
scan-ambiguous-empty = The newest snapshot has no ambiguous places.
scan-ambiguous-cut = Showing { $shown } of { $total } places, real code first, then tests and examples, each in the order of the files.
scan-ambiguous-split = In code: { $code }. In tests and examples: { $examples }, which are often ambiguous on purpose. The code comes first.
scan-ambiguous-column-path = File
scan-ambiguous-column-line = Line
scan-ambiguous-column-symbol = Symbol
scan-ambiguous-column-candidates = Possible targets

release-title = Releases
release-count = { $count ->
    [one] { NUMBER($count) } release
   *[other] { NUMBER($count) } releases
}
release-hint = They stay until you delete them by hand.
release-failed = The releases could not be read.
release-column-name = Name
release-column-created = Created
release-column-origin = Origin
release-column-scope = Scope
release-origin-tag = Tag { $tag } · { $commit }
release-origin-no-tag = { $commit } · without Git tag
release-scope-files = { $count ->
    [one] { NUMBER($count) } file
   *[other] { NUMBER($count) } files
}
release-scope-symbols = { $count ->
    [one] { NUMBER($count) } symbol
   *[other] { NUMBER($count) } symbols
}
release-flag = Release
release-compare = Compare
release-compare-title = Compare this release with the release before it in the view Change
release-compare-first = There is no earlier release to compare it with.
release-clear = Take name off
release-clear-title = The release becomes an ordinary snapshot again. Nothing is deleted.
release-clear-failed = The name could not be taken off.
release-delete = Delete
release-delete-title = Delete this release and its snapshot for good
release-delete-heading = Delete release { $name }
release-delete-newest = This is the newest snapshot of the project, which cannot be deleted. Use "Take name off" to make it an ordinary snapshot.
release-delete-body = This deletes the release and its snapshot for good. Type the name of the release to confirm.
release-delete-label = Name of the release
release-delete-confirm = Delete
release-delete-cancel = Cancel
release-delete-failed = The release could not be deleted.
release-create = Create release scan
release-create-title = Keep the whole state of the project under a name
release-dialog-title = Create release scan
release-mode-scan = Scan anew and completely
release-mode-scan-hint = Recommended. Reads the whole current state again (stages 1 and 2), independent of earlier scans. It takes about as long as a full scan.
release-mode-adopt = Adopt an existing snapshot
release-mode-adopt-hint = Done at once, nothing is read again. Only useful if this snapshot was a full scan or the state is right.
release-snapshot-label = Snapshot to adopt
release-snapshot-none = No snapshot can be adopted.
release-incremental-warning = This snapshot came from an incremental scan. It can differ from a full scan.
release-name-label = Name
release-name-rule = The name must be unique in the project.
release-note-label = Note (optional)
release-suggest = Suggestion from Git:
release-submit = Create release
release-cancel = Cancel
release-scanning = The scan is running. The release is created when it is done.
release-scan-cancel = Cancel scan
release-scan-failed = The scan did not finish, so no release was created.
release-create-failed = The release could not be created.
release-make = Make release
release-make-title = Give this snapshot a name and keep it as a release

scan-base-missing = The state of { $name } was never scanned.
scan-base-offer = CodeSkimr reads it in a work folder of its own, without changing the project folder or the clone. The scan takes about as long as a first full scan. The comparison then appears here by itself.
scan-base-commit-note = The start of a hash is found only if the clone of the project already has the commit: CodeSkimr cannot ask the remote for a commit by the start of its hash. For a commit that the clone lacks, give the whole hash, a tag or a branch.
scan-base-storage = A base scan appears only in the comparison and in the list of scans, marked "Base". At most three are kept.
scan-base-scan = Scan the base first
scan-base-scan-hint = Scans the state of { $name } in a work folder and then shows the change.
scan-base-other = Choose another state
scan-base-running = Base { $name } is being scanned ...
scan-base-stop = Stop
scan-base-done = Base { $name } scanned, comparison ready.
scan-base-done-note = The current program and the current project file read it, not the file of the old state. The scan is in the list of scans, marked "Base".
scan-base-failed = The base could not be scanned.
scan-base-delete-failed = The base scans could not be deleted.
scan-base-progress = Progress of the base scan
scan-snapshots-base-mark = Base
scan-snapshots-delete-base = Delete base scans
scan-snapshots-delete-base-hint = Removes all base scans of the project. Scans of the history stay.
scan-snapshots-delete-base-failed = The base scans could not be deleted.
scan-base-storage-title = What is stored
scan-base-done-commit = Read was commit { $commit }.
