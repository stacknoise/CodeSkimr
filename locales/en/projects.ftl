# Projects screen.

projects-title = Projects
projects-summary =
    { $projects ->
        [one] { $projects } project
       *[other] { $projects } projects
    } · { $types ->
        [one] { $types } type
       *[other] { $types } types
    }
projects-new = New project
projects-new-title = New project
projects-field-source = Source
projects-field-branch = Branch
projects-field-name = Display name
projects-name-hint = Just a label: the folder and the number stay the same. Leave it empty to use the suggested name.
projects-rename = Rename { $name }
projects-rename-button = Rename
projects-rename-field = New display name for { $name }
projects-rename-save = Save
projects-rename-saving = Saving
projects-rename-cancel = Cancel
projects-add-and-scan = Add and scan
projects-column-project = Project
projects-column-source = Source
projects-column-languages = Languages
projects-column-types = Types
projects-column-loc = LOC
projects-column-last-scan = Last scan
projects-column-status = Status
projects-column-actions = Actions
projects-hint-keys = Enter opens · R shows the scan · N new project

projects-source-placeholder = Paste a folder or Git URL – or drop a folder here
projects-source-folder = Folder
projects-source-git = Git
projects-status-current = current
projects-status-running = scan running
projects-status-running-terminal = scan running (in the console)
projects-status-running-watch = scan running (watch mode of the console)
projects-status-running-mcp = scan running (by an agent)
projects-status-running-level2 = stage 2 running
projects-status-unscanned = not scanned
projects-scan-full = full
projects-scan-incremental = incremental
projects-scan-seconds = { $seconds } s
projects-scan-time = { $mode } · { $seconds }
projects-adding = Scanning
projects-drop-without-path = The browser does not reveal where a dropped folder lives. Paste the folder into the field as text instead.
projects-load-failed = The project list could not be loaded.
projects-open = Open { $name }
projects-list-label = Projects
projects-language-mix = { $name } { $percent } %
projects-remove-button = Remove
projects-remove = Remove project { $name }
projects-remove-title = Remove project "{ $name }"?
projects-remove-effect-data = The project file is deleted, with all scans, results, notes and tasks of the project.
projects-remove-effect-data-size = The project file ({ $size }) is deleted, with all scans, results, notes and tasks of the project.
projects-remove-effect-instructions =
    This includes { $instructions ->
        [one] 1 approved instruction
       *[other] { $instructions } approved instructions
    } and { $proposals ->
        [one] 1 open proposal
       *[other] { $proposals } open proposals
    }, written by people and not derivable from the code. To keep them, export them first in the view "Instructions".
projects-remove-effect-files = The files of the project stay untouched.
projects-remove-effect-credentials = Stored logins stay in the key store.
projects-remove-keys = Esc cancels
projects-dialog-close = Close
projects-new-keys = Esc closes · Enter adds
projects-field-address = Repository address
projects-field-optional = optional
projects-remove-confirm = Remove for good
projects-remove-cancel = Cancel
projects-remove-subs-label = What happens to the { $count } sub projects?
projects-remove-subs-keep = Keep them as projects of their own
projects-remove-subs-remove = Remove them too
projects-removing = Removing …
projects-removal-interrupted = Removal interrupted
projects-never = never
projects-header = { $summary } · { $hints }

projects-tools-title = Tools for exact usages (level 2): { $name }
projects-tools-missing-count =
    { $count ->
        [one] 1 tool missing
       *[other] { $count } tools missing
    }
projects-tools-warning = Without these tools, usages of the languages named stay unchecked.
projects-tools-state-missing = missing
projects-tools-state-not-runnable = found, but it does not start: { $found }
projects-tools-state-not-runnable-silent = found, but it does not start
projects-tools-state-too-old = too old: { $found } installed, { $required } required
projects-tools-state-not-tested = version not checked: { $found } installed, the program was checked with { $required }; it is used as it is
projects-tools-state-too-new = too new: { $found } installed, more than the project allows (it names { $required }); without an installed version that fits, stage 2 fails
projects-tools-state-unknown = version not readable (required: { $required })
projects-tools-for = for { $languages }
projects-tools-purpose = What it is for: { $text }
projects-tools-install = How to get it: { $text }
projects-tools-ready-languages = Level 2 can run for: { $languages }
projects-tools-all-ready = All tools are there.
projects-tools-no-level2 = No language of this project has level 2 yet.
projects-tools-unchecked = The tools have not been checked yet.
projects-tools-check-again = Check again
projects-tools-checking = Checking
projects-tools-checked = Last checked: { $when }

projects-credential-label = Login
projects-credential-none = None (public repository only)
projects-credential-new = Store a new login
projects-credential-name = Name
projects-credential-user = User name
projects-credential-secret = Token or password
projects-credential-save = Store login
projects-credential-saving = Storing
projects-credential-saved = Stored { $name }
projects-credential-hint = The secret goes to the keystore of this computer and is never shown again.

