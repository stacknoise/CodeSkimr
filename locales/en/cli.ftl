# Command line interface.

cli-error-line = error[{ $code }]: { $message }
cli-scan-started = Scanning { $path } …
cli-scan-finished = Scanned { $files } files in { $seconds } s.
cli-scan-tool-missing = Tool missing for { $languages }: { $tool } – { $purpose } { $install }
cli-scan-tool-not-runnable = Tool found but it does not start, needed for { $languages }: { $tool } – { $found } { $purpose } { $install }
cli-scan-tool-not-runnable-silent = Tool found but it does not start, needed for { $languages }: { $tool } (it printed no error) – { $purpose } { $install }
cli-scan-tool-too-old = Tool too old for { $languages }: { $tool } { $found } is installed, { $required } is required – { $purpose } { $install }
cli-scan-tool-too-new = Tool too new for { $languages }: { $tool } { $found } is installed, which is more than the project allows (it names { $required }). If no installed SDK fits that, the tool stops in the project folder with "A compatible SDK was not found" and stage 2 fails (RES-601) – { $purpose } { $install }
cli-scan-tool-not-tested = Tool version not checked for { $languages }: { $tool } { $found } is installed, the program was checked with { $required }. It is used as it is; a different version can give different results – { $purpose } { $install }
cli-scan-tool-unknown = Tool version not readable for { $languages }: { $tool } (required: { $required }) – { $purpose } { $install }
cli-unknown-command = Unknown command: { $command }
cli-help-hint = Run with --help to see all commands.
cli-codes-not-found = No error code with the id { $id } exists.
cli-scan-details = { $symbols } symbols, { $references } references, snapshot { $snapshot }.
cli-scan-stage = { $stage } { $seconds } s
cli-scan-stages = Steps: { $stages }.
cli-about = CodeSkimr turns code repositories into navigable documentation.
cli-cmd-scan = Scan a folder or a Git URL and print a summary
cli-cmd-mcp = Serve the MCP protocol over standard input and output
cli-cmd-serve = Start the local server without opening a browser
cli-serve-listening = Listening on { $url }. Stop with Ctrl+C.
cli-start-keep-open = Keep this window open as long as you use CodeSkimr.
cli-start-tray = CodeSkimr runs in the system tray now. The browser opens in a moment; the first start can take longer. Open the menu of the tray icon to show the browser or the log, or to quit. Log: { $log }
cli-arg-autostart = As at the start with the login: run in the tray without opening the browser
cli-arg-console = Stay in this console window instead of running in the system tray
cli-tray-open = Open CodeSkimr
cli-tray-log = Show log
cli-tray-quit = Quit CodeSkimr
cli-tray-tooltip = CodeSkimr
cli-arg-source = Folder or Git URL to scan
cli-arg-branch = Branch of a Git source (default: main)
cli-arg-json = Print the summary as JSON
cli-arg-tools = Which tools to offer: core (the twelve most used) or all (default)
cli-arg-project = Folder of the scanned project (default: the current folder)
cli-arg-data-dir = Folder for the database and the Git cache
cli-arg-config = User configuration file
cli-arg-set = Override a setting for this run, for example metrics.cyclomatic_good_max=4
cli-arg-languages = Folder with the language packs
cli-credentials-hint = Secrets in a Git URL (user info, query or fragment) are not accepted: they would be stored and printed. Store a login with `codeskimr credential` instead, or use an SSH key.
cli-arg-watch = Keep running after the scan and scan again when files change
cli-watch-started = Watching for changes. Press Ctrl+C to stop.
cli-watch-updated = { $changed } changed files scanned again in { $millis } ms.
cli-cmd-check = Check files against the code rules (length, duplicates, cognitive complexity, parameters, literals) and exit with 1 if there are findings
cli-arg-paths = Files or folders to check, relative to the current folder (default: everything)
cli-arg-update-baseline = Write every finding as the new baseline of known findings (.codeskimr-conventions-baseline.toml) instead of reporting them; checks the whole project
cli-arg-check-format = Print the report as text, json, markdown or sarif
cli-arg-check-markdown = Print the report as Markdown for a comment; the same as --format markdown
cli-arg-strict = Count warnings as errors for the exit code (rules with a severity of warning, ADR 0161)
cli-arg-include-known = Also list the findings that the baseline of the project knows
cli-check-finding = { $path }:{ $line }: { $severity ->
    [warning] warning { $code }
    [info] note { $code }
   *[error] { $code }
} { $message }
cli-check-too-complex = { $name } has the cognitive complexity { $value }, at most { $limit } is allowed.
cli-check-too-many-parameters = { $name } has { $value } parameters, at most { $limit } are allowed.
cli-check-literals = { $name } contains { $count ->
    [one] one literal
   *[other] { $count } literals
}; values belong in constants, configuration or message files.
cli-check-layer = { $name } in layer { $from_layer } uses layer { $to_layer } ({ $count ->
    [one] one reference
   *[other] { $count } references
}), which it may not.
cli-check-sites = Lines: { $lines }
cli-check-too-long = { $name } has { $lines } code lines, at most { $limit } are allowed.
cli-check-duplicate = { $name } copies { $original } ({ $path }:{ $line }), { $percent } % similar.
cli-check-unchecked = Skipped { $path }: { $code } { $message }
cli-check-summary = { $files ->
    [one] 1 file
   *[other] { $files } files
} checked, { $findings ->
    [one] 1 finding
   *[other] { $findings } findings
}.
cli-check-known = { $count ->
    [one] 1 known finding is hidden by the baseline.
   *[other] { $count } known findings are hidden by the baseline.
}
cli-check-known-heading = Known findings (baseline):
cli-check-baseline-written = Baseline written: { $count ->
    [one] 1 finding
   *[other] { $count } findings
} in .codeskimr-conventions-baseline.toml.
cli-check-not-checked = Not checked yet: { $codes }.
cli-check-not-checked-languages = In brackets: the languages whose pack does not report the rule, with the number of their unjudged files.
cli-check-layers-hint = The layer rule { $code } is not judged by check; run `codeskimr rules` for it.
cli-check-unmatched = No file matches { $path }. Check the path.
cli-cmd-open = Open CodeSkimr in the browser (the local server must be running)
cli-arg-no-browser = Do not start a browser; only create the launch file and print its path
cli-arg-print-url = With --no-browser: print the address with a one-time code (no launch file); the code is then in your terminal or log
cli-open-url-warning = Anyone who reads this address within { $seconds } s can sign in once. Keep it out of logs and shared screens.
cli-open-ready = Launch file: { $path } (valid for { $seconds } s, works once)
cli-cmd-export = Export a scanned project as one self-contained HTML file (without source code)
cli-arg-export-project = Id of the project, or the folder or Git URL it was scanned from
cli-arg-html = File that the HTML export is written to
cli-export-written = Export written to { $path } ({ $symbols } symbols, { $kilobytes } KiB). The source code is not included.
cli-cmd-credential = Store, replace or remove the credentials that log in to private Git repositories
cli-cmd-credential-set = Store a credential; the secret is read from the terminal (hidden) or from standard input
cli-cmd-credential-delete = Remove a stored credential
cli-cmd-credential-login = Sign in to GitHub or GitLab in the browser (OAuth device flow) and store the token
cli-arg-id = Name of the credential, for example work-github
cli-arg-user = User name that goes with the secret
cli-arg-provider = The platform to sign in to
cli-arg-client-id = Id of the OAuth application that is registered at the platform
cli-arg-host = Address of a self-managed installation, for example https://git.example.com
cli-arg-scan-base = Scan this tag, branch or commit of the clone as the base of a comparison, apart from the history
cli-arg-scan-name = Display name of the project; also renames a project that is registered already
cli-arg-scan-credential = Name of a stored credential that logs in to the Git source (see the credential command)
cli-credential-stored = Credential { $id } stored.
cli-credential-deleted = Credential { $id } removed.
cli-secret-prompt = Secret (not shown):
cli-credential-device-prompt = Open { $uri } and enter the code { $user_code }. Waiting for your approval …
cli-credential-unusable-hint = A credential only applies to a Git source, not to a folder, and its name must not be empty.
cli-scan-level2-checked = Level 2: { $language } checked ({ $files } files)
cli-scan-level2-partial = Level 2: { $language } checked ({ $files } files, { $stale } changed since the scan and stay at level 1)
cli-scan-level2-skipped = Level 2: { $language } skipped ({ $reason })
cli-scan-level2-failed-workspaces =
    Level 2: { $language } { $count ->
        [one] 1 workspace did not run through and stays
       *[other] { $count } workspaces did not run through and stay
    } at level 1
