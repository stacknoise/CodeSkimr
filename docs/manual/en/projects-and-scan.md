# Projects and scan

A **project** is a source that CodeSkimr knows: a folder on your machine or a Git repository. A **scan** reads the source and stores the result as a **snapshot**. Browsing, search, usages and MCP always answer from the newest snapshot. CodeSkimr keeps all snapshots until you delete them; to limit it, set a number (CodeSkimr then keeps the last N snapshots per project).

## An example from start to end

You have a folder `D:\Projects\shop` with C# code and want to understand it.

1. Press `N`, paste your folder and choose "Add & scan". The display name is already filled in (`shop`).
2. In the tab "Scan" you see the steps and the languages. After the scan the overview says how many types, lines and files there are and how exactly the languages were read.
3. Are files missing? The tab "Scan" names what the scan skipped and why, for instance a folder `bin` or a file that is too large.
4. After changes in the code `R` opens the tab "Scan", and there you scan again with "Scan again". The second scan reads only what changed and is therefore much faster.
5. The same on the console: `codeskimr scan D:\Projects\shop --name "My shop"`.

The following sections explain every part in detail.

## In the browser

![The window "New project"](../../screenshots/new-project-popup/new-project-petrol.png)

The first screen has two parts:

- **On the left** the list of your projects: state dot, name, main language and last scan, a thin bar while a scan runs, and a filter field.
- **On the right** the page of the selected project with six tabs.

| Tab                       | Shows                                                                                                                                                    |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Overview**              | types, lines and files, the languages with their accuracy in words, the last scan, the tools and the database file of the project with its path and size |
| **Scan**                  | progress, steps, languages and files left out                                                                                                            |
| **Scope**                 | which languages and folders are covered                                                                                                                  |
| **Exact check (stage 2)** | the check with the tools of the languages                                                                                                                |
| **Tools**                 | which indexer tools are missing or too old                                                                                                               |
| **Git history**           | whether the Git history is read, how deep, how authors are shown, and what is stored                                                                     |

The tab "Exact check (stage 2)" shows per language how many files were checked. If languages share one indexer run (for example TypeScript, JavaScript and TSX), each language counts only its own files. If the result of a language comes from a run that is older than the last scan, the chip adds "result from <time>, older than the last scan".

### Add a project

1. Open the form with the button "New" or the key `N`.
2. Type or paste an absolute folder or a Git address into the source field. A folder or a text dropped on the window goes into the field. Some browsers do not reveal where a dropped folder lives; then the screen asks you to paste it.
3. On Windows and macOS the button "Browse" next to the field opens the folder dialog of your system, and the chosen folder appears in the field. Without a dialog (for example on Linux) type or paste the folder.
4. Confirm with "Add and scan".

The same source is registered only once. A relative folder is refused (`PRJ-101`), so the folder the server happens to run in never decides what is scanned.

### A folder with several sub projects

If a folder holds several parts that should be read on their own (for example `backend`, `web` and `mobile`), create a **main project** with **sub projects**.

1. Below the source field the window "New project" asks "What is in this folder?". "One project" scans the whole folder as before, "Several sub projects" creates a main project. "Next: choose folders" goes to the next step.
2. CodeSkimr looks through the folder without scanning anything and shows a tree on the left. Folders that hold a project file such as `package.json`, `Cargo.toml`, `go.mod` or a `.csproj` are listed as suggestions at the top; "All suggestions" chooses them at once, "Filter folders" narrows the tree. For a Git address CodeSkimr reads the tree from a copy that it keeps afterwards.
3. On the right "Will be created" lists the projects that come out of it. Every name can be changed. A chosen folder blocks every folder above and below it: they are grey and say "chosen", "lies in …" or "contains …".
4. "Create and scan (n)" creates the main project and all sub projects and scans each of them. "Back" goes one step back without creating anything.