projects-level2-column = Level 2
projects-level2-switch-label = Level 2 for { $name }
projects-level2-no-language-hint = Not possible: none of the languages of this project has an exact check (level 2).
projects-level2-state-on = on
projects-level2-state-off = off
projects-level2-state-not-enabled = not enabled
projects-level2-state-locked = locked
projects-level2-state-no-language = not possible
projects-level2-state-unknown = unknown
projects-level2-title = Level 2 for exact usages: { $name }
projects-level2-explain-on = Level 2 is on. The next scan checks usages exactly, as far as the tools for the languages of the project are installed.
projects-level2-explain-off = Level 2 is off, scans stay at level 1. To switch it on, you confirm in a console window that build tools of this project may run.
projects-level2-explain-not-enabled = Level 2 is not enabled on this computer. CodeSkimr never changes this setting itself. Add these two lines to your configuration file config.toml, save it and restart CodeSkimr:
projects-level2-config-file = File: in your config.toml in the data folder
projects-level2-explain-locked = Level 2 is locked. A team server does not run build tools.
projects-level2-explain-no-language = Level 2 is not possible for this project: none of its languages has an exact check. References stay approximations of level 1.
projects-level2-explain-unknown = The state of level 2 could not be read.
projects-level2-check-again = Read the state again
projects-level2-switch-on = Switch on
projects-level2-container-title = Container
projects-level2-container-engine = Engine
projects-level2-container-engine-none = not chosen
projects-level2-container-engine-docker = Docker
projects-level2-container-engine-podman = Podman
projects-level2-container-root = Root daemon
projects-level2-container-root-released = released
projects-level2-container-root-refused = not released
projects-level2-container-copy = Copy command
projects-level2-container-hint = Changes are made in the console only, because a web page must never decide what runs with your rights. The button copies the command; for the engine, type docker, podman or none after it.
projects-level2-opening = Opening the console window …
projects-level2-waiting-title = Finish the confirmation in the console window
projects-level2-waiting-text = A window was opened at { $time }. Read the warning there and type the project name to confirm. This page asks again and shows the result here. If you did not click, close that window.
projects-level2-waiting-state = Waiting for the confirmation …
projects-level2-waiting-cancel = Cancel waiting
projects-level2-waiting-pause = After a window was opened, a pause of { $seconds } seconds applies. If you close the window and click again too early, the server answers with a pause notice (API-504). Then wait briefly and try again.
projects-level2-cancelled = Waiting ended. Nothing was confirmed and level 2 stays off. You can switch on again.
projects-level2-timed-out = Not confirmed: the confirmation did not arrive in time. Close the console window if it is still open. You can try again by switching on.
projects-level2-copy-title = Finish the confirmation in a terminal
projects-level2-copy-text = This computer cannot open a console window from here. Run this command in a terminal and type the project name when asked:
projects-level2-copy = Copy
projects-level2-copied = Copied
projects-level2-command-label = Command to confirm level 2 for { $name }
projects-level2-revoke-ask = Switch off level 2 for { $name }?
projects-level2-revoke-text = Checked results stay until the next scan. The next scan runs level 1 only.
projects-level2-revoke-yes = Yes, switch off
projects-level2-revoke-no = Cancel
projects-level2-revoking = Switching off …
projects-level2-revoked = Level 2 is off. Checked results stay until the next scan. The next scan runs level 1 only.
projects-level2-rescan = Scan again
projects-level2-retry-wait = Wait { $seconds } seconds, then switch on again.
projects-credential-settings = Manage logins in the settings
projects-field-source-kind = Source
projects-source-placeholder-folder = Paste a folder – or drop a folder here
projects-source-placeholder-git = Paste the address of a Git repository
projects-report-origin-terminal = terminal
projects-report-origin-browser = browser
projects-report-origin-watch = watch mode
projects-report-origin-mcp = MCP
projects-report-line = Stage { $level } ({ $origin })
projects-report-counts = { $checked } checked, { $skipped } skipped, { $failed } failed
projects-report-stale = { $count } files changed since
projects-report-failed-workspaces =
    { $count ->
        [one] 1 workspace did not run through and stays at level 1
       *[other] { $count } workspaces did not run through and stay at level 1
    }
projects-report-failed-code = Stage 2 failed ({ $code })
projects-report-title = Last stage 2 run: { $time } ({ $origin })
projects-report-title-not-run = Last scan: { $time } ({ $origin }). Stage 2 did not run in it.
projects-report-none = No stage 2 run is stored for this project yet.
projects-report-checked = { $language }: checked, { $files } files
projects-report-checked-stale = { $language }: checked, { $files } files, { $stale } changed since
projects-report-skipped = { $language }: skipped, { $reason }
projects-report-failed = { $language }: failed ({ $code }) – { $text }
projects-report-group-failed = Failed
projects-report-group-failed-count = { $count ->
    [one] 1 language needs attention
   *[other] { $count } languages need attention
  }