cli-scan-level2-build-folders = Level 2: the build tool of { $language } writes into these folders of the project: { $names }
cli-scan-level2-outside-scan = Level 2: { $language } uses of code in folders the scan skips, not counted: { $count }
cli-level2-reason-not-permitted = this caller may not start indexers
cli-level2-reason-not-confirmed = not enabled and confirmed for this project
cli-level2-reason-unavailable = indexer or toolchain missing or too old
cli-level2-reason-no-project-file = the project folder lacks the project file the indexer needs (such as Cargo.toml or a .sln)
cli-level2-reason-stale = every file changed since the scan
cli-level2-reason-too-little-material = too few uses of project symbols for a verdict (RES-305)
cli-level2-reason-cancelled = scan cancelled
cli-level2-reason-failed = failed, { $code }: { $message }
cli-cmd-level2 = Allow or forbid level 2 (indexers) for a project
cli-cmd-level2-confirm = Allow the indexers to run for a project (asks you first)
cli-cmd-level2-revoke = Forbid the indexers for a project
cli-arg-level2-project = Id of the project, or the folder or Git URL it was scanned from
cli-arg-level2-from-ui = Set by the page in the browser: the window was opened for it
cli-level2-from-ui-notice = This window was opened by the CodeSkimr page in your browser. If you did not click it, close it.
cli-level2-from-ui-wait = Press Enter to close this window.
cli-level2-warning = Level 2 starts the build tools of this project (the compiler, the package manager and the indexer of the language) on this computer. They run the project's own code and scripts with your rights: they can read and change files of your user account and use the network. The indexers are not sandboxed. The confirmation is bound to the source, the location and the branch of the project, not to a commit: whatever the branch contains later is run under it. A change of the source ends the confirmation, also if it is changed back later. Only confirm for code you trust.
cli-level2-target = Project: { $project }
    Location: { $place }