The main project is only the bracket. It has no symbols and no layers of its own, and the other files of the folder are not scanned. Search, explorer, statistics, layers and rules work per sub project. Across sub projects there are only the [bridges](bridges.md#bridges-of-a-main-project). While a main project is open, every item in the left bar that needs data (explorer, dependencies, statistics and so on) is greyed out; bridges and instructions stay usable. Open a sub project for the rest.

In the project list the main project unfolds and shows its sub projects, each a project of its own. The page of the main project has a table of the sub projects (folder, languages, lines, last scan, state) with the buttons "Scan" per row, "Scan all" and "Add sub project". When you remove a main project the window asks "What happens to the sub projects?": "Keep them as projects of their own" (the default, nothing is lost) or "Remove them too".

### Name a project

The form has the field "Display name", filled in for you. A folder called `src` becomes `shop/src` after its parent, so many projects named `src` stay apart. Type another name if you like.

- Later, the pencil icon on the page of the project changes the name; empty means back to the suggested name.
- On the command line give the name with the scan:

```
codeskimr scan <folder> --name "My shop"
```

The name is only a label: the folder, the scans and your notes stay. It has at most 80 characters; otherwise CodeSkimr reports `PRJ-102`.

### Open a project

Select it with the arrow keys or the mouse and press `Enter` or the button "Open in explorer". It becomes the active project that the explorer, the dependency map and the usages screen show.

### Scan again and cancel

The button with the menu "Incremental", "Stage 1 only" and "Full scan" is in the tab "Scan" of the project page. The key `R` opens that tab for the selected project.

- While a scan runs the state reads "scan running", the page shows the tab "Scan", and "Cancel" appears at the top right (`Esc`).
- If a name edit or the question before a removal is open, `Esc` closes that first.
- A scan that runs in a console (`codeskimr scan`, also its `--watch` re-scans) is shown on the page of the project with its progress. **Cancel** stops it from there; the console then ends the scan at the next safe point.
- A scan that an agent started through MCP cannot be stopped from the page. The button is greyed out and says why.
- Two scans of the same project cannot run at once (`PRJ-302`), not even when the second starts in another program (for example in the terminal while the app scans).

In the tab "Scan" the sections are folded. Every foldable area has an arrow (▶ closed, ▼ open). It opens by itself while a scan runs; a click opens or folds it, and your choice stays. The list "Scans of other programs" (console, watch mode and agent of the last 24 hours) is always open and looks like "Last scans".

### Remove a project

The bin icon on the page of the project removes it, but not while a scan of the project runs. A window names what is deleted and what stays, and asks once ("Remove for good" or "Cancel"; `Esc` cancels).

- **Deleted** are the project, all its scans and results, the level 2 confirmation, the tool check, your notes and marks, and the instructions and open proposals of the project. If the project has any, the window names how many; they are written by people and cannot be derived from the code. To keep them, export them first in the view "Instructions".
- **Your files stay untouched.** For a folder project nothing in the folder is deleted, for a Git project only the copy that CodeSkimr made in its own data folder.
- If the copy of a Git project cannot be deleted because another program holds a file in it open, the project is removed anyway. A warning then names the folder (below `%LOCALAPPDATA%\codeskimr\git`). Close that program and delete the folder by hand.
- Stored credentials stay, because other projects may use them ([Sources and credentials](sources-and-credentials.md)).
- If it was the active project, none is active afterwards.
- You can add the same source again later; it is then scanned in full.
- If a scan of the project is running, CodeSkimr refuses the removal with `PRJ-302`. Cancel the scan or wait.

### Tools and report for stage 2

- **Tools:** the tab "Tools" names every missing or too old indexer tool, why it is needed and how to install it. The button "Check again" checks once more ([Language indexers](indexers.md)). The check never blocks a scan.
- **Report:** the tab "Scan" lists what the last stage 2 run did, grouped as failed, skipped and checked. The button "Check again" in a row checks that language only.
- If stage 2 is off or not confirmed for the project, one hint names the languages it would check, without a button each.
- Languages that no indexer covers (for example C, C++ and Ruby) stand in the group "No stage 2 available". Their references stay approximations from stage 1.

### Git history

The tab "Git history" is off by default and set for each project. Switching it on lets CodeSkimr read the commits of the project folder (author, time, message and changed files). CodeSkimr only reads and never writes to the repository; the source text is not copied.

- **History:** how far back it reads (3, 6, 12, 24 or 60 months, or all of it). The default is 12 months.
- **Show authors as:** Off, Pseudonym, Initials or Name. The setting applies to the user interface only. Exports, REST, MCP and reports carry names only if you allow it with the next setting. A display without names (Off or Pseudonym) erases the stored names for good, after a question. If you show names again and read the history again, the names are taken from the repository once more.
- **Allow names in exports and MCP:** off by default. Switching it on asks once, because names of people then leave the program.
- **Read now:** starts the reading as a background process that you can cancel in the list of background processes ([Background processes](background-processes.md)). Every reading goes over the whole depth and stores only the new commits. If it stops at a limit (time, number of commits or a commit that is too large), it ends with the code `PRJ-116`: what was read stays stored, and the older part is missing.
- **Bots:** commits of bots (for example `dependabot[bot]` or an author whose name ends in `[bot]`) stay in the history but list no changed files, so they count for no hotspot, no coupling and no symbols of a ticket. The name of an author can be chosen freely, so a person who calls themselves a bot does not appear there either. Commits that were stored before keep their files until you delete the history and read it again.
- **What the history does not prove:** The author and the date of a commit can be forged in the repository: a commit with an invented old date ends the reading at that point and hides the older commits behind it. With "Initials" CodeSkimr stores the full name and forms the initials only when it shows them. If the repository is damaged or a commit is too big, the reading ends with a note that older commits are missing; a shallow clone, on the other hand, counts as read completely up to its edge.
- **Delete history:** deletes every stored commit, change and author. The settings stay, so reading again gives the same pseudonyms. Switching the reading off deletes nothing.
- **Tickets:** CodeSkimr recognises ticket numbers in commit messages (`#123` and `KEY-123`). Own patterns are chips in the card "Tickets": type a regular expression and choose "Add pattern", and take it away again with the bin on its chip. There can be at most 5 patterns. A group in brackets is the ticket number, without one the whole match is. Own patterns replace the built-in rule; if you want both, add `#(\d+)` as well. Every change reads all stored subjects again. The **link template** (for example `https://tracker.example/browse/{id}`) builds the address in the ticket system from the number. It may only name `https` or `http`, and `{id}` comes only after the host name. CodeSkimr never asks the ticket system.

![The tab "Git history" with the switch, the history, the display of authors, the ticket patterns and the stored numbers](../../screenshots/git-history/git-history-tab-petrol.png)

While the history is off, the tab shows only the switch and the settings; the numbers below stand at 0.

![The tab "Git history" while the reading is off](../../screenshots/git-history/git-history-off-petrol.png)

Secrets that stand in a commit message or a path are masked before anything is stored. Authors are stored as salted hashes of the e-mail address, so the e-mail address of an author is never stored. An address that someone writes into a commit message or a file name is stored as written. Commits without an e-mail address count as one person. The reading works for a folder with a `.git` folder; for a Git project it reads the clone that CodeSkimr keeps, which holds only what the clone fetched.

### What is locked during a scan

While a scan of a project runs (in this window, in a console, in watch mode or by an agent), everything that writes into the database of the project is greyed out. The tooltip says "Not possible while a scan is running." This covers:

- adding, changing, deleting and ticking notes and tasks,
- marking a symbol as critical, also with the keys `K`, `N` and `T`,
- dismissing alerts and renaming,
- for a scan of another program, removing the project.

Reading goes on; the buttons work again as soon as the scan ends.

In the navigation bar at the left:

- "Statistics" is greyed out while a scan of the open project runs.
- The screens that show scan data (explorer, dependencies, change, layers, rules, bridges, syntax errors, "Exists already?") are greyed out during the first scan of a project, when there is nothing to show yet. The tooltip says why.
- Projects, notes, conventions, the MCP log and the settings stay open, and so do the screens that read the older scan while a new one runs.

The statistics screen shows the hint "Not possible while a scan is running. The statistics load when it has ended." and loads by itself when the scan is over. The sizes of the tables in the dialog of the project database say "Not possible while a scan runs: the file is being written.", and so does shrinking the file; both work again after the scan.

![The statistics screen while a scan runs](../../screenshots/scan-progress/scan-locked-petrol.png)

## Folder or Git: which kind of project for what

A project comes from a folder or from a Git address. Both can be scanned and browsed. For an agent that changes code, the folder is the right choice.

| Question                                                    | Folder project                                                 | Git project                                                                                      |
| ----------------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| What does CodeSkimr read?                                   | the folder as it is now, unsaved and unpushed changes included | its own clone of the remote state, in the data folder of CodeSkimr                               |
| Does the agent see its own changes that are not pushed yet? | yes, after `rescan` or with `refresh: "if_stale"`              | no, only after commit, push and a new scan                                                       |
| `snapshot.stale`                                            | `true` or `false`                                              | always `null`                                                                                    |
| Where do layers, rules and baseline live?                   | in the `.codeskimr.toml` of the folder                         | in a local project file in the data folder; a file in the repository is ignored                  |
| Export instructions as `CLAUDE.md` or `AGENTS.md`           | yes, into the main folder of the project                       | no, there is no working folder to write into                                                     |
| What is it good for?                                        | code you or an agent is working on right now                   | looking at a repository you do not have locally; a fixed branch; documenting someone else's code |

The Git history and the columns branch and commit of the snapshots exist for both, as long as the folder has a `.git` folder.

**Turning a Git project into a folder project.** CodeSkimr cannot change the source of a project. You add the folder as a new project. You can leave the Git project beside it while you carry things over. What hangs on the project and does not come along by itself:

- **Scan history and trends** (drift, hotspots, changes over time) start over with the first scan of the new project.
- **Layers, rules, baseline and conventions** of a Git project live in the local project file under `project-files/<project number>` in the data folder. Copy `.codeskimr.toml` and `.codeskimr-baseline.toml` from there into the folder before you remove the Git project; removing it deletes them.
- **Notes, tasks and marks** belong to the project. Save them first with `codeskimr annotations list <project> --json` and create them in the new project with `codeskimr annotations add`.
- **Instructions for agents** belong to the project too and are deleted with it. Create them again in the new project or import them from a `CLAUDE.md`.
- **The approval for level 2 and the tool check** have to be given again for the new project.
- **Credentials** are kept and are not needed.

## The tab "Scan" and the performance targets

![A scan that is running, with its stages](../../screenshots/scan-progress/scan-progress-parse-petrol.png)

The tab "Scan" of a project shows the pipeline directly under the percentage. The percentage and the bar belong to the current step ("Step 3 of 6: Parse"): each step runs from 0 to 100, then the next one starts at 0 again; a finished scan shows 100. Under "Parse" the parse time of each language is listed as a sub-step (slowest first once the step is done; the times are those of the last full scan). The tab shows the scan that is running or ran last: the stage it is in (fetch source, find files, parse, resolve dependencies, metrics, save, and stage 2), files and lines per second, cores in use and memory. Tier (full or basic), files, lines and symbols per language are shown by the overview of the project. You can watch the scan of any project in the list, also while several run. The page jumps to the tab when a scan of the selected project starts. The old screen "Scan and performance" is gone; its address leads to this tab. The entry **"Performance"** in the status bar opens the list of performance targets: it compares measured values of the program with its budgets (program start, search per keystroke, switching a type, usages query, map layout). The targets are those of the whole program, not of a project.

The first scan of a project is full. Later scans are **incremental**: files are compared by a content hash and only changed files are read again; a scan after a small change finishes in a fraction of a second. When a file comes or goes, only the files that could import it are analysed again, not the whole project. The button **"Full scan"** in the tab "Scan" of the selected project reads every file again instead, as `codeskimr scan` does on the command line. The interface stays usable during a scan, and you can **cancel** a running scan with the button "Cancel" or `Esc`; it ends without writing a snapshot.

## On the command line

```
codeskimr scan <path|git-url> [--branch <name>] [--json] [--watch] [--credential <name>] [--base tag:<name>|branch:<name>|commit:<hash>]
```

- The argument is an existing folder or a Git address (`https://`, `http://`, `ssh://`, `git://`, `file://` (a local repository), `git@host:org/repo`, or ending in `.git`). A folder is made absolute. `--branch` only applies to Git sources and defaults to `main`.
- The command registers the source as a project (once) and runs one full scan. The result is a two-line summary, followed by one line for each missing or too old indexer tool and, if you enabled it, one line per language for level 2 ("checked" or "skipped (reason)"). With `--json` it is one JSON line: `{project, snapshot, files, symbols, references, seconds, tools}`.
- **`--watch`** keeps the command running after the first scan. When files in the folder change, they are collected for a short moment and scanned again incrementally; each re-scan prints one line. Only folders can be watched (`CLI-102` for a Git address). Stop with Ctrl+C. A failed re-scan prints its error and watching goes on.
- **`--base`** scans an earlier state as the base of a comparison instead of the project: `tag:<name>`, `branch:<name>` or `commit:<hash>` (7 to 40 characters). The state must be in the Git history of the project; if the local clone of a Git project lacks the state, CodeSkimr fetches that one state first (with the credential of the project and within `compare.base_fetch_seconds` and `compare.base_fetch_max_bytes`; `CMP-407` if a limit is hit; the start of a hash cannot be fetched, the full hash is needed). A source without Git history or a state the folder does not have ends with `CMP-405`, a name without a match with `CMP-403`. The scan runs in a work folder in the data folder, which is deleted afterwards, and it is **not** part of the history: last scan, trends, explorer and statistics stay as they are. There is no level 2 and there are no warnings. As many base scans are kept as `compare.base_snapshots_kept` says. More starts per hour than `compare.base_scan_per_hour` allows end with `CMP-406`; wait, or choose a base that was scanned already. A sub project of a folder project takes the history of the closest folder above it that has a `.git` (up to the folder of the main project at most) and scans only its own folder. `--base` cannot be combined with `--watch`.
- **Secrets in a Git address** (user name and password, a token, a query or a fragment) are refused with `PRJ-101`. See [Sources and credentials](sources-and-credentials.md) for the right way (`--credential`).

The bare `codeskimr` starts the server and opens the browser. On Windows and macOS it runs in the system tray: the console window can be closed, and the icon has a right-click menu to open the browser again, show the log (`codeskimr.log` in the data folder) and quit. `codeskimr --console` stays in the window instead; so does Linux.

Other commands:

| Command                                     | What for                                                                                                 |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `codeskimr level2 confirm\|revoke`          | allows or forbids indexers for a project ([Language indexers](indexers.md))                              |
| `codeskimr credential`                      | manages Git logins ([Sources and credentials](sources-and-credentials.md))                               |
| `codeskimr annotations`, `codeskimr alerts` | manage notes, tasks, critical marks and their alerts ([Notes, tasks and critical marks](annotations.md)) |
| `codeskimr serve`                           | starts the local server                                                                                  |
| `codeskimr open`                            | opens the browser                                                                                        |
| `codeskimr mcp`                             | starts the MCP server on standard input and output ([MCP setup](mcp.md))                                 |
| `codeskimr export`                          | writes a project as one HTML file ([HTML export](export.md))                                             |
| `codeskimr check`                           | runs the convention checks over a folder without a scan                                                  |

`codeskimr open --no-browser` only writes the launch file and prints its path. `--no-browser --print-url` prints an address with a one-time code instead, for remote browser tests that cannot open `file://` pages. The code works once and only briefly, but it is then in your terminal or log: use it only where nobody else reads along.

Global options for all commands: `--data-dir`, `--languages`, `--config` and `--set key=value` (see [Installation](installation.md)).

Exit codes: `0` success, `1` a command failed (`error[CODE]: text` on standard error) or `check` found violations, `2` invalid arguments (`CLI-101`).

## What a scan skips

CodeSkimr does not read everything in the folder. The scan leaves out:

- files that `.gitignore` excludes (also outside Git repositories),
- the folders in `scan.excluded_folders` and the `.git` folder,
- files of unknown languages (they do not count against the size limit).

By default `scan.excluded_folders` also holds `.claude` (settings and Git worktrees of coding agents, which are full copies of the project and would double every symbol and finding). To cover that folder again, set `scan.excluded_folders` in your user config file or the `.codeskimr.toml` of the project without `.claude`.

A file the scan cannot read is skipped, and the scan goes on.

![The files that a scan left out](../../screenshots/scan-left-out/scan-left-out-petrol.png)

### Limits

| Setting                    | Default                           | What happens                                                                                             | Code      |
| -------------------------- | --------------------------------- | -------------------------------------------------------------------------------------------------------- | --------- |
| `scan.max_source_mb`       | 2048 MB                           | A project over the limit fails.                                                                          | `SRC-501` |
| `scan.parse_timeout_ms`    | 5000 ms                           | A file that takes longer to parse is skipped.                                                            | `PRS-501` |
| `scan.max_signature_chars` | 400 characters                    | A longer signature is cut and ends with `…` (for constants the whole declaration with the value counts). |           |
| `scan.max_candidates`      | 100                               | A place that reaches more symbols through its name alone is counted instead of distributed (see below).  | `RES-304` |
| `scan.max_memory_mb`       | 16384, at most 70 % of the memory | If the scan holds more, it is stopped and stores nothing.                                                | `PRJ-503` |
| `scan.max_tsconfig_depth`  | 5, at most 32                     | A longer `extends` chain gives no aliases; the imports stay plain names.                                 |           |
| `scan.max_workers`         | 0 (all cores)                     | One thread per core; a lower value leaves cores to a build that runs next to the scan.                   |           |
| `scan.max_left_out_listed` | 20                                | So many files left out are named in the summary with path and code; the others are counted.              |           |

A `.codeskimr.toml` inside a scanned project can lower `scan.max_source_mb`, `scan.parse_timeout_ms`, `scan.max_candidates` and `scan.max_memory_mb` but not raise them; only your own config file and command line flags can. The memory limit takes the value of the configuration at program start; a value in `.codeskimr.toml` (lowering only) counts for scans in the terminal and by the MCP server, not in the app.

**Ambiguous names (`scan.max_candidates`).** For very large projects, a place such as `x.id` or `.dispose()` on a value of unknown type is not given to all matching symbols but counted and reported as warning `RES-304`. Places that scope, type or imports narrow down are never affected, and level 2 gives exact results there. A smaller value makes the scan of large projects faster and smaller.

**Memory.** So that a project that is too large does not end the whole program, CodeSkimr watches the memory during a scan (`scan.max_memory_mb`, `PRJ-503`).

**TypeScript and JavaScript.** The aliases of imports come from the nearest `tsconfig.json`. A chain of `extends` may pass `scan.max_tsconfig_depth` files.

### Files that cannot be read

| Case                                                           | Code      | What the result shows                                                                                                                             |
| -------------------------------------------------------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| not text in any supported encoding (for example a binary file) | `PRS-101` | The file is missing in the result. If it was valid text in the previous scan, its symbols count as removed, and critical marks in it report that. |
| file disappears or is locked                                   | `PRS-102` | The scan keeps the data of the previous snapshot.                                                                                                 |
| timeout while parsing                                          | `PRS-501` | The scan keeps the data of the previous snapshot.                                                                                                 |

After a parse timeout or an unreadable file every scan, a full scan too, keeps the data of the previous snapshot, so that symbols, notes and critical marks do not vanish because of a short disturbance. The next scan tries the file again. A full scan that keeps such a file is stored and counted as an incremental scan (`mode` is `incremental` then).

If there is no previous scan, or the naming rules of the language packs changed since, the file is missing in the result. If not a single file remains (a project of binary files only, say), the scan fails with the code of the first file left out instead of storing an empty result.

### Files in Windows-1252

CodeSkimr reads UTF-8 and UTF-16 (with a byte order mark). A file that is neither, but holds no binary data, is read as Windows-1252, the encoding of many older ABAP, Java and C# trees. Such a file is **not** left out: its symbols and usages are found like those of any other file. The scan counts these files as one warning `PRS-105` (summary of `codeskimr scan`, `--json` under `warnings`, project list). Check that Windows-1252 is really the encoding of those files; letters outside it would be shown wrongly. The files themselves are never changed.

### Where you see the files left out

- The summary of `codeskimr scan` and the answer of the MCP tool `rescan` name the files left out with path and code (at most `scan.max_left_out_listed`) and count the others.
- The tab "Scan" lists the same files of the newest scan, each with its code and whether it is missing in the result or shown as the previous scan saw it. The message of a code stands once, with its first file, and a line says how many more there were. The list belongs to the scan and is replaced by the next one.
- The log names each one (`scan_file_skipped`).

### Files with syntax errors

A file that the parser reads with syntax errors stays in the result with what the parser found; symbols and usages after the error may be missing. The scan counts such files as one warning `PRS-103` (summary of `codeskimr scan`, `--json` under `warnings`, project list), also for files an incremental scan did not look at.

The tab "Scan" lists these files of the newest scan (path, language, lines and the first symbol of the file) in a table that sorts by every column and whose column widths can be dragged. A click on the symbol opens it in the explorer; if the parser found no symbol in the file, the button is greyed out and says why in its tooltip. The same list is `codeskimr syntax-errors` (`--json` for scripts). A snapshot written before this warning existed shows it only after its files are read again (a full scan is enough).

### Ambiguous places in the summary

If places match several symbols (warning `RES-301`), the summary adds a second line with their share of all places that refer to a symbol and the five names that are ambiguous most often; `--json` has `share_per_mille` and `names` at the warning. A scan that keeps the count of untouched files (`--watch`, small changes) does not read those places and then shows the count only.

The tab "Scan" names the number of these places in a line below the result. The button "Show the places" opens a list with the file, the line, the symbol that holds the place and the possible targets. The list is made from the stored references when it opens, sorts by every column and shows at most 500 places; if there are more, a note below says how many there are in all. While a scan runs the button is greyed out.

### Run time in the output

`scan --json` reports `cpu_seconds` (CPU time of all threads) and `pack_load_seconds` (time spent loading language packs, which `seconds` leaves out) next to `seconds`.

## Layers

CodeSkimr shows your architecture as **layers**. You declare them in the file `.codeskimr.toml` in the root of the scanned folder:

```toml
[[layers]]
name = "Domain"
namespaces = ["Shop.Domain"]

[[layers]]
name = "Application"
namespaces = ["Shop.Application"]

[[layers]]
name = "Infrastructure"
namespaces = ["Shop.Infrastructure", "Shop.Data"]
```

`namespaces` are qualified-name prefixes; the separator is `.` or `::`. A name belongs to the first layer whose prefix matches. The very same namespace may stand in one layer only: saving two layers with it (editor, `layers.set`, `edit_architecture`) is refused with `CFG-101`; a file that has it already is still read (the first layer owns the name), and the editor lets you save only after the duplicate is gone. A namespace below that of another layer (`Shop` in one, `Shop.Data` in another) stays allowed as an exception. List outer layers first: the dependency map draws them on top, one row per layer. Layers apply at the next scan. A layer may also list the layers it is allowed to depend on: `may_use = ["Domain"]`. A dependency on a layer that is not listed counts as a violation on the [dependency map](dependency-map.md). Without `may_use` a layer has no limit; an empty list means it may use no other layer; an unknown layer name is refused with `CFG-101`. Without layers the explorer groups everything under an empty layer and the map is empty.

**Rust:** The names of Rust symbols start with the name of their package (Cargo `name`, `-` written as `_`) and not with the folders above it: `packages/domain/src/access.rs` in the package `shop_domain` gives `shop_domain::access::Permission`, a test in `packages/domain/tests/glob.rs` gives `shop_domain::tests::glob`. A layer therefore lists the packages (`namespaces = ["shop_domain", "shop_application"]`), not their folders. A prefix stops at a separator: `shop` owns `shop::x` but not `shop_domain`, so every package has to be listed. Files outside every package (no `Cargo.toml`) keep the names of their folders. **After updating to this version:** the first scan of a Rust project is a full scan (the naming rules changed). Layers and rules that name folders (`crates::domain`) own nothing afterwards and have to be rewritten to the package names; until then the layers page shows those names as "without owner". Annotations and instructions about symbols and modules are moved to the new names by the first scan itself; the held state of the rules (`.codeskimr-baseline.toml`) is read with the new names when it is judged, the file stays as it is. A comparison with a snapshot from before stops with `CMP-301`.

### When the names are from an older version

After an update the program may name code differently than the version that made the last scan (for example Rust code by the name of its package). Until the next full scan the stored names are the old ones, so layers and rules can show many names without a layer. Then the explorer and the page Layers show a note with the button "Run a full scan". It starts a full scan; afterwards the note is gone. An older program of the same schema refuses to scan a project that a newer one scanned last (error `STO-303`).

### Setting layers in the UI

![The screen "Layers"](../../screenshots/rules-editor/ui-layers-screen-petrol.png)

You do not have to write the file by hand. The screen **Layers** (left bar; also through the hint in the explorer and on the empty dependency map) shows the namespaces of the last scan as a tree.

1. Tick the namespaces that belong together. A tick counts with everything below it. A namespace that a layer has already is greyed out and locked; take it out of that layer first if it should go to another.
2. Name the layer and create it.
3. Reordering, renaming and taking namespaces out is done in the list on the right.
4. **Save and scan again** writes the `[[layers]]` blocks into the `.codeskimr.toml` of your project folder and scans the project again. After that the layers apply.

What happens, and what you should know:

- Only the `[[layers]]` blocks are replaced. Everything else in the file stays, and so does `may_use` for layers of the same name. Comments inside the old blocks are lost.
- For a Git project, CodeSkimr saves the layers in a local project file in its own data folder. A `.codeskimr.toml` in the repository is ignored; the project page points this out when the repository has one and offers the button "Take over the repository file". The button copies the file once into the local project file and scans the project again; if the project has a local file already, it takes over nothing.
- What each layer may use (`may_use`) is set on the screen **Rules**, see [Rules](rules.md).
- If you leave the screen with an unsaved draft, it is kept: when you come back to the same project and the file has not changed, the draft is back (with a note). Another project, a changed file or reloading the page drops it.
- If the file holds the layers as an inline array (`layers = [ ... ]`), the editor cannot replace them and reports `CFG-109`. Write them as `[[layers]]` blocks then.

### Letting CodeSkimr suggest layers

![The window "Suggest layers"](../../screenshots/layers-suggest/layers-suggest-petrol.png)

If you do not know where to start, press **Suggest from dependencies** on the screen **Layers**. CodeSkimr looks at which namespaces use which, and proposes layers from that:

- A namespace that uses nothing is in the lowest layer, a namespace that uses only that layer is in the next one, and so on.
- Dependencies that go in a circle are set aside first.
- If there are too many layers, the ones with the fewest references between them are merged (at most six, setting `graph.suggest_max_layers`).
- The layers are named `layer-1` (the lowest, used by most), `layer-2` and so on. CodeSkimr cannot know what they mean, so rename them.

The window shows the layers with what each may use and the text that would go into the file.

- Rows with a warning are layers that have a reference to a _higher_ layer. After saving, the dependency map would report these as violations, so check them (the circle that was set aside is usually the cause).
- Namespaces that nothing touches get no layer.
- **Nothing is saved by looking.**
- **Take over into the editor** puts the layers into the editor of the screen, where you rename and correct them before **Save and scan again**.
- **Write into .codeskimr.toml** replaces the layers of the file at once (with `may_use`) and scans again.

The console does the same: `codeskimr layers suggest` prints the proposal, `--write` writes it (`codeskimr layers suggest --help` lists the options).

## Scope of a project

A project can leave out languages and folders. With no entries everything is covered; new languages and folders are included automatically. A folder that is left out takes everything below it with it. A change applies from the next scan; files that leave the scope then count as removed files. Folders that `.gitignore` or `excluded_folders` already hide are not offered in the overview. An invalid scope is refused with `PRJ-103`.

### Setting the scope in the browser

In the tab **Scope** you see the languages as chips and the folders as a tree, with file counts.

- The search field above the tree shows only the folders whose path matches all the words you type. The hits are marked, and the folders above them stay visible.
- The arrow in front of a folder folds it shut and open again; "Collapse all" and "Expand all" do that for the whole tree.
- A folder with a project file (`package.json`, `Cargo.toml`, `.sln`) carries the note "Level 2". It uses the exact check in the same project, so a project of its own is not needed for that.
- As soon as you change something, a box shows what disappears with the next scan. "Save & rescan" saves and starts the scan.
- A choice that is not saved is kept for the project even if you switch tabs. The tab "Scope" then shows a dot with the tooltip "Unsaved changes".
- A scan always uses the saved scope, so "New scan" asks first: **Save and scan**, **Scan without the changes** or **Cancel**.
- If you enter a folder in the window "New project" that already lies inside a project, a hint says so. You can cover it in that project (the default) or still add it as a project of its own. Loading the same code twice into two projects stays allowed.

### Setting the scope on the console

`codeskimr scope <project>` shows the scope with the file counts. These options change it:

| Option                                  | Effect                                 |
| --------------------------------------- | -------------------------------------- |
| `--without-language`, `--with-language` | leave a language out or cover it again |
| `--without-folder`, `--with-folder`     | leave a folder out or cover it again   |
| `--reset`                               | reset the scope                        |

### Header files (`.h`)

Files ending in `.h` belong to C, unless the project has C++ files (`.cpp`, `.cc`, `.cxx`, `.hpp`, `.hh`, `.hxx`) and no `.c` files: then the scan reads them as C++. A project with both languages keeps reading `.h` as C. If the scope leaves out the language that `.h` gets by this rule, the headers are missing from the result.

To decide it yourself, set `header_language` under `[scan]` in the `.codeskimr.toml` of the project:

```toml
[scan]
header_language = "cpp"
```

Possible values are `"c"`, `"cpp"` and the default `"auto"` (the rule above). A value that names no language that can read `.h` is ignored and noted in the log. The setting applies to the whole project from the next scan, and the headers are read again if it changes the language.

In the app, `scan.header_language` is under **Parameters** in the settings: **Change** opens a dropdown with "Automatic, by the project", "C" and "C++". A value from the app holds for all projects; the `.codeskimr.toml` of a project wins over it.

## Looking at scans and snapshots

The tab **Scan** has two lists.

- **Recent scans** shows the newest runs (how many is a setting of the project) with the time, the kind, the duration, the files changed and the result, and which version of the program made the scan and who started it (the browser, the console, watch mode or an agent); a scan from an older version shows a dash. A scan that changed something makes a new snapshot, a scan that found nothing changed confirms the newest one.
- **Stored snapshots** shows what is kept. Like "Last scans" and "Scans of other programs" the list shows at most five rows at once; you reach the others with the scrollbar of the table, and the head stays in place. The ticks in front of the rows select snapshots: two or more can be compared with "Compare selected": the oldest is the base and all newer ones form one target, so you also see symbols that were only there in between (all three views work with it; in the head of the view "Change" a timeline shows all chosen snapshots in the order of time with their number, and "Change selection" leads back to this list), any number can be deleted with "Delete selected" after a question in a window of its own. The newest snapshot cannot be deleted, and an agent cannot delete snapshots. The file gets smaller only through "Shrink file". If the file of a project is larger than the warning limit (parameter `snapshots.warn_size_mb`, 2048 MB by default), the tab "Scan" warns with the size and the limit. The columns Branch, Commit and Tag say where in the history of the repository each snapshot was taken; a project from a folder shows them too if the folder has a `.git` folder. They stay empty for a folder without Git, for a detached `HEAD` (no branch) and for a commit without a tag. CodeSkimr only reads these names and changes nothing in the repository. A row folds open to the languages, the scans that made and confirmed the snapshot and the time per step of saving. The version of the program that made the snapshot appears as a yellow tag when it is not the running one, because its results can differ from a new scan. With the switch "Only in between" in the filter row of the view "Change" you can list, for several newer snapshots, only the symbols that an older one of them alone has.

Tick two snapshots and press "Compare selected" to compare them in the view "Change"; "Compare with current" does the same for one snapshot.

Above the list, **"Change since"** names the base by a tag, a commit (whole or the start of its hash, at least seven characters) or a branch. The field suggests the tags, commits and branches of the stored snapshots; you can also type a name that was never scanned. "Show change" opens the view "Change" with the snapshot of the newest scan that read that state as the base and the current snapshot as the target. A state that no scan read is not guessed: the notice says so and offers **"Scan the base first"** (for a person who may start scans) or **"Choose another state"**. The scan runs in a work folder of its own, takes about as long as a first full scan, shows its progress with a **"Stop"** button and, when it is done, says which commit it read with the buttons **"Show change"** and **"Delete base scans"**. Such a base scan appears only in the comparison and in the list **Stored snapshots**, marked **"Base"**; at most three are kept, and **"Delete base scans"** above the list removes them all. The history, the trends and the explorer stay as they are. A commit start that fits several commits asks for more characters. CodeSkimr finds the start of a hash only if the clone of the project already has the commit; it cannot ask the remote for a commit by the start of its hash. For a commit that the clone lacks, give the whole hash, a tag or a branch. On the command line, `codeskimr change --base tag:v1.0` (also `commit:` and `branch:`) does the same.

## ABAP projects (abapGit)

CodeSkimr reads ABAP from **abapGit** repositories: a folder or a Git repository that has the file `.abapgit.xml` in its root and the objects as files below its starting folder. Add it like any other project; nothing extra has to be set up. ABAP is a language of the _basic tier_: classes, interfaces, methods, functions, forms and modules with position, size, lines of code and complexity, and calls by name. It has no documentation comments and no visibility, and its usages are less exact than those of the full tier (see [Overview](index.md)).

![The window "New project" recognises an abapGit repository](../../screenshots/abapgit/abapgit-new-project-petrol.png)

- **Before you add it.** When the folder you type in the window "New project" has an `.abapgit.xml`, a hint says that it is an abapGit repository, how many objects and packages it holds, below which folder and with which folder logic. The hint blocks nothing; it does not appear for a Git address.
- **What is read from `.abapgit.xml`.** `STARTING_FOLDER` (default `/src/`) is the folder below which the objects lie, and `FOLDER_LOGIC` (`PREFIX` or `FULL`) tells how the package of an object follows from its folder. Without readable settings the defaults apply, and the card says so.
- **Which files count.** A file is named `<object>.<type>.<part>.abap`, such as `zcl_a.clas.abap`, `zif_a.intf.abap` or `zlog.fugr.saplzlog.abap`. The `.abap` files are code. The `.xml` files are metadata and are not read as a language. `*.testclasses.abap` are the local test classes and count as test files.
- **Names are lower case.** ABAP does not tell cases apart, so CodeSkimr writes all names in lower case, as abapGit does in the file names. Methods are written `zcl_box=>run`.

![The tab "Scope" with the card of the abapGit repository](../../screenshots/abapgit/abapgit-scope-petrol.png)

The card at the top of the tab **Scope** names the starting folder, the folder logic, the number of packages and of files with source, and the objects by type (`CLAS`, `INTF`, `PROG` and so on) with their number. It also says what ABAP does not do yet.

![The explorer shows the packages of the repository](../../screenshots/abapgit/abapgit-explorer-petrol.png)

In the explorer the first level of the tree are the **packages** (the folders of the files below the starting folder, so `src/zfoo/zbar` is the package `zfoo.zbar`), then class or interface, then method. A file directly in the starting folder belongs to a package without a name. Only the explorer shows the folders as packages; the dependency map, the layers and the rules still use the qualified names.

**What is not found yet.** References are found by name only: `PERFORM name`, `CALL METHOD x=>name` and `name( ... )`. `CALL FUNCTION 'NAME'`, `SUBMIT` and `INCLUDE` are not found, and nothing is resolved through types. A usage list of an ABAP symbol can therefore be incomplete.

![A folder with ABAP files but without .abapgit.xml](../../screenshots/abapgit/abapgit-missed-petrol.png)

If a folder has ABAP files but no `.abapgit.xml` (and no objects below `src/`), the tab **Scope** says that no abapGit layout was recognised. The files are read as usual and the explorer shows the folder of each file as its package, but the starting folder and the folder logic are not applied.

## Snapshots and the size of the file

Every full scan writes a whole copy of the facts into the file of the project. The file grows with the number of snapshots it holds (a large project takes several gigabytes per copy).

### Who deletes snapshots

No number limits the snapshots: CodeSkimr never deletes a snapshot by itself. Every snapshot stays until you delete it in the list **Stored snapshots** of the tab **Scan** (tick the rows, then **Delete selected**). The newest snapshot cannot be deleted. A number of snapshots that an older version stored (`snapshots.retention_count`, `snapshots.retention_max` or a number of one project) is ignored and deletes nothing.

- If the file of a project is larger than `snapshots.warn_size_mb` (2048 MB by default), the tab **Scan** warns with the size and the limit.
- In the tab **Scan** the button **Settings** (next to **New scan**) opens a window with the section **Last scans and snapshots**. On the console use `codeskimr retention`.
- The list of **Last scans** keeps the newest scans of the project, `scans.recent_count` of them (5 by default), and never more, also when a scan changed something. The snapshots do not depend on it. You set the number in the same window (**Keep this many last scans in the list**) or with `codeskimr retention --recent N`. It saves at once and the next scan shortens the list.

### Releases

A release is a snapshot that has a name, for example `v2.3.0`. You make one when a version is finished, and you can compare it later with another release, with a snapshot or with several snapshots. A release is not a copy: it is the whole state of the project at that scan, and it stays until you delete it by hand.

![The list of releases in the tab Scan](../../screenshots/release-scans/releases-petrol.png)

- **Make a release from a snapshot.** In the list **Stored snapshots** press **Make release** in the row, type the name and, if you like, a note. This is quick, but only right if that snapshot was a full scan of the state you mean; the dialog warns when it was an incremental one.
- **Scan a release.** **Create release scan** in the tab **Scan** scans the whole current state again and names the result. This is the recommended way. If your project is a Git repository, the dialog suggests the tag of the scanned commit as the name.
- **Names are unique** in a project. A name that another snapshot has is refused before a scan starts.
- **Compare.** In the list **Releases**, **Compare** opens the view **Change** with the release as the target and the release before it as the base. In the view **Change** the selectors for base and target show a group **Releases** above the group **Snapshots**, and a release is a diamond in the timeline. With several snapshots against one release, the oldest ticked state is the base, as with snapshots.
- **Take name off** turns the release into an ordinary snapshot again; the snapshot stays.
- **Delete** asks for the name: type it exactly and the button turns on. The snapshot list of **Stored snapshots** never deletes a release. The newest snapshot cannot be deleted, also not as a release; take its name off instead.
- **On the console** `codeskimr change --base release:v2.3.0` (and `compare`) takes a release as the older state, like `tag:`, `commit:` and `branch:`. Agents give `since: "release:v2.3.0"` to `impact_of_diff`. Naming and deleting releases is not possible for agents.

### Shrinking the file

Deleted snapshots leave free room inside the file, which the next scans use again. The file itself does not get smaller.

**Shrink file** in the storage usage of the database (project page, card **Database**), or `codeskimr compact`, writes the file anew without the free room. It needs free disk space of about twice the used room plus 1 GiB and cannot run while a scan of the project runs.

After every scan CodeSkimr also cuts the write log next to the file (the `-wal` file), so that it does not stay large.

### Looking at it on the console

| Command                         | Shows                                                                                                                                                                                                                                                                                                                                                          |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `codeskimr snapshots [project]` | the snapshots that are kept, newest first, with the id (the number `codeskimr change --base` and `--target` take), the time, the kind, the files and symbols, how many scans confirmed it, the commit, the branch and the tag, and below each the languages and the time of each step of saving. `--json` gives the same as the REST command `snapshots.list`. |
| `codeskimr db-sizes [project]`  | what the dialog "Storage usage" shows: how much of the file is used and free, then every table and index with its size, its unused room and its cells, the largest first. It reads every page, so it takes minutes for a large file.                                                                                                                           |

## Files with syntax errors

The page **Syntax errors** (item in the left bar) lists the files that the parser of the newest snapshot read with errors (`PRS-103`). Symbols and usages after the error may be missing; the rest of the project is scanned completely.

A known limit of the TypeScript and TSX grammar: it does not read `import(...)` in the type arguments of a call (`f<typeof import("./c")>()`, `f<import("./c").T>()`) and reports a syntax error there although the code is valid. The file stays in the result; only symbols after that place may be missing. Workaround: make a type alias (`type C = typeof import("./c");`) and use it as the type argument.

Each row shows:

- file, language, lines and the first symbol,
- the **problem**: the line, the text "Expected `x`" or "Unexpected `x`" (the tooltip adds the column) and the line of code with the syntax colours.

More about the page:

- A file with more problems has a chip "+n" that shows or hides the others the scan kept.
- For a scan from before the problems were kept the row says that the place is not stored; a new scan of the file shows it.
- The button at the end of a row (a narrow column) opens the file in the editor of the settings at the line of the first problem. The name of the first symbol opens it in the explorer.
- On the console `codeskimr syntax-errors` shows the same.

## While a scan runs

A scan of a project, whether it runs in the browser, in a console, in watch mode or through an agent, holds the project's database for a while. Meanwhile the buttons that write there are greyed out, and the tooltip says "Not possible while a scan is running.": adding, changing, deleting and ticking notes and tasks, marking a symbol as critical, dismissing alerts and renaming the project. Removing a project is off while a scan of another program runs. The statistics do not load meanwhile; the screen says so and loads by itself when the scan has ended. Everything that only reads, such as the explorer, the search and the usages, keeps working.

## When a scan ends while a view is open

The views you have open follow a scan by themselves, whether it ran in the browser, on the console or through an agent. What changed lights up briefly, so you see at a glance what the scan did, and nothing moves: no spacing, no alignment and no column width changes.

### How to open

There is nothing to open. It works in the explorer, the change view, the comparison of symbols, the statistics, the dependency map, the bridges, the drift, the rules and the usages. The switch is in "Settings", tab "Appearance", in the panel "Changes after a scan".

### Controls

- **Switch "Mark what a scan changed"**: on by default. Off, the views still read again, they only draw no marks. The choice is kept in this browser, like the theme.
- **A click on a marked item** takes its mark away.
- **Leaving the view** takes all its marks away, so that no other view seems to have missed the scan.
- **Open windows**: while a window is open, for example to edit a rule, the view waits and reads again when you close it.

### What you can read

| Question                                                | Answer                                                                                                      |
| ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| What does a green mark mean?                            | The item is new: a type, a code line, a box, a link or a row of a ranking.                                  |
| What does a yellow mark mean?                           | The item changed: other figures, other text.                                                                |
| What does a red, faded mark mean?                       | The item is gone. The explorer keeps removed types in their place until you leave the view.                 |
| Why does a whole view glow nowhere in particular?       | A scan that changed very many things marks none of them singly, so that marks stay meaningful.              |
| Why does the conventions page not read again by itself? | Its check is expensive. It says "Checked at …, before the last scan" when the files may have changed since. |

### Example

You work in the explorer while an agent scans the project through MCP. When the scan ends, the tree and the open code read again without a flash. A new class and the changed lines of the open method glow for a moment, a bar at the edge stays until you click the class or leave the view.