projects-report-group-skipped = Stage 2 skipped
projects-report-group-skipped-count = { $count ->
    [one] 1 language: stage 1 is done, a requirement for stage 2 is missing
   *[other] { $count } languages: stage 1 is done, a requirement for stage 2 is missing
  }
projects-report-group-waiting = Stage 2 waiting
projects-report-group-waiting-count = { $count ->
    [one] 1 language: stage 1 is done, stage 2 not started again
   *[other] { $count } languages: stage 1 is done, stage 2 not started again
  }
projects-report-group-checked = Checked
projects-report-group-checked-count = { $count ->
    [one] 1 language
   *[other] { $count } languages
  }
projects-report-group-no-level2 = No stage 2 available
projects-report-group-no-level2-count = { $count ->
    [one] 1 language, there is no exact check for it yet
   *[other] { $count } languages, there is no exact check for them yet
  }
projects-report-no-level2-note = Their references stay approximations from stage 1.
projects-report-switched-off = Stage 2 is off or not confirmed for this project. Switch it on above and confirm it to check { $count ->
    [one] 1 language
   *[other] { $count } languages
  }: { $languages }.
projects-report-chip = { $language } · { $files } files
projects-report-chip-failed-workspaces =
    { $count ->
        [one] 1 workspace not run through
       *[other] { $count } workspaces not run through
    }
projects-report-chip-none = { $language } · 0 files · probably not covered by a configuration file of the tool (e.g. tsconfig.json without allowJs), stays on level 1
projects-report-chip-stale = { $language } · { $files } files · { $stale } outdated
projects-report-chip-older = result from { $time }, older than the last code change
projects-report-todo = What to do: { $text }
projects-report-action-rescan = Check again
projects-report-action-tools = Go to Tools
projects-report-todo-not-permitted = Start stage 2 from the browser or the terminal, not in watch mode or through MCP.
projects-report-todo-not-confirmed = Switch stage 2 on above and confirm it, then scan again.
projects-report-todo-tools-unavailable = Install or update the tool (see the Tools tab).
projects-report-todo-no-project-file = Put the project file in the project folder or in the folder of the code; CodeSkimr finds subfolders by itself, a project of its own is not needed. If the folder lies outside the scope of the project, take it back in (`codeskimr scope`).
projects-report-todo-stale = Scan again.
projects-report-todo-too-little-material = Nothing to do: the project holds too little code of this language. If it should not be checked, leave it out in the tab "Scope".
projects-report-todo-retry = Check again.
projects-report-todo-later = Scan again later.
projects-report-todo-RES-504 = Raise the memory limit of this indexer in Settings, tab Analysis, "Memory per indexer" (or level2.max_memory_mb for all indexers in the configuration), then check again. A Node.js indexer gets three quarters of the limit as its heap; a very large TypeScript project can need 16,000 MB or more.
projects-report-todo-RES-502 = Raise the time limit (level2.timeout_seconds in the configuration), then check again.
projects-report-todo-RES-503 = Raise the output limit (level2.max_output_bytes in the configuration), then check again.
projects-report-todo-RES-601 = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan): the start of the indexer output says what went wrong. Fix that, then check again.
projects-report-todo-RES-601-rust = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan). If it says that a Rust toolchain is not installed, install it as the log says (`rustup toolchain install` in the project folder), then check again.
projects-report-todo-RES-601-csharp = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan). Check that `dotnet build` works in the project folder and that the .NET SDK fits the project: the log may say "A compatible .NET SDK was not found": then none of the installed SDKs fits global.json (`dotnet --list-sdks` shows them). Install the SDK that global.json names or loosen rollForward there, then check again.
projects-report-todo-RES-601-java = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan). Check that the project builds with its build tool (Gradle or Maven) and that a fitting JDK is installed, then check again.
projects-report-todo-RES-601-node = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan). Check that Node.js is installed and that the dependencies of the project are installed (`npm install` in the project folder), then check again.
projects-report-todo-RES-601-python = Look at the log (set the environment variable CODESKIMR_LOG=info for the scan). Check that Node.js is installed (the Python indexer needs it) and that the Python environment of the project can be found, then check again.
projects-report-failed-note = The last run failed. Results of an earlier run may remain for files that did not change.
projects-report-reason-not-permitted = this way of scanning may not run indexers
projects-report-reason-not-confirmed = level 2 is not confirmed for this project
projects-report-reason-tools-unavailable = the indexer or a tool it needs is missing, too old or does not start
projects-report-reason-too-little-material = too few uses of project symbols for a verdict (for example only a few helper scripts); the references of the first level stay
projects-report-reason-no-project-file = the project folder lacks a project file that the indexer needs
projects-report-reason-no-project-file-rust = no Cargo.toml found in the project folder, above it or in a folder of the Rust files
projects-report-reason-no-project-file-csharp = no .sln, .slnx or .csproj found in the project folder, above it or in a folder of the C# files
projects-report-reason-no-project-file-java = not applicable: no Maven or Gradle project (pom.xml or build.gradle) found in the project folder or above it
projects-report-reason-stale = every file changed since the run
projects-report-reason-cancelled = cancelled
projects-report-reason-busy = not started again because another stage 2 run was going on; earlier checked results stay
projects-report-reason-paused = not started again because of the pause after the last run; earlier checked results stay
projects-level2-running = Stage 2 running ({ $language })
projects-level2-running-importing = Stage 2 importing results ({ $language })
projects-level2-running-unknown = Stage 2 running
projects-level2-cancel = Cancel stage 2
projects-level2-cancel-note = Cancelling keeps the result of stage 1.
projects-level2-build-note = Stage 2 runs the build tools of the project, for a Git project after fetching new code. It can take minutes.
projects-level2-stage1-only = Stage 1 only
projects-level2-stage1-only-hint = A quick scan without build tools.
projects-level2-full-rescan = Full scan
projects-level2-full-rescan-hint = Reads every file again, not only the changes (like "codeskimr scan" in the console).
projects-level2-scan-title = Scan
projects-level2-finished = Stage 2 ended: { $checked } checked, { $skipped } skipped, { $failed } failed.
projects-level2-not-started-not-permitted = Stage 2 did not start: this program may not run indexers here. Stage 1 is stored.
projects-level2-not-started-not-confirmed = Stage 2 did not start: level 2 is not confirmed for this project (confirm it in the "Exact check (stage 2)" tab). Switch it on above, then scan again. Stage 1 is stored.
projects-level2-not-started-busy = Stage 2 did not start: another stage 2 run is going on. Stage 1 is stored; scan again when that run has ended.
projects-level2-not-started-paused = Stage 2 did not start: after a run there is a pause. Stage 1 is stored; scan again in a minute.
projects-browse = Browse
projects-browse-waiting-title = Folder dialog open
projects-browse-waiting-text = Choose a folder in the window of the operating system. The window may be behind this one. This page waits until you choose or cancel.
projects-browse-give-up = Stop waiting
projects-browse-done = Folder taken over. Check the folder and click "Add and scan".