cli-level2-target-branch = Branch: { $branch }
cli-level2-prompt = Type the name of the project ("{ $project }") to allow level 2 for it, anything else cancels:
cli-level2-confirmed = Level 2 is allowed for project { $project }. It runs with the next scan on the command line.
cli-level2-declined = Nothing changed: level 2 stays off for project { $project }.
cli-level2-revoked = Level 2 is forbidden again for project { $project }.
cli-cmd-level2-container = Choose the container engine for a project: docker, podman, or none to forget the choice
cli-cmd-level2-container-root = Release, or with --withdraw take back, a daemon that runs as root for the containers of a project (asks you first)
cli-arg-level2-engine = The engine that runs the containers of the project: docker, podman or none
cli-arg-level2-withdraw = Take the release back instead of giving it
cli-level2-container-chosen = Project { $project } runs level 2 in containers of { $engine }. The daemon must run on this computer; a daemon that runs as root also needs the release of "codeskimr level2 container-root".
cli-level2-container-forgotten = The container choice of project { $project } is gone. Level 2 does not run in a container for it.
cli-level2-root-warning = A daemon that runs as root (the usual Docker Engine) gives whoever breaks out of the container the rights of root on this computer. CodeSkimr runs the build tools of the project in the container with fewer rights, no network and no mount of your files, but a flaw in the container software or in an indexer would then end as root. The release is bound to this project, to the engine you chose for it and to its source; taking level 2 back or choosing another engine ends it. Release only for a project you trust.
cli-level2-root-prompt = Type the name of the project ("{ $project }") to release a root daemon for its containers, anything else cancels:
cli-level2-root-released = A daemon that runs as root may now run the containers of project { $project }.
cli-level2-root-declined = Nothing changed: a root daemon stays refused for project { $project }.
cli-level2-root-withdrawn = A daemon that runs as root is refused again for project { $project }.
cli-scan-warning-ambiguous-share = These places are { $whole }.{ $tenth } % of all places that refer to a symbol.
cli-scan-warning-ambiguous-detail = These places are { $whole }.{ $tenth } % of all places that refer to a symbol. Most often: { $names }.
cli-scan-warning-ambiguous-reference = Warning RES-301: { $count } places match several symbols and are stored as probable.
cli-scan-warning-other = Warning { $code }: { $count } times.
cli-scan-warning-files-left-out = { $count ->
    [one] Warning { $code }: one file could not be analysed and was left out.
   *[other] Warning { $code }: { $count } files could not be analysed and were left out.
}
cli-scan-warning-syntax-errors = { $count ->
    [one] Warning PRS-103: the parser read one file with syntax errors. Symbols and usages after the error may be missing.
   *[other] Warning PRS-103: the parser read { $count } files with syntax errors. Symbols and usages after the error may be missing.
}
cli-scan-warning-legacy-text = { $count ->
    [one] Warning PRS-105: one file is neither UTF-8 nor UTF-16 and was read as Windows-1252.
   *[other] Warning PRS-105: { $count } files are neither UTF-8 nor UTF-16 and were read as Windows-1252.
}
cli-scan-left-out-file = {"  "}{ $path } ({ $code }): missing in the result
cli-scan-left-out-file-kept = {"  "}{ $path } ({ $code }): shown as the previous snapshot saw it
cli-scan-left-out-more = { $count ->
    [one] {"  "}and one more file
   *[other] {"  "}and { $count } more files
}
cli-cmd-annotations = Notes, tasks and critical marks on symbols
cli-cmd-annotations-list = List the annotations of a project
cli-cmd-annotations-add = Add a critical mark, a note or a task to a symbol
cli-cmd-annotations-update = Change an annotation, or assign it to another symbol
cli-cmd-annotations-remove = Delete an annotation with its alerts
cli-cmd-alerts = Alerts for critical symbols that changed, were removed or lost their place
cli-cmd-alerts-list = List the alerts of a project
cli-cmd-alerts-dismiss = Dismiss one alert
cli-cmd-alerts-dismiss-all = Dismiss all open alerts of a filter; needs --yes
cli-arg-note-project = Id of the project, or the folder or Git URL it was scanned from
cli-arg-annotation = Id of the annotation
cli-arg-alert = Id of the alert
cli-arg-symbol = Qualified name of the symbol
cli-arg-symbol-kind = Kind of the symbol, such as class, method or namespace
cli-arg-param = Parameter type of the symbol, once per parameter, to tell overloads apart
cli-arg-kind = Kind of annotation: critical, note or task
cli-arg-status = Status of a task: open, in_progress or done
cli-arg-title = Title of a task
cli-arg-text = Text of the annotation, or the reason of a critical mark
cli-arg-due = Due date of a task, in seconds since the Unix epoch
cli-arg-assignee = Who a task is assigned to
cli-arg-clear-text = Remove the text
cli-arg-clear-due = Remove the due date
cli-arg-clear-assignee = Remove the assignee
cli-arg-limit = Rows to show; the configured page size if left out
cli-arg-offset = Rows to skip, to read the next page
cli-arg-alert-state = Only alerts in this state: open (default) or dismissed
cli-arg-alert-kinds = Only alerts of this kind: changed, removed or orphaned; can be repeated
cli-arg-yes = Confirm that all matching alerts are dismissed
cli-annotation-line = #{ $id } [{ $kind }] { $name }{ $parts ->
    [0] { "" }
   *[other] : { $summary }
}
cli-annotation-saved = Saved annotation #{ $id } on { $name }.
cli-annotation-removed = Deleted annotation #{ $id }.
cli-annotation-none = No annotations.
cli-annotations-page = Showing { $shown } of { $total }; continue with --offset { $next }.
cli-alert-line = #{ $id } [{ $state }/{ $kind }] { $name }{ $parts ->
    [0] { "" }
   *[other] : { $detail }
}
cli-alert-none = No alerts.
cli-alerts-page = Showing { $shown } of { $total } alerts, { $open } open; continue with --offset { $next }.
cli-alerts-dismissed = { $dismissed ->
    [one] One alert dismissed, { $open } still open.
   *[other] { $dismissed } alerts dismissed, { $open } still open.
}
cli-cmd-codes = List the error codes, or explain one
cli-arg-code = The code to explain, for example SRC-201 (default: list all codes)
cli-codes-line = { $code }  { $message }
cli-codes-explain =
    { $code }: { $message }
    { $description }
    Group { $group }, { $severity ->
        [warning] warning
        [info] information
       *[error] error
    }, { $retryable ->
        [yes] a retry can succeed
       *[no] a retry does not help
    }, since version { $since }.
