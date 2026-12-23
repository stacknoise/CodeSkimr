# The screen "Conventions": the convention check of the console in the UI (ADR 0116).

nav-conventions = Conventions
conventions-title = Conventions
conventions-subtitle = Checks the files of the project folder against the code rules, as the code is now. No scan is needed and nothing is stored.
conventions-no-project = Pick a project first, the one whose code you want to check.
conventions-run = Check now
conventions-running = Checking
conventions-run-hint = Reads every file of the project folder and checks it against the rules of length, complexity, parameters, literals and duplicates. A large project takes about as long as the analysis of a scan.
conventions-folder = Folder: { $folder }
conventions-checked-at = Checked at { $time }
conventions-checked-at-older = Checked at { $time }, before the last scan
conventions-before-first = No result yet. "Check now" reads the files as they are now.
conventions-failed = The check could not be done.
conventions-copy = Copy as Markdown
conventions-copied = Copied
conventions-copy-failed = Could not copy
conventions-sarif = Save as SARIF
conventions-sarif-failed = Could not save
conventions-copy-none = There is nothing to copy before a check has run.
conventions-figure-files = Files checked
conventions-figure-findings = Findings
conventions-figure-unchecked = Not analysable
conventions-clean = No findings in { $count ->
    [one] { NUMBER($count) } file
   *[other] { NUMBER($count) } files
}.
conventions-col-rule = Rule
conventions-col-path = File
conventions-col-line = Line in file
conventions-col-symbol = Function
conventions-col-owner = Path
conventions-col-owner-hint = The path of the symbol the function belongs to, for example its class
conventions-col-measure = Measured
conventions-col-measure-hint = The measure and what the rule allows
conventions-col-target-owner = Target path
conventions-col-target-owner-hint = For duplicate code: the path of the function that is copied
conventions-col-target-path = Target file
conventions-col-target-line = Line in target file
conventions-open = Open
conventions-open-hint = Opens the file at this line in the editor of the settings.
conventions-compare = Compare
conventions-compare-hint = Shows both places of this finding side by side, differences marked.
conventions-compare-only-duplicates = Only possible for findings of duplicated code (CHK-102).
conventions-explorer-gone = Not in the last snapshot, so the explorer cannot show it. Scan again.
conventions-explorer-hint = Shows the function in the explorer, as the last snapshot has it.
conventions-open-unavailable = The editor of the settings is not available, so the file cannot be opened from here.
conventions-measure-lines = { $value } lines, at most { $max }
conventions-measure-complexity = Cognitive complexity { $value }, at most { $max }
conventions-measure-parameters = { $value } parameters, at most { $max }
conventions-measure-literals = { $value } literals
conventions-sites = { $count ->
    [one] 1 line
   *[other] { $count } lines
}
conventions-site-hint = Opens the file at line { $line } in the editor of the settings.
conventions-markdown-lines = Lines: { $lines }
conventions-measure-duplicate = { $percent } % like { $name } ({ $place })
conventions-measure-duplicate-of = { $percent } % like
conventions-not-checked-title = Not checked by this check, so a clean result says nothing about them:
conventions-not-checked-language = { $code }: { $language }, { $files ->
    [one] one file without a verdict
   *[other] { $files } files without a verdict
    }
conventions-unchecked-title = Files that could not be analysed:
conventions-markdown-head = Convention check of { $project }: { $findings } findings in { $files } files
conventions-markdown-severity = { $severity ->
    [warning] **warning**
    [info] **note**
   *[error] **error**
}
conventions-markdown-none = No findings.
conventions-table-label = Findings of the check
conventions-more = { $loaded } of { $shown } findings are listed.
conventions-load-more = Show more
conventions-filter-label = Filter the findings
conventions-filter-search = Search function or file …
conventions-filter-rule-label = Rule
conventions-filter-rule-all = All rules
conventions-filter-severity-label = Severity
conventions-filter-severity-all = All severities
conventions-filter-reset = Reset filter
conventions-filter-reset-off = No filter is set, so there is nothing to reset.
conventions-filter-count = { $shown } of { $listed }
conventions-filter-none = No finding matches the filter.