projects-new-short = New
projects-filter-label = Filter projects
projects-filter-placeholder = Filter projects …
projects-filter-none = No project matches.
projects-tabs-label = Sections of the project
projects-tab-overview = Overview
projects-tab-scan = Scan
projects-tab-level2 = Exact check (stage 2)
projects-tab-tools = Tools
projects-tile-types = Types
projects-tile-lines = Lines
projects-tile-files = Files
projects-tile-last-scan = Last scan
projects-state-level2-failed = Exact check failed
projects-note-level2-failed = Exact check (stage 2) failed for { $languages } ({ $code }). The structure is complete; usages in these languages are only approximate. Details are in the tab “Exact check (stage 2)”.
projects-languages-title = Languages
projects-column-share = Share
projects-column-accuracy = Accuracy
projects-accuracy-exact = Exact (stage 2)
projects-accuracy-approximate = Approximation (stage 1)
projects-accuracy-failed = Stage 2 failed
projects-card-last-scan = Last scan
projects-card-tools = Tools
projects-card-tools-ok = all there
projects-card-database = Database
projects-card-left-out = { $count } left out
projects-db-state-ok = present
projects-db-state-missing = missing
projects-db-state-removing = being removed
projects-db-state-unreadable = File not readable
projects-db-size = Size { $size }
projects-db-unavailable = Not available yet.
projects-db-copy = Copy location
projects-db-copied = Copied
projects-card-places = Locations
projects-places-intro = This is what CodeSkimr keeps on this machine for this Git project.
projects-place-clone = Clone of the repository
projects-place-clone-hint = Read, never written. Stays until “Remove project”.
projects-place-file = Local project file
projects-place-file-hint = Layers, rules and baseline. CodeSkimr writes here.
projects-place-missing = not there yet
projects-place-copy = Copy path
projects-place-copied = Copied
projects-place-clone-copy-label = Copy the path of the clone
projects-place-file-copy-label = Copy the path of the local project file
projects-source-line = { $parts }
projects-scan-start-hint = Start a scan with “Scan again”; its progress shows up here.
projects-language-percent = { $percent } %
projects-open-explorer = Open in explorer
projects-list-progress = Scan progress of { $name }