cli-codes-retired = This code is retired: nothing raises it any more, and its number stays reserved.

cli-cmd-scope = Show or change which languages and folders a project covers
cli-arg-scope-project = Id of the project, or the folder or Git URL it was scanned from
cli-arg-without-language = Leave this language out of the scans (can be given more than once)
cli-arg-with-language = Take this language back in (can be given more than once)
cli-arg-without-folder = Leave this folder out of the scans, relative to the project folder (can be given more than once)
cli-arg-with-folder = Take this folder back in (can be given more than once)
cli-arg-scope-reset = Take everything back in before the other changes apply
cli-scope-heading = Scope of project { $project }:
cli-scope-language = { $state ->
    [covered] Covered
   *[left_out] Left out
}: language { $language } ({ $files } files)
cli-scope-folder = { $state ->
    [covered] Covered
   *[left_out] Left out
}: folder { $path } ({ $files } files)
cli-scope-more = { $count } more folders are not listed. Use --json for the whole answer.
cli-scope-abapgit = abapGit project: starting folder "{ $folder }", folder logic { $logic }, { $objects } objects in { $packages } packages, { $files } source files.
cli-scope-saved = The scope is saved. It applies from the next scan; the code stays one project.
cli-scope-unchanged = The scope stays as it was.
# The query commands symbols, usages, impact and context.
cli-cmd-symbols = Search symbols by name in the newest snapshot of a project (the answer of the MCP tool search_symbols)
cli-cmd-usages = List where a symbol is used, or what it uses (the answer of find_usages)
cli-cmd-impact = List what a change of a symbol can reach (the answer of impact_of_change)
cli-cmd-context = Give signature, callers, dependencies, affected files and notes of a symbol in one answer (the answer of get_context)
cli-cmd-unused = List the symbols for which no usage was found, with the reason for each (the answer of find_unused)
cli-cmd-rules = Judge the architecture rules of the project file against the newest snapshot; fails only for violations that the baseline does not know (the answer of check_rules)
cli-query-rules-head = Rules: { $new } new, { $held } in the baseline, { $resolved } resolved.
cli-query-rules-held = { $entries ->
    [one] Baseline updated on { $date }: 1 violation now counts as known. Commit the file .codeskimr-baseline.toml.
   *[other] Baseline updated on { $date }: { $entries } violations now count as known. Commit the file .codeskimr-baseline.toml.
}
cli-query-rules-coverage = Checked { $checked } references. { $uncertain } more were left out because the resolver is not sure about their target. Pairs of symbols among them that would break a rule: { $possible }. { $narrowed } places name several candidates of which one is allowed; they are not counted.
cli-query-rules-possible-head = Possible violations (not counted and not held; they only hint where to look, level 2 makes them sure):
cli-query-rules-possible-rule = { $rule }:
cli-query-rules-possible-line = { $from } -> { $to }  { $path }:{ $line }:{ $column }
cli-query-rules-place = { $path }:{ $line }:{ $column }
cli-query-rules-none = The project file declares no architecture rules.
cli-query-rules-rule = { $rule }: { $new } new of { $total }
cli-query-rules-line = { $from } -> { $to }  { $path }:{ $line }:{ $column }  ({ $held ->
        [true] known
       *[other] NEW
    }, { $places ->
        [one] 1 place
       *[other] { $places } places
    })
cli-arg-explain = List every place of every violation, not only the first
cli-arg-hold = Update the baseline instead of judging: every violation of now counts as known; writes .codeskimr-baseline.toml next to the project file (folder projects only)
cli-query-rules-cycle-line = { $chain }  ({ $modules } modules, weakest edge { $weakest ->
        [one] 1 reference
       *[other] { $weakest } references
    } at { $places ->
        [one] 1 place
       *[other] { $places } places
    }; resolved over { $edges ->
        [one] 1 edge
       *[other] { $edges } edges
    }, { $held ->
        [true] known
       *[other] NEW
    })
cli-arg-query-text = Part of the symbol name; the characters must appear in this order
cli-arg-query-symbol = Id or qualified name of the symbol
cli-arg-query-project = Id of the project, or the folder or Git URL it was scanned from (default: the current folder)
cli-arg-kind-filter = Only symbols of this kind, such as class, function or constant
cli-arg-direction = incoming (who uses the symbol, default) or outgoing (what it uses)
cli-arg-depth = Steps the walk goes (at least 1; the configured default if left out)
cli-arg-include-tests = Count references from test code
cli-arg-budget = How much the answer holds: short, medium (default) or long
cli-arg-unused-kind = Only these symbols: all (default), types or functions
cli-arg-language-filter = Only symbols of this language, such as csharp or python
cli-arg-assessment = Only symbols with this assessment: likely, public or approximate
cli-arg-reason = Only symbols with this reason: private, internal, public or approximate
cli-cmd-preview-rename = Show what a new name for a symbol would hit: places in the code, name conflicts and text hits; changes nothing (the answer of preview_rename)
cli-arg-query-new-name = The new name: letters, digits and underscores, not starting with a digit
cli-rename-head = Rename preview: { $name } -> { $new }. CodeSkimr changes nothing.
cli-rename-sites = Places that would have to change: { $shown } in { $files } files ({ $verified } checked by the indexer)
cli-rename-declaration-line = { $path }:{ $line }:{ $column }  declaration
cli-rename-conflicts = Name conflicts ({ $shown } of { $total }):
cli-rename-conflict-line = { $kind } { $name }  { $path }  ({ $clash ->
        [true] same signature: the two clash
       *[other] different signature: maybe an overload
    })
