# 0305 – Scan the base of a comparison in a work folder and keep it apart from the history

Status: accepted (concept for issue #1999; the product owner chose "now as a concept" and then accepted the ADR with the build in four packages on decision cards on 2026-12-28). Label `blueprint-change`, `security-sensitive`. Follows up ADR 0263 ("Änderung seit Basis") and ADR 0255 (a Git project is read in its clone).

## Context

"Change since a base" (ADR 0263, issues #1998 and #2115) names the base by a tag, a commit, a branch or a release. A name that no retained scan read is refused with `CMP-403`, and the message says "scan that state first". Today that means: check out the state yourself, scan, go back. A person who reviews an agent's branch against `v1.0` has to do this by hand, and a Git project has no working folder that may be changed at all (ADR 0255: the clone is read, and it is replaced by the next fetch).

Issue #1999 asks for "Basis zuerst scannen": CodeSkimr reads the state itself, in its own folder, stores it as a snapshot and then shows the comparison.

What the code gives us today:

- The newest snapshot of a project is the one with the highest id. About 30 queries of `crates/adapters/storage` (`MAX(id)`, `ORDER BY id DESC`) rely on this (newest, previous, trends, incremental baseline, naming rules, scan advice). A snapshot of an old commit stored as an ordinary snapshot would become "the newest": the next normal scan would be an incremental scan against an old state, trends would jump back, and the explorer would show old code.
- The snapshot flag `expired` (ADR 0179) cannot be reused: it hides a snapshot from every list, history and **comparison** (which a base snapshot must be offered to), and the queries for the newest do not filter it.
- `CommitText` (ADR 0291) already reads a file of a clone at a commit with hardened rules: isolated repository options, size and delta-chain limits, no links, no submodules, nothing written.
- The scan of a folder follows the rules of ADR 0252 (indexers in a sandbox) and reads the project file `.codeskimr.toml` of the folder it scans, which is foreign input for a repository (ADR 0255).

## Options

1. **A. A base snapshot in the project database, marked and kept apart.** One new column; every query that means "the history of the project" ignores marked snapshots; the comparison and the list of scans see them. Chosen.
2. **B. A separate database file for base scans**, attached for the comparison. Cleanest separation, but the comparison, the explorer queries and `resolve_base` all assume one database per project; every one of them would need two connections.
3. **C. Scan the base into a temporary database and throw it away after the comparison.** Nothing to keep apart, but the same base costs a full scan every time it is asked for, and the result cannot be shown again without that cost.
4. **D. Store it as an ordinary snapshot.** Rejected: it becomes the newest one (see Context).

## Decision

Option A, in these parts.

### 1. What starts it

- The Change view shows the button "Scan the base first" in the notice of `CMP-403` (mock 164), for a person with the right to scan. The console gets `codeskimr scan --base <tag|commit|branch>`. The same names as `since` are valid.
- **The command is a command of the UI and the console** with the permission `scan` and the proof of the UI (like the other scan commands). Its argument is a **name or a hex hash, never a path**: it is checked against the rules of a Git ref name (no leading `-`, no space, no `..`, no control character, at most the length of `consts`) before anything else happens. A request that names a path or a folder is refused.
- At most one base scan of a project runs at a time, and at most `compare.base_scan_per_hour` start per project and hour (default 6). A second request for the same commit while one runs joins the running job and starts nothing.
- **No new MCP tool and no new parameter in this step.** The tool list is at its limit (ADR 0241: the test caps it at 70 000 characters, about 68 500 are used). `verify_change` and `impact_of_diff` keep answering `CMP-403`; the text of the answer points to the interface and the console. A later parameter `base` of `rescan` is possible and needs its own decision.
- A release is a stored scan by definition and is never scanned here. If a normal scan of the commit exists, nothing is offered: `resolve_base` finds it, and it is preferred over a base scan of the same commit.

### 2. The work folder

- The tree of the base commit is **written by CodeSkimr itself** into `<data folder>/base-work/<hash of project id and commit>/`. It is neither a `git worktree` nor a checkout: both write into the clone (`.git/worktrees`, the index), which a clone that the next fetch replaces must not hold. No Git program is started to write it.
- The writer is **new code** in `adapters/source`, built on the reading rules of `CommitText`: isolated options, object size and delta chain checked before decoding, link, submodule and non-regular file are skipped, no attribute, filter or text conversion is looked at (so a `.gitattributes` of the base never reaches the program). Limits, all in `consts` and `config/default.toml`: files (`compare.base_scan_max_files`), bytes of the tree and of one file (`..._max_bytes`, `..._max_file_bytes`), depth (`..._max_depth`) and time (`compare.base_scan_max_seconds`). The free disk space must be at least twice the byte limit before the first byte is written. A tree over a limit stops with the new code `CMP-405`.
- **Every path is built from plain components** as in ADR 0256 B2, re-checked against the commit tree (a sub path is looked up in the tree of the commit, not only on the disk): no `..`, no root, no `.git` in any spelling, no backslash, no control character, no `:` (NTFS streams), no trailing dot or space, no reserved Windows name (`CON`, `NUL`, `COM1`, also with an extension), at most the maximum path length (260). Names that differ only by case or by Unicode form are a collision **on every system**: the second is skipped and counted, never written over the first. Every part is checked with `lstat` before it is written and no link is followed. The folder is created with the rights of the user only.
- **The writer never writes the project files** `.codeskimr.toml` and `.codeskimr-baseline.toml` (fixed names in `consts`), in no depth of the tree.
- For a sub project (ADR 0256) only its sub path is written.
- **Life of the folder.** It is deleted when the scan ends, whether it succeeded, failed or was cancelled, and by the removal of the project (`base-work/` of that project goes with the rest). The folder holds a lock file of the running job. The cleanup at start deletes only folders whose lock is free, so it never takes the folder of a scan of another process. The path is rebuilt from the ids, never taken from a request, and checked to lie under `base-work/`; the delete follows no link (`lstat` on every entry, a link is removed as a link). Files left after a crash are removed the same way at the next start.
- **Getting the old state into the clone.** The clone may be shallow or partial (ADR 0256 point 3), so a tag, branch or commit that the last fetch did not bring is not there. Then, and only then, the base scan fetches it: with a **fixed refspec built from the checked name** (`refs/tags/<name>`, `refs/heads/<name>` or the hash), into a namespace of its own (`refs/codeskimr/base/...`), never over an existing reference and never moving `HEAD`. The fetch uses the hardened loading of ADR 0256 point 3 and the lock of the clone, the login rules of ADR 0253 (the project's credential only, no system helper; for an SSH source nothing beyond what the normal fetch of the project does), the depth 1 of that commit, the sparse set of a sub project (nothing outside it is loaded), a time limit (`compare.base_fetch_seconds`) and a byte limit (`compare.base_fetch_max_bytes`). This changes the clone: it adds objects and one reference of CodeSkimr's namespace, which is what a fetch does, and the next normal fetch of the project replaces them. A folder source without a `.git` has no history: `CMP-405` with a note.

### 3. The scan

- It is a **full scan of the work folder** as a job of the scan queue (ADR 0223), one at a time with the other scans, with progress and the stop button. A cancelled scan stores nothing.
- **Level 2 runs only under the isolation that ADR 0252 requires for foreign code** (container, or a native sandbox): a base is exactly the kind of tree that is foreign (an agent's branch, an old tag). If the setting `level2.runtime` would run the indexers on the host without that isolation, the base scan **stops after level 1** and the notice says that usages come from level 1 only. No dependency is loaded and no project script is run in either case.
- **The project file of the base commit is ignored, by construction.** The scan is handed the current project file of the project (layers, rules, excludes) **by value** and never looks for one in the work folder; the writer does not write one (point 2). It is the only way to compare like with like, and it keeps the foreign file of an old commit out of the program (ADR 0255).
- The channel in the scan log stays what it is (ADR 0072): the button is `browser`, the console is `terminal`. That the scan is a base scan is told by the flag of point 4, never by a field of a request.
- Error texts and logs name the commit and the code, never a credential or an absolute path of the machine.

### 4. Where it is stored and what it is not

- **Migration 0077** adds `snapshots.base_only` (`INTEGER NOT NULL DEFAULT 0`, appended at the end of the migration array, schema version 76). A base snapshot has `base_only = 1`, its commit and the label that was asked for (tag, branch or commit).
- Every query that means the history of the project ignores `base_only = 1`: the newest and the previous snapshot, the incremental baseline, trends, hotspots, naming rules, scan advice, retention (ADR 0179), the watcher, the explorer, statistics, exports, reports, bridges and every analysis of the newest state.
- **The guard test covers more than `snapshots`.** It reads every SQL constant of every crate (also text put together from parts) that names `snapshots` **or a table with a column `snapshot_id`** (found from the schema, so a new table is covered at once) and fails when the query neither filters `base_only = 0`, nor joins `snapshots` with that filter, nor is on a short list of queries that must see base snapshots (the comparison base, the list of scans, the delete). Next to it a **behaviour test**: after a base scan the newest snapshot, the previous one, the trends, the explorer, the statistics and the export of the project are byte for byte what they were before.
- The comparison sees them: `resolve_base` finds the base snapshot like any other scan, and the answers of `scans.list` and `list_snapshots` carry a field `base_scan: true` for it. No other tool of MCP or REST offers it.
- **At most `compare.base_snapshots_kept` base snapshots are kept** per project (default 3, in `config/default.toml`). A fourth removes the oldest through the sweep of ADR 0179, which deletes the child rows of the snapshot too (a test counts them). The button "Delete base scans" on the page Scans removes them all.

### 5. What the comparison says

A base snapshot is a full scan with the naming rules of this program, so `CMP-301` cannot happen for it. The answer names the commit it read and says that the base was scanned by the program, today, with the current project file.

### 6. Mock

Mock 164 a, b, c (`codeskimr/mocks/basis-scan/` in the project files): the offer in the notice of `CMP-403`, the running scan with progress and "Stop", and the finished state.

### 7. Work packages

1. The tree writer with its limits and the work folder (`adapters/source`), with the security tests below.
2. Migration 0077, the flag, the guard test for the table `snapshots`, retention of at most three, `scans.list` mark. The guard for the tables with a column `snapshot_id` (`trend_points`, `file_trend`) and the behaviour test after a base scan belong to package 3, which writes no trend row for a base scan.
3. The scan job, `CMP-405`, `codeskimr scan --base`, cleanup at start.
4. The button and the running state in the Change view (mock 164), manual de and en.

## Consequences

- The history, the trends and every view of the newest state stay as they are; a base scan changes none of them.
- A base scan of a large project costs as much as its first full scan (minutes on vscode-main); the interface says so before it starts, and it can be stopped.
- Disk use grows by at most three more snapshots per project.
- An old program cannot open the database after the migration (`STO-301`), as with every migration.
- One more code: `CMP-405` (the tree cannot be read as a work folder: over a limit, no history, commit not found after the fetch).

## Security review

Canary and attack tests that the work packages must bring:

- **Writer (package 1):** a base tree with a link to a file outside, a link to a folder, a submodule, a file named `..`, a path with `.git` in the spelling of Windows (`GIT~1`, trailing dot or space), an NTFS stream (`a.txt:stream`), `CON.txt`, a path over 260 characters, two names that differ only by case and two that differ only by Unicode form, a tree with more files, bytes, depth or time than the limits, a single file over its limit, a pack with a delta bomb (as `pack_tests.rs`), a project file `.codeskimr.toml` and `.codeskimr-baseline.toml` at the root and in a sub folder (never written), a `.gitattributes` (never read), a sub path that is a link in the tree. The work folder is never inside the clone or the project folder.
- **Scan (package 3):** a project file in the base commit with other layers and excludes does not change the result; a secret in a base file is masked like in a normal scan; with the setting that would run indexers on the host without isolation, the scan stops after level 1 and says so; a cancelled scan, a failed scan and a removed project leave no folder behind; a leftover folder with a running lock is not deleted by the cleanup; two requests for one commit run one job; a request that names a path, a folder, `-x`, a name with `..` or an unknown shape is refused; a canary credential and an absolute path never appear in an error text or a log line.
- **Fetch (package 3):** a hostile name cannot form another refspec; an existing reference and `HEAD` are never moved; the byte and time limits stop the fetch; nothing outside the sparse set of a sub project is loaded.
- **Storage (package 2):** the guard test and the behaviour test of point 4, and the deletion of the child rows.

## Addendum (package 3c, fetch)

- **Sparse set.** The fetch loads the objects of the one commit at depth 1, whole; a sub project's sparse set limits what is **written** (the work folder holds only the sub path, point 2), not what is fetched, as with the normal fetch of a sub project (ADR 0256 point 3). The byte limit `compare.base_fetch_max_bytes` bounds what a fetch may load. A partial fetch that leaves out the objects outside the sub path is a later improvement. The security review sentence above reads "nothing outside the sparse set is written" for this reason.
- **Failure leaves nothing.** A fetch that hits a limit, is refused or is cancelled deletes the reference it wrote and the pack files it added, so a second try fetches again and meets the limits again. The limits are checked every 200 ms and after the transfer, so the byte limit is a soft limit by at most one poll.
- **Count.** A start that has to fetch is counted (`compare.base_scan_per_hour`) before the network is used, once per start.
- **Name not on the remote.** A name the remote does not have gives `CMP-403`, like a name the clone does not have; only a fetch that hit a limit gives `CMP-407`. The start of a hash cannot be asked for and is `CMP-403` when the clone lacks it.
- **Stop.** The stop button does not reach the fetch yet (it ends at its time limit); the job exists only after the fetch.