projects-tab-scope = Scope
projects-tab-scope-unsaved = Unsaved changes
projects-scope-title = What does this project cover?
projects-scope-subtitle = Applies to all scans of this project. The code stays one project, even if it holds several parts.
projects-scope-loading = Reading the scope …
projects-scope-languages = Languages
projects-scope-languages-label = Languages that are covered
projects-scope-folders = Folders
projects-scope-folders-label = Folders that are covered
projects-scope-root = The project folder
projects-scope-root-count = { $covered } of { $total } folders
projects-scope-root-all = Take all folders back in
projects-scope-files = { $count } files
projects-scope-stage2 = Level 2: { $files }
projects-scope-language-left-out = language left out
projects-scope-folder-inherited = left out through a folder above it
projects-scope-folder-left-out = left out
projects-scope-folders-more = { $count } more folders are not listed.
projects-scope-search = Search folders …
projects-scope-search-empty = No folder matches the search.
projects-scope-fold-off-search = During a search the tree is always open.
projects-scope-fold-off-flat = No folder has subfolders.
projects-scope-expand-all = Expand all
projects-scope-collapse-all = Collapse all
projects-scope-folder-open = Collapse folder
projects-scope-folder-closed = Expand folder
projects-scope-info = A folder with a project file (package.json, Cargo.toml, .sln) uses the exact check (level 2) in the same project. A project of its own is not needed for that.
projects-scope-footer = Changes apply from the next scan.
projects-scope-reset = Reset
projects-scope-save = Save & rescan
projects-scope-saving = Saving
projects-scope-changes-title = This changes with the next scan
projects-scope-change-language = { $count } files in { $language } disappear from the project.
projects-scope-change-folder = { $count } files in the folder "{ $folder }" disappear from the project.
projects-scope-change-notes = Notes on symbols that disappear are kept, but show "no longer covered".
projects-scope-change-back = Taken back in: { $names }. The files are added by the scan.
projects-scope-change-level2 = The exact check (level 2) applies only to what stays covered.
projects-scope-cancel = Cancel
projects-scope-apply = Apply & rescan
projects-scope-hint-title = This code is already in the project "{ $project }".
projects-scope-hint-text = The folder { $folder } lies inside that project and is covered there with its languages and the exact check. You can still add it as a project of its own; then it exists twice.
projects-scope-hint-inside = Cover it in the project "{ $project }"
projects-scope-hint-own = Add it as a project of its own anyway
projects-scope-hint-next = Continue
projects-scope-hint-inside-note = Nothing is read twice. Recommended if you want to see the whole picture.
projects-scope-hint-own-note = Own database, own scans. The code is read and stored a second time.

projects-abapgit-title = abapGit repository
projects-abapgit-logic-prefix = prefix
projects-abapgit-logic-full = full
projects-abapgit-found = Objects lie in { $folder } ({ $logic } folder logic): { $packages } packages, { $files } files with source.
projects-abapgit-folder-root = the project folder
projects-abapgit-defaults = No .abapgit.xml was read, so the defaults apply (folder src, logic prefix).
projects-abapgit-kinds = Objects by type
projects-abapgit-limits = ABAP is read as an approximation (basic stage): no visibility, no exact usages, names in lower case, and no check of the exact stage 2 yet.
projects-abapgit-hint-title = This is an abapGit repository
projects-abapgit-hint-text = It will be read as ABAP: { $objects } objects in { $packages } packages, below { $folder } ({ $logic } folder logic). In the explorer, every package is a folder of its own.
projects-abapgit-missed-title = ABAP files found, no abapGit layout recognised
projects-abapgit-missed-text = The project has ABAP files, but there is no .abapgit.xml and no object below src/. The files are read as usual and the explorer shows the folder of each file as its package, but the abapGit layout (starting folder, folder logic) is not applied. Put an .abapgit.xml in the project folder to get it.
projects-scope-nothing-changed = Nothing was changed.
projects-scope-parent-left-out = The folder above is left out, so this one is left out too.

# The dialog with the breakdown of the database file of a project (console: db-sizes, issue #923).
projects-db-sizes-open = Show storage usage
projects-db-sizes-open-hint = Shows how much room every table and index of the file takes
projects-db-sizes-running = Not possible while a scan runs: the file is being written.
projects-db-sizes-no-file = Not possible: the file of the project is missing or cannot be read.
projects-db-sizes-title = Storage usage of "{ $name }"
projects-db-sizes-file = File
projects-db-sizes-used = Used
projects-db-sizes-free = Free
projects-db-sizes-note = Every page of the file is read, which takes minutes for a file of many gigabytes. Do not start a scan meanwhile, the log file grows.
projects-db-sizes-measuring = Measuring the file …
projects-db-sizes-failed = The sizes could not be read.
projects-db-sizes-empty = The file holds no table.
projects-db-sizes-column-name = Name
projects-db-sizes-column-kind = Kind
projects-db-sizes-column-size = Size
projects-db-sizes-column-share = Share
projects-db-sizes-column-unused = Unused
projects-db-sizes-column-cells = Cells
projects-db-sizes-kind-table = Table
projects-db-sizes-kind-index = Index
projects-db-sizes-sum-hint = "File" is the size on disk including the write-ahead log (WAL); "Used" and "Free" count only the main file. So the three figures do not add up.
projects-db-sizes-cells-hint = About the rows or entries; the interior pages of the tree count too.
projects-db-sizes-measure-again = Measure again
projects-db-sizes-copy = Copy as text
projects-db-sizes-copied = Copied
projects-db-sizes-close = Close
projects-db-sizes-compact = Shrink file
projects-db-sizes-compact-hint = Writes the file anew without its free pages. Needs free disk space of twice the used room plus 1 GiB and takes minutes for a file of many gigabytes.
projects-db-sizes-compact-little = Not worth it: less than a tenth of the file is free.
projects-db-sizes-compact-running = Not possible while a scan runs: the file is being written.
projects-db-sizes-compacting = Shrinking the file …
projects-db-sizes-compacted = Shrunk from { $before } to { $after }.
projects-db-sizes-compact-failed = The file could not be shrunk.