cli-rename-texts = Text hits that CodeSkimr cannot attribute; please check them yourself ({ $shown } of { $total }):
cli-rename-text-line = { $path }:{ $line }  { $kind }  { $text }
cli-rename-not-searched = The project folder was not searched for text (no right to read source, or the project is not a folder). Strings, configuration and documentation are therefore missing.
cli-rename-public = The symbol is public. CodeSkimr does not see callers outside this project.
cli-rename-disclaimer = CodeSkimr does not say whether the code compiles afterwards. The compiler does.
cli-query-none = Nothing found.
cli-query-symbol-line = { $kind } { $name }  { $path }  (id { $id })
cli-query-usage-line = { $path }:{ $line }:{ $column }  { $kind }, { $confidence }, in { $name }
cli-query-impact-line = step { $depth }  { $kind } { $name }  { $path }
cli-query-bridge-head = Via bridge rules, declared by the project and not checked ({ $shown } of { $total }):
cli-query-bridge-line = { $path }  { $kind } { $name }  rule { $rule }: { $contract }
cli-query-similar-line = { $percent } %  { $kind } { $name }  { $path }:{ $line }-{ $end }
cli-query-constant-line = { $name }  { $path }  { $signature }
cli-query-constant-bare-line = { $name }  { $path }
cli-query-keys-head = Keys:
cli-query-key-line = { $kind } { $name }  { $path }:{ $line }
cli-query-keys-not-searched = Configuration and translation keys were not searched: that needs the right to read source and a project that is a folder.
cli-query-unused-line = { $kind } { $name }  { $path }  ({ $assessment }, { $reason })
cli-query-unused-left-out = Left out by the exception list ({ $shown } of { $total }):
cli-query-unused-left-out-line = { $kind } { $name }  { $path }  because: { $text }
cli-query-cut = The answer was cut to the configured limit; use --limit, or --json for the totals.
cli-query-preliminary = Preliminary: some results were found by name resolution only and no indexer (level 2) has checked them.
cli-query-stale = Files changed since the last scan, so this answer may be out of date. Run codeskimr scan first.
cli-context-head = { $kind } { $name }  ({ $path }:{ $line })
cli-context-signature = Signature: { $text }
cli-context-layer = Layer: { $text }
cli-context-callers = Callers ({ $shown } of { $total }):
cli-context-dependencies = Depends on ({ $shown } of { $total }):
cli-context-dependency-line = { $count } x { $kind } { $name }  { $path }
cli-context-files = Files a change can reach ({ $shown } of { $total }):
cli-context-file = { $path }
cli-context-notes = Notes ({ $shown } of { $total }):
cli-context-note-line = { $kind }: { $text }
# The commands scans, compare and change (ADR 0097).
cli-cmd-scans = List the scans of a project that are kept, with time, kind, duration and changed files (the answer of the command scans.list)
cli-cmd-snapshots = List the snapshots of a project that are kept, with time, commit, files, symbols, the scans that confirmed each one, the time per step of saving and its languages (the answer of the command snapshots.list)
cli-cmd-compare = Compare two snapshots of a project: the symbols that were added, removed, changed or moved, the new layer violations and cycles, and the critical symbols the difference touches
cli-cmd-change = Show what the difference between two scans hits: for every removed symbol and every symbol whose signature or visibility changed, its direct usages, and those that were not touched (the answer of the MCP tool impact_of_diff)
cli-arg-compare-project = Id of the project, or the folder or Git URL it was scanned from (default: the current folder)
cli-arg-compare-base = The older state: the id of a snapshot, or `tag:NAME`, `commit:HASH`, `branch:NAME` for a state a scan read (default: the snapshot before the target); `codeskimr snapshots` shows ids, tags and branches
cli-arg-compare-target = Id of the newer snapshot (default: the newest snapshot)
cli-arg-markdown = Print the answer as Markdown for a comment on a pull request; cannot be combined with --json
cli-arg-change-match = Only symbols whose qualified name contains this text, ignoring case; applied before the lists are cut, so it finds every hit
cli-arg-change-cause = Only symbols to which this happened: added, changed, removed or moved
cli-arg-change-kind = Only symbols of this kind, such as method or class
cli-arg-change-public = Only symbols that are visible everywhere
cli-arg-change-in-between = Only symbols that an older one of several --target snapshots has (ADR 0278)
cli-arg-change-only-open = Only symbols with places that no change touches (the checklist of the usages; with change)
cli-arg-compare-metrics = List which objects got worse and which got better by their metrics instead of the symbols that changed
cli-arg-metrics-worse = Only the objects that got worse (with --metrics)
cli-arg-metrics-better = Only the objects that got better (with --metrics)
cli-arg-metrics-metric = Only objects in which one of these metrics moved, separated by commas: loc, cc, mi, ce, instability (with --metrics)
cli-arg-metrics-level = The level to list: module, type or member (default: member; with --metrics)
cli-cmd-similar = Find functions that resemble a function or a piece of code in the newest snapshot (the answer of the MCP tool find_similar_code): "does this exist already?"
cli-cmd-constants = Find constants, configuration keys and translation keys by name in the newest snapshot (the answer of the MCP tool find_constants)
cli-arg-constants-query = Part of the constant name; the characters must appear in this order, case does not matter
cli-arg-similar-file = File with the code to compare with the project, ideally one complete function; needs --language
cli-arg-similar-language = Id of the language pack the code of the file is written in, such as csharp
cli-arg-similar-min = Smallest similarity in percent, 1 to 100 (the configured default if left out)
cli-cmd-modules = Show the modules (namespaces) of the project: references in and out, stability, the cycles between modules with the dependencies that end them, the dependencies against the layering and the modules that stand out (the answer of get_dependencies with level module)
cli-arg-modules-depth = Merge the namespaces into their first N segments (all of them if left out)
cli-arg-modules-from = The module that depends on the other; with --to, the places of that dependency are listed instead of the modules
cli-arg-modules-to = The module that is depended on (with --from)
cli-query-modules-none = No modules found.
cli-query-modules-places-head = Places of { $from } -> { $to }: { $shown } of { $total } shown.
cli-query-modules-place = { $path }:{ $line }  { $from } -> { $to }
cli-query-modules-places-none = No places of { $from } -> { $to } found.
cli-query-modules-head = Modules: { $shown } of { $total } shown, the most referenced first. in: places in other modules that use it; out: places in it that use other modules; stability = out / (in + out).
cli-query-modules-line = { $name }{ $layer }  in { $incoming }, out { $outgoing }, stability { $stability }{ $flags }
cli-query-modules-layer = [{ $name }]
cli-query-modules-stability = { $whole }.{ $hundredths }
cli-query-modules-stability-none = none
cli-query-modules-flag-cycle = in a cycle
cli-query-modules-flag-violations = { $count ->
    [one] 1 dependency against the layering
   *[other] { $count } dependencies against the layering
}
cli-query-modules-cycles = Cycles: { $shown }
cli-query-modules-cycle = { $modules } modules in a ring: { $chain }
cli-query-modules-resolve = Ending it takes away { $from } -> { $to } ({ $count ->
    [one] 1 place
   *[other] { $count } places
})
cli-query-modules-possible-cycles = Possible cycles (only through probable references): { $shown }
cli-query-modules-possible-cycle = { $modules } modules in a possible ring: { $chain }
cli-query-modules-unsure = Only probable: { $from } -> { $to } ({ $count ->
    [one] 1 place
   *[other] { $count } places
})
cli-query-modules-violations = Against the layering: { $shown }
cli-query-modules-violation = { $from } ({ $from_layer }) -> { $to } ({ $to_layer }): { $count ->
    [one] 1 place
   *[other] { $count } places
}
cli-query-modules-risks = Stands out: { $shown }
cli-query-modules-risk = { $name } (stability { $stability }) is used in { $incoming } places and depends on { $other } (stability { $otherStability }), which changes more often.