# The table of rules and limits under the findings (ADR 0134).
conventions-rules-title = Rules and limits
conventions-tabs-label = Parts of the screen
conventions-tab-check = Check
conventions-tab-rules = Rules and limits
conventions-rules-saved-in = Saved in the `.codeskimr.toml` of the project, for a Git project in a local file of CodeSkimr (a file in the repository is ignored).
conventions-rules-table-label = Rules of the convention check
conventions-rules-col-on = On
conventions-rules-col-rule = Rule
conventions-rules-col-meaning = What it checks
conventions-rules-col-limit = Limit
conventions-rules-switch = Rule { $code } on or off
conventions-rules-edit = Change the limit of { $code }
conventions-rules-no-limit = This rule has no limit to change.
conventions-rules-fixed = This rule follows the layers and the rules of the project. Change it on the screen Layers.
conventions-rules-loading = Reading the rules …
conventions-rules-failed = The rules could not be read.
conventions-rules-save-failed = The change could not be saved.
conventions-rules-changed = Not the default, which is { $default }.
conventions-rules-footnote = Your own rules, such as "this folder may not use that one", are the architecture rules. A single function is excused from the duplicate rule with a comment in the code (`codeskimr: allow CHK-102`, ADR 0070).
conventions-unit-lines = { $value } lines
conventions-unit-percent = { $value } %
conventions-unit-count = { $value }
conventions-rule-chk-101 = Literals are not allowed in code, only in constants and configuration (rule R-06). Folders named tools are left out.
conventions-rule-chk-102 = Two functions whose structure is at least this similar, in percent, count as a copy (rule R-01).
conventions-rule-chk-103 = A symbol must not use a layer that its own layer may not use. It comes from the layers and the architecture rules.
conventions-rule-chk-104 = A function may have at most this many code lines (rule R-02).
conventions-rule-chk-105 = The cognitive complexity of a function, which counts branches, loops and nesting, may be at most this high (rule R-02).
conventions-rule-chk-106 = A function may have at most this many parameters, the receiver not counted (rule R-02).
conventions-rule-chk-106-constructor = A constructor may have at most this many parameters, the receiver not counted. Without an own limit it follows the limit for functions (ADR 0159).
conventions-rule-name-constructor = { $code } (constructors)
conventions-dialog-title = { $rule }: limit
conventions-dialog-limit = Limit
conventions-dialog-range = The limit must be a whole number from 1 to { $max }.
conventions-dialog-default = Default { $default }
conventions-dialog-reset = Back to the default
conventions-dialog-checking = Checking the files with this limit …
conventions-dialog-more = With { $value } the check finds { $then } instead of { $now } ({ $diff } more).
conventions-dialog-less = With { $value } the check finds { $then } instead of { $now } ({ $diff } fewer).
conventions-dialog-same = With { $value } the check finds { $then }, the same as now.
conventions-dialog-preview-failed = The preview could not be made.
conventions-dialog-promise = Only the table `[conventions]` of the file is written; the rest stays.
conventions-dialog-cancel = Cancel
conventions-dialog-save = Save
conventions-dialog-saving = Saving
conventions-rules-edit-literals = Change the allowed numbers and texts of { $code }
conventions-rules-allowed = { $count } allowed
conventions-literals-title = { $rule }: allowed numbers and texts
conventions-literals-numbers = Allowed numbers
conventions-literals-numbers-hint = One number per line, written as in the code (2, -1, 0.5). The list replaces the standard: remove 0 or 1 and they are reported. An entry with a minus applies only to the number with a minus sign before it.
conventions-literals-numbers-bad = These are no numbers: { $entries }.
conventions-literals-strings = Allowed texts
conventions-literals-strings-hint = One text per line, without quotes (/ or utf-8). The empty text is written as two quotes ("") in the list; remove it and it is reported. Other exceptions of the language packs, such as describing texts, stay.