# What a table or index of the database file is (tooltip of the table of sizes).
projects-db-about-symbol-references = Every place where one symbol uses another (call, type, inheritance), with its position. A full scan writes it again.
projects-db-about-pending-references = The names as written in each file, resolved or not. An incremental scan resolves them again against the changed symbols.
projects-db-about-fingerprints = Fingerprints of the syntax of every callable; they find similar and duplicate code.
projects-db-about-symbol-rows = The symbols of the files (types, functions, members) with name, place, signature and documentation.
projects-db-about-search-index = The names of the symbols, prepared for the search.
projects-db-about-metric-rows = Measured values per symbol, such as lines and complexity.
projects-db-about-symbol-statistics = One row per type and callable for the statistics: usage counts, measured values, test flag and sort position.
projects-db-about-symbol-test-reach = The reach of the tests: for each symbol a test reaches, the steps to the nearest test, whether the way is certain, and that test.
projects-db-about-usage-counts = How often each symbol is used directly, counted after a scan.
projects-db-about-member-links = The class of methods that are written in another file than their class, per scan; it depends on the files of the scan.
projects-db-about-coupling-rows = Coupling values per symbol (incoming, outgoing, instability); they depend on references across files and so belong to one scan.
projects-db-about-files = The files of each scan with file name, language and content hash.
projects-db-about-type-summary = A prepared summary of each type for the diagram and the detail view.
projects-db-about-file-syntax-problems = Files with syntax errors and what the problem is.
projects-db-about-statistics-facets = Counts per group for the filters of the statistics.
projects-db-about-statistics-complexity = Counts per complexity class for the statistics.
projects-db-about-statistics-languages = Sums of the references per language for the statistics.
projects-db-about-snapshots = One row per kept snapshot: time, mode and totals.
projects-db-about-alert = Alerts of the project; they do not depend on the kept snapshots.
projects-db-about-annotation = Notes that users wrote on symbols; they belong to the project, not to a scan.
projects-db-about-annotation-baseline = The state of an annotated symbol when the note was made, to compare against later.
projects-db-about-agent-work = The branches and folders that a person follows because an agent works in them: phase, fork point and task text; they belong to the project, and their states are base snapshots with a retention of their own.
projects-db-about-review = Reviews of a change that a person makes: a name, the snapshots it covers and who made it; they belong to the project, not to a scan.
projects-db-about-review-objection = What a person objected to in a review item: the kind, the reason they typed and the state the item had, to find out later that it was improved.
projects-db-about-review-item = What a person did with each symbol or file of a review: open, checked or later, with the state they saw, to find out what changed again.
projects-db-about-instruction = Instructions for agents and people about the project (ADR 0153): title, text, scope, who wrote it and whether a person approved it. They belong to the project, not to a scan.
projects-db-about-instruction-proposal = Changes that agents propose to an instruction that has approved text; a proposal never replaces that text until a person approves it.
projects-db-about-instruction-decision = The latest decisions on instructions: only the title, the result (approved or rejected) and the time, never the text and no name.
projects-db-about-identity = The identity of this installation, to tell its project files from foreign ones.
projects-db-about-layer-graph = The edges between the layers of the project and whether one breaks a rule.
projects-db-about-layer-namespaces = Which namespaces belong to which layer.
projects-db-about-layer-uses = Which layers a layer may use.
projects-db-about-layers = The layers of the project as the rules file sets them.
projects-db-about-level2-consent = Whether the use of level 2 (checking with language tools) was allowed.
projects-db-about-level2-container = Which container engine runs level 2 for the project, and whether a daemon that runs as root was released.
projects-db-about-explain-answers = The kept answers of the AI explanation (text from the provider, with the name and path of the symbol). Never the source text that was sent.
projects-db-about-agent-explanations = The explanations that agents wrote about symbols (text, optional change note, the name of the writing client, with the name and path of the symbol). Never source text.
projects-db-about-explain-answers-fts = The search index over the kept answers of the AI explanation (the words of the answers).
projects-db-about-explain-answers-fts-data = The segments of the search index over the kept answers.
projects-db-about-explain-answers-fts-idx = The segment directory of the search index over the kept answers.
projects-db-about-explain-answers-fts-content = The text of the kept answers as the search index holds it.
projects-db-about-explain-answers-fts-docsize = The sizes of the kept answers for the ranking of the search index.
projects-db-about-explain-answers-fts-config = The settings of the search index over the kept answers.
projects-db-about-trend-points = The key figures of every scan (size, complexity, coupling, syntax problems), kept after the snapshots are deleted, for the trend view. Numbers only.
projects-db-about-file-trend = The history of single files across the scans (changed content, complexity, lines), kept after the snapshots are deleted, for the hotspot view. File names and numbers only.
projects-db-about-level2-languages = The languages that level 2 checked in the last scan.
projects-db-about-level2-reports = What level 2 reported in the last scan.
projects-db-about-parse-times = Times the scan measured for reading files.
projects-db-about-project-settings = Settings of this project, such as the number of kept snapshots.
projects-db-about-projects = The one row of this project.
projects-db-about-git-salt = The salt of the author keys of the Git history; it never leaves this file.
projects-db-about-git-ticket-settings = The ticket patterns and the link template of the Git history of this project.
projects-db-about-git-authors = The authors of the stored commits: a salted hash, a pseudonym and, while names are shown, the name.
projects-db-about-git-commits = The commits of the Git history: hash, time, author key, subject and branch.
projects-db-about-git-file-changes = The files each commit changed, with the number of lines added and removed.
projects-db-about-git-blame-files = The files whose blame was computed: the state of the repository, the number of lines and the time.
projects-db-about-git-blame-hunks = The runs of lines of each blame with the author key that holds the lines today.
projects-db-about-git-knowledge-state = The state of the knowledge distribution: the commit it was read at, the depth, the time and whether it is partial.
projects-db-about-git-knowledge-modules = The modules of the knowledge distribution with their lines, the lines of nobody and the bus factor.
projects-db-about-git-knowledge-persons = The lines that a person holds in a module, as an author key and never a name.
projects-db-about-git-tickets = The tickets that the commit subjects name.
projects-db-about-convention-checked = The snapshots for which the check of the code rules ran after the scan.
projects-db-about-convention-places = The files and function names of the findings of the code rules that the baseline did not hold, per snapshot. No source text.
projects-db-about-file-check-data = What the code rules read of the functions of a file, kept per file content so that the check after a scan does not read the files again. No source text.
projects-db-about-scan-log = One row for every scan that ran: start, end and result.
projects-db-about-scan-reports = What the newest scan says about itself: time, level and origin.
projects-db-about-scan-steps = How long each step of saving a scan took.
projects-db-about-scope-folders = The folders this project leaves out of its scan.
projects-db-about-scope-languages = The languages this project leaves out of its scan.
projects-db-about-snapshot-left-out = Files the scan left out because they could not be analysed.
projects-db-about-snapshot-skipped-files = Files left out for good, with the code of the failure.
projects-db-about-snapshot-statistics = For which test folders the statistics were counted.
projects-db-about-snapshot-warnings = The warnings of a scan, one row per error code with a count.
projects-db-about-sqlite-schema = The list of all tables and indexes that SQLite keeps itself.
projects-db-about-sqlite-sequence = Counters that SQLite keeps for automatic numbers.
projects-db-about-tool-findings = The language tools found on this computer, with version and state.
projects-db-about-tool-reports = When the language tools were last checked.
projects-db-about-crate-roots = The cargo packages of a workspace with the module symbol of their root file; imports of other packages that name no symbol are counted as uses of that module.
projects-db-about-references-by-target = Finds the usages of a symbol quickly.
projects-db-about-references-by-source = Finds what a symbol uses.
projects-db-about-references-by-file = Finds the references of one file; the scan needs it to replace or delete them.
projects-db-about-references-verified = Lists only the verified references, by file.
projects-db-about-fingerprints-by-hash = Finds code with the same fingerprint (duplicates).
projects-db-about-pending-references-by-file = Finds the names of one file and of its symbols.
projects-db-about-index-of = An index of the table {$table}: it makes searching there fast and takes room of its own.
projects-db-about-autoindex = Made by SQLite to keep the values of the table {$table} unique.
projects-left-behind = The project is removed, but the copy of the Git project could not be deleted. Probably another program holds a file in it open. Close that program and delete this folder by hand:
projects-repo-file-ignored-title = The .codeskimr.toml in the repository is ignored
projects-repo-file-ignored-text = The repository of this project holds a .codeskimr.toml. CodeSkimr does not read it: layers, rules, bridges and settings of a Git project live in a local project file of CodeSkimr. Create them on the pages Layers, Rules and Conventions, or let an agent write them through MCP. Or take the file of the repository over into the local project file once.
projects-repo-file-adopt = Take over the repository file
projects-repo-file-adopted = Taken over. The project is scanned again so that layers and rules apply.
projects-place-file-adopted = Taken over from Git once
projects-place-file-adopted-title = The .codeskimr.toml of the repository was taken over into the local project file once. The file in the repository is not read any more.