# The command syntax-errors (issue #713, ADR 0122).
cli-cmd-syntax-errors = List the files of the newest snapshot that the parser read with syntax errors (the answer of the command scans.syntax_errors)
cli-syntax-errors-head = { $count ->
    [one] One file with syntax errors:
   *[other] { $count } files with syntax errors:
}
cli-syntax-errors-none = No file with syntax errors.
cli-syntax-errors-line = { $path }  ({ $language }, { $lines } lines)
cli-syntax-errors-problem-missing = { $line }:{ $column }  expected `{ $detail }`
cli-syntax-errors-problem-unexpected = { $line }:{ $column }  unexpected `{ $detail }`

# The command patterns (ADR 0152).
cli-cmd-patterns = List the design patterns that the structure of the newest snapshot shows (the answer of the command patterns.find); an approximation and a hint, not a quality mark
cli-arg-pattern = Only the places of this pattern (the id of its lesson, for example observer)
cli-arg-certainty = Only the places of this certainty
cli-arg-patterns-sort = Sort the places by this column before they are cut: pattern, symbol, path, role or certainty
cli-arg-patterns-descending = With --sort: the last text first
cli-patterns-none = No design pattern found.
cli-patterns-head = { $count ->
    [one] One place of a design pattern (an approximation, not a quality mark):
   *[other] { $count } places of design patterns (an approximation, not a quality mark):
}
cli-patterns-line = { $pattern }  { $role }  { $name }  { $path }  ({ $certainty })
cli-patterns-truncated = The search stopped at its limit: { $count } more places are not listed.
cli-patterns-not-judged = Not judged for these languages: { $languages }.

# The command coupling (ADR 0220).
cli-cmd-coupling = Lists pairs of files that had other content in the same scans, with the coupling in percent and whether the code has a dependency between them (the answer of the MCP tool find_change_coupling); based on scans, not on Git, so a hint and no proof
cli-arg-min-shared = Shared scans a pair needs at least
cli-arg-hidden = Only pairs without a dependency in the code
cli-coupling-none = No pair of files with enough shared scans found.
cli-coupling-head = { $count ->
    [one] One pair of files that changed in the same scans:
   *[other] { $count } pairs of files that changed in the same scans:
}
cli-coupling-line = { $a }  { $b }  { $shared } shared scans  { $coupling } %  ({ $kind })
cli-coupling-hidden = hidden: no dependency in the code
cli-coupling-in-code = dependency in the code
cli-coupling-scans = { $scans } scans read, { $skipped } skipped (mass edits and scans after an update). One scan can bundle several commits.