conventions-figure-known = Known (baseline)
conventions-baseline-known = { $count ->
    [one] 1 known finding is hidden by the baseline.
   *[other] { $count } known findings are hidden by the baseline.
} New is only what the change adds.
conventions-baseline-none = The project has no baseline yet. Updating it remembers today's findings as known, so the check reports only what a change adds.
conventions-baseline-show-known = Show known
conventions-baseline-update = Update baseline
conventions-baseline-update-hint = Writes the findings of a check of the whole project into .codeskimr-conventions-baseline.toml.
conventions-baseline-chip = known
conventions-baseline-title = Update baseline
conventions-baseline-explain = The file .codeskimr-conventions-baseline.toml is written anew from a check of the whole project, the way `codeskimr check --update-baseline` does it.
conventions-baseline-added = { $count ->
    [one] + 1 new finding comes in
   *[other] + { $count } new findings come in
}
conventions-baseline-dropped = { $count ->
    [one] − 1 entry drops out (fixed)
   *[other] − { $count } entries drop out (fixed)
}
conventions-baseline-stays = { $count ->
    [one] 1 entry stays
   *[other] { $count } entries stay
}
conventions-baseline-warn = The new findings count as known afterwards. Look at them first if they are not part of your change.
conventions-baseline-cancel = Cancel
conventions-baseline-look = Look at the new findings
conventions-baseline-write = Write baseline
conventions-baseline-writing = Writing
conventions-baseline-failed = The baseline could not be written.

# The severity of a rule (ADR 0161, mock 71 variant A).
conventions-rules-col-severity = Severity
conventions-rules-severity = Severity of rule { $code }
conventions-severity-error = Error
conventions-severity-warning = Warning
conventions-severity-info = Note
conventions-figure-errors = Errors
conventions-figure-warnings = Warnings
conventions-figure-notes = Notes

conventions-entries-open = View entries
conventions-entries-open-hint = Shows the entries of the baseline and lets you remove single ones.
conventions-entries-title = View and edit the baseline
conventions-entries-intro = Nothing is written until you press “Save”.
conventions-entries-tab-conventions = Conventions
conventions-entries-tab-rules = Rules
conventions-entries-col-state = State
conventions-entries-col-note = Note
conventions-entries-state-label = State
conventions-entries-state-all = all
conventions-entries-state-open = Finding still there
conventions-entries-state-done = done
conventions-entries-state-removed = will be removed
conventions-entries-search = Search symbol, file or note
conventions-entries-remove = Remove entry
conventions-entries-undo = Undo
conventions-entries-mark-done = Mark for deletion ({ $count })
conventions-entries-mark-done-none = No entry is done.
conventions-entries-mark-done-hint = Marks every done entry for deletion.
conventions-entries-note-hint = Double click to edit the note.
conventions-entries-note-placeholder = Reason, for example an issue number
conventions-entries-note-label = Note on { $symbol }
conventions-entries-pending = { $count ->
    [one] 1 entry will be removed: its finding is reported as new again.
   *[other] { $count } entries will be removed: their findings are reported as new again.
}
conventions-entries-notes-changed = { $count ->
    [one] 1 note changed.
   *[other] { $count } notes changed.
}
conventions-entries-nothing = Nothing changed.
conventions-entries-empty = The baseline has no entries.
conventions-entries-loading = Loading the entries …
conventions-entries-failed = The entries of the baseline could not be loaded.
conventions-entries-save = Save
conventions-entries-saving = Writing
conventions-entries-save-failed = The baseline could not be changed.
conventions-entries-table-label = Entries of the baseline
conventions-entries-note-public = Notes are written to the file in the project folder and so end up in the repository, a public one too. Do not write secrets into them.
conventions-entries-col-from = From
conventions-entries-col-to = To
conventions-entries-held-table-label = Held violations of the rules
conventions-entries-held-empty = The baseline of the rules has no entries.
conventions-entries-held-search = Search rule, from or to
conventions-entries-needs-check = The conventions have not been checked yet. Open the page “Conventions” and run the check, so that this list can show which entries are done.