projects-layout-label = What is in this folder?
projects-layout-single-title = One project
projects-layout-single-text = The whole folder is scanned as one project.
projects-layout-group-title = Several sub projects
projects-layout-group-text = Main project “{ $name }” with projects of its own, for example backend and web.
projects-layout-next = Next: choose folders
projects-group-title = Choose sub projects
projects-group-searched = { $source } · searched, nothing scanned yet
projects-group-loading = The folder is being searched.
projects-group-filter = Filter folders
projects-group-suggestions = All suggestions
projects-group-will-create = Will be created
projects-group-none-chosen = Choose one or more folders on the left.
projects-group-project-number = Project { $number }
projects-group-name-of = Name of project { $number }
projects-group-new = new
projects-group-main = Main project “{ $name }”
projects-group-main-chip = Bracket
projects-group-main-text = The remaining files are not scanned. The main project has no symbols of its own; search, explorer and statistics work on one sub project at a time.
projects-group-block-same = chosen
projects-group-block-inside = lies in { $by }
projects-group-block-contains = contains { $by }
projects-group-back = Back
projects-group-create = Create and scan ({ $count })
projects-list-subs = { $count } sub projects
projects-list-fold = Fold the sub projects of { $name }
projects-list-unfold = Unfold the sub projects of { $name }
projects-main-label = Main project
projects-summary-subs = { $projects } projects ({ $subs } of them sub projects)
projects-main-scan = Scan
projects-main-scan-all = Scan all
projects-main-add-sub = Add sub project
projects-main-subs-title = Sub projects
projects-main-column-name = Sub project
projects-main-column-folder = Folder
projects-main-column-languages = Languages
projects-main-column-lines = Lines
projects-main-column-scan = Last scan
projects-main-column-state = State
projects-main-column-actions = Actions
projects-main-note = The main project has no symbols of its own. Search, explorer and statistics work on one sub project at a time; only the bridges reach across sub projects.