# The command db-sizes (ADR 0125).
cli-cmd-db-sizes = Show how much room every table and index of the database file of a project takes (the answer of the command projects.database_sizes); it takes minutes for a file of many gigabytes and should not run next to a scan (the log file grows meanwhile)
cli-db-sizes-head = Database file: { $used } used, { $free } free (page { $page })
cli-db-sizes-line = { $name } ({ $kind }): { $size }, of which { $unused } unused, { $cells } cells
cli-db-sizes-none = The database file holds no table.
cli-db-sizes-size = { $whole }.{ $tenths } { $unit }
cli-db-sizes-size-bytes = { $whole } { $unit }
# The command compact (ADR 0133).
cli-cmd-compact = Shrink the database file of a project by writing it anew without its free pages (the command projects.compact); needs free disk space of twice the used room plus 1 GiB, takes minutes for a file of many gigabytes and stops when a scan runs
cli-compact-done = Database file shrunk: { $before } before, { $after } after

# The command bridges (ADR 0126).
cli-cmd-bridges = List the bridge rules of a project and what they link in its newest snapshot (the answer of the command bridges.show)
cli-bridges-none = The project has no bridge rules. They go into the project file .codeskimr.toml.
cli-bridges-rule = { $name } ({ $kind }, { $contract }): { $count ->
    [one] 1 link
   *[other] { $count } links
}
cli-bridges-rule-wide = { $name } ({ $kind }, { $contract }): too wide, it would make { $count } links and so makes none ({ $code })
cli-bridges-link = { $from } ({ $fromPath }) uses { $to } ({ $toPath })
cli-bridges-unscanned = There is no scan yet, so the rules link nothing so far. Scan the project to see the links.
cli-bridges-rule-unscanned = { $name } ({ $kind }, { $contract })
# The command retention (ADR 0133).
cli-cmd-retention = Show or set how many last scans a project lists in the list "Last scans"; snapshots are never deleted by a number, only by you in the list
cli-retention-saved = Saved.
cli-arg-retention-recent = Keep this many scans in the list "Last scans" (at least 1, at most the limit scans.recent_max or the default if that is larger)
cli-arg-retention-recent-default = Go back to the default number of scans.recent_count for the last scans
cli-retention-recent-line = Last scans: { $count } ({ $source }), at most { $max } can be set
cli-retention-recent-own = number of the project
cli-retention-recent-default = default scans.recent_count

# The command layers suggest (ADR 0145).
cli-cmd-layers = Work with the layers of a project
cli-cmd-layers-suggest = Propose layers from the measured dependencies of the newest snapshot (the answer of the command layers.suggest); nothing is written without --write
cli-arg-layers-max = Propose at most this many layers (the default is graph.suggest_max_layers)
cli-arg-layers-write = Write the proposal into the layers of .codeskimr.toml
cli-arg-layers-yes = Replace layers that the file has already
cli-layers-head = Proposed layers: { $count } from { $references } references, lowest first
cli-layers-line = { $name }: { $namespaces }
cli-layers-line-uses = { $name } (may use { $layers }): { $namespaces }
cli-layers-back-head = Dependencies against the layering: { $count }
cli-layers-back = { $from } ({ $from_layer }) uses { $to } ({ $to_layer }), { $count } references
cli-layers-unplaced = No dependency touches, so no layer: { $names }
cli-layers-none = The newest snapshot has no dependencies between namespaces, so there is nothing to propose.
cli-layers-written = Written into the layers of .codeskimr.toml.
cli-layers-exist = Not written: the file has layers already. Run the command again with --write --yes to replace them.
cli-layers-hint = Nothing was written. Add --write to put the proposal into .codeskimr.toml.
cli-cmd-instructions = Instructions for agents (read only; write and approve in the app)
cli-cmd-instructions-list = List the instructions of a project
cli-cmd-instructions-get = Show one instruction with its text and open proposals
cli-arg-instruction = Id of the instruction
cli-instruction-line = #{ $id } [{ $status }/{ $origin }/{ $visibility }] { $title } ({ $scope })
cli-instruction-none = No instructions.
cli-instruction-proposal = Proposal #{ $id } by { $author } (claimed name, not checked): { $title }
cli-cmd-compare-symbols = Show the code of two symbols, or of two places in files, side by side with the lines that differ (the answer of the command symbols.compare). A side is the id of a symbol, a qualified name or path:first-last
cli-arg-compare-left = The first side: id or qualified name of a symbol, or path:first-last
cli-arg-compare-right = The second side: id or qualified name of a symbol, or path:first-last
cli-arg-compare-ignore-whitespace = Lines that differ only in white space count as equal
cli-compare-symbols-head = Compared { $left } with { $right }: { $removed ->
    [one] 1 line
   *[other] { $removed } lines
} only on the left, { $added } only on the right, { $changed } changed
cli-compare-symbols-left = Left
cli-compare-symbols-right = Right
cli-compare-symbols-side = { $side }: { $name } ({ $place }) { $figures }
cli-compare-symbols-similarity = Similarity: { $percent } %
cli-compare-symbols-skipped = A side is longer than compare.max_lines, so its lines are not compared one by one.
cli-compare-symbols-same = The lines of both sides are equal.
cli-cmd-explain = Show how the code of a function, method or constructor runs, as an outline of its flow diagram (the answer of the command symbols.explain): the steps, decisions and loops with their lines and the ways out of each
cli-arg-explain-mode = The view to show; only the flow diagram exists so far
cli-explain-head = { $name } ({ $kind }, { $language }), lines { $first }-{ $last }
cli-explain-stale = The file of the symbol changed since the last scan; the lines may not fit the symbol any more.
cli-explain-node = { $index }: { $kind }
cli-explain-ways = -> { $ways }
cli-explain-way = { $kind } { $to }
cli-explain-kind-start = start
cli-explain-kind-step = step
cli-explain-kind-decision = decision
cli-explain-kind-loop = loop
cli-explain-kind-guard = try
cli-explain-kind-return = return
cli-explain-kind-throw = throw
cli-explain-kind-end = end
cli-explain-way-next = next
cli-explain-way-yes = true
cli-explain-way-no = false
cli-explain-way-case = case
cli-explain-way-handler = handler
cli-explain-way-back = back
cli-cmd-path = Find the shortest call path from one symbol to another (the answer of find_path)
cli-arg-path-from = The symbol the path starts at: id or qualified name
cli-arg-path-to = The symbol the path ends at: id or qualified name
cli-arg-path-count = How many paths to list (3 if left out, at most 5)
cli-path-route = Path { $number }: { $length } steps, { $confidence }: { $chain } (layers: { $layers })
cli-path-step =   { $from } -> { $to } at { $path }:{ $line } ({ $confidence }{ $alternatives ->
    [0] {""}
   *[other] , { $alternatives } other possible targets
 })