projects-card-credential = Login
projects-credential-card-none = No login: only a public repository can be loaded.
projects-credential-card-named = Logs in with { $name }.
projects-credential-card-hint = A private repository needs a stored login, otherwise a scan fails.
projects-credential-change = Choose login
projects-credential-dialog-title = Login of { $name }
projects-credential-dialog-note = Choose one of the logins stored in the settings. Only its name is saved with the project, the secret stays in the keystore of this machine.
projects-credential-dialog-subs = The sub projects of this project use the same login.
projects-credential-dialog-settings = Open the stored logins
projects-credential-dialog-save = Save
projects-credential-dialog-saving = Saving
projects-credential-dialog-cancel = Cancel
projects-credential-dialog-running = A scan of this project is running. The login can be changed when it is done.

projects-tab-git = Git history
projects-git-read = Read Git history
projects-git-read-hint = Reads commits (author, time, message, changed files). CodeSkimr never writes to the repository and copies no source text. Off by default and set for each project.
projects-git-depth = History
projects-git-depth-months = last { $months } months
projects-git-depth-all = all of it
projects-git-display = Show authors as
projects-git-display-off = Off
projects-git-display-pseudonym = Pseudonym
projects-git-display-initials = Initials
projects-git-display-name = Name
projects-git-display-hint = Applies to the user interface only. Exports, REST, MCP and reports never carry names unless you allow it below.
projects-git-display-erases = This display keeps no names: the stored names are erased for good.
projects-git-names-in-exports = Allow names in exports and MCP
projects-git-names-ask-title = Allow names in exports
projects-git-names-ask = Names of people will then leave this program in exports, over REST and over MCP. Allow this only if everyone concerned may see them.
projects-git-names-allow = Allow names
projects-git-cancel = Cancel
projects-git-stored = Stored in the project database
projects-git-counts = { $commits } commits by { $authors } authors
projects-git-update = Read now
projects-git-update-off = Switch the reading on first.
projects-git-clear = Delete history
projects-git-clear-ask-title = Delete the stored history
projects-git-clear-ask = Deletes every stored commit, change, ticket and author. The settings stay, so reading again gives the same pseudonyms.
projects-git-clear-confirm = Delete for good
projects-git-started = The reading runs in the background. It is listed under background processes.
projects-git-not-started = Nothing was started: a reading of this project runs already, or it could not start.
projects-git-off-keeps = Switching the reading off deletes nothing. Use "Delete history" for that.
projects-git-hashes = Authors are stored as salted hashes of the e-mail address. Deleting the history removes the stored authors; reading again gives the same pseudonyms.
projects-git-erase-ask-title = Erase the stored names
projects-git-erase-ask = This display keeps no names. The names that are stored now are erased for good. If you show names again and read the history again, the names are taken from the repository once more.
projects-git-erase-confirm = Erase the names
projects-git-tickets = Tickets
projects-git-ticket-patterns = Own ticket patterns
projects-git-ticket-patterns-hint = At most 5 patterns, each a regular expression. A group in brackets is the ticket number, without one the whole match is. Without any pattern the built-in rule finds #123 and KEY-123. Adding or removing a pattern reads every stored subject again.
projects-git-ticket-link = Link template
projects-git-ticket-link-hint = For example https://tracker.example/browse/{"{id}"}. Only https and http, {"{id}"} only after the host. The program builds the link from the number and never asks the tracker. Empty means no link.
projects-git-ticket-link-save = Save link template
projects-git-ticket-pattern-remove = Remove pattern { $pattern }
projects-git-ticket-pattern-add = Add pattern
projects-git-ticket-pattern-new = New ticket pattern
projects-tab-mcp = MCP