cli-path-none = No path found down to depth { $depth }. That does not mean there is none at run time (reflection, configuration and events form no edge).
cli-path-cut = A limit stopped the search before it was done.
cli-cmd-tests = Say which tests reach a symbol, or which code no test reaches (the answer of find_tests; reachability in the call graph, not line coverage)
cli-arg-tests-symbol = The symbol whose tests are listed (id or qualified name); without it the code no test reaches is listed
cli-arg-tests-filter = Which symbols the list holds: needs_test (default), not_reached, indirect or all
cli-arg-tests-visibility = Only symbols with this visibility, such as public
cli-arg-tests-only-checked = Count only ways of certain references; an assumed way counts as none
cli-arg-tests-sort = Sort the list by this column before it is cut: name, path, visibility, usages or state
cli-arg-tests-descending = With --sort: the largest value (or last text) first
cli-query-tests-count-failed = The count of the reach failed, so every symbol shows as not reached.
cli-query-tests-not-counted = The reach was not counted: the project has more references than the count walks, so every symbol shows as not reached.
cli-query-tests-head = { $shown } callables, { $total } not reached by any test, { $count } only indirectly, { $kept } tests
cli-query-tests-line = { $kind } { $name }  { $path }  ({ $reason })
cli-query-tests-symbol-line = { $name }  { $path }  ({ $count } steps, checked: { $reason })
cli-compare-symbols-stale = The file of { $side } changed since the last scan; the lines may not fit the symbol any more.

cli-cmd-mcp-stats = Show what agents do with the MCP tools: calls, sessions, answer sizes and tools never called
cli-arg-stats-client = Only the calls of this client
cli-arg-stats-tool = Only the calls of this tool
cli-arg-stats-errors-only = Only the calls that failed
cli-arg-stats-since-days = Only the calls of the last this many days
cli-mcp-stats-none = No calls in the MCP log.
cli-mcp-stats-head = { $calls } calls in { $sessions ->
    [one] one session
   *[other] { $sessions } sessions
} (median { $median } per session), { $errors } failed ({ $percent } %), answers { $bytes } bytes, about { $tokens } tokens.
cli-mcp-stats-tool = { $tool }: { $calls } calls, { $errors } failed, answer median { $median } bytes, 95 % up to { $high } bytes, median { $duration } ms
cli-mcp-stats-codes =   { $tool } failed with: { $codes }
cli-mcp-stats-reason =   { $tool } last reason: { $reason }
cli-mcp-stats-never = Never called: { $tools }
cli-mcp-stats-all-called = Every tool of the server was called at least once.
cli-mcp-stats-list = Tool list: { $offered } tools, { $bytes } bytes, about { $tokens } tokens per session.
cli-cmd-agent-setup = Print the texts that set an agent up for a project: the entry of the MCP server, instructions for CLAUDE.md and example hooks. Nothing is written
cli-agent-setup-part = Put this into { $file }:
cli-agent-setup-note = CodeSkimr wrote nothing: copy the texts into your files yourself.
cli-cmd-mcp-functions = Show which MCP tools agents may use (read only; switch them in the app under Settings > MCP > Functions and in the project settings)
cli-cmd-mcp-functions-get = Show the switches of the MCP tools: those of the app, or with --project those of one project
cli-mcp-functions-app = MCP tools of the app
cli-mcp-functions-project = MCP tools of the project { $project }
cli-mcp-functions-group = { $group }: { $on } of { $count } on
cli-mcp-functions-off = { "  " }off: { $tools }
cli-mcp-functions-locked-mark = { " " }(switched off by the app)
cli-cmd-trace = Map a pasted stack trace (.NET or Java) onto the symbols of the newest snapshot: per frame the symbol, its file and lines and how sure the match is; nothing is built or run, and the path of the trace is never opened
cli-arg-trace-file = The file that holds the trace, or - for the standard input
cli-arg-trace-snapshot = The scan whose snapshot the trace is mapped onto (a number of the command scans); the newest by default
cli-arg-trace-language = The language of the trace: csharp or java; recognised from the text by default
cli-trace-head = Stack trace ({ $language }), { $count } frames
cli-trace-cut = The text was longer than the limits; the rest was not read.
cli-trace-sure = { $index }: sure: { $name } ({ $path }, lines { $first }-{ $last })
cli-trace-probable = { $index }: probable: { $name } ({ $path }, lines { $first }-{ $last }); the file may have changed since the trace
cli-trace-choice = { $index }: { $count } symbols fit, the trace does not tell which
cli-trace-candidate = { "    " }{ $name } ({ $path }, lines { $first }-{ $last })
cli-trace-not-found = { $index }: no symbol of the snapshot fits
cli-trace-outside = { $index }: code of the framework or a library, not part of the project
