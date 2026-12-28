# 0305 – Scan the base of a comparison in a work folder and keep it apart from the history

Status: proposed (concept for issue #1999; the product owner chose "now as a concept" on a decision card on 2026-12-28; acceptance by a card is open). Label `blueprint-change`, `security-sensitive`. Follows up ADR 0263 ("Änderung seit Basis") and ADR 0255 (a Git project is read in its clone).

## Context

"Change since a base" (ADR 0263, issues #1998 and #2115) names the base by a tag, a commit, a branch or a release. A name that no retained scan read is refused with `CMP-403`, and the message says "scan that state first". Today that means: check out the state yourself, scan, go back. A person who reviews an agent's branch against `v1.0` has to do this by hand, and a Git project has no working folder that may be changed at all (ADR 0255: the clone is only read).

Issue #1999 asks for "Basis zuerst scannen": CodeSkimr reads the state itself, in its own folder, stores it as a snapshot and then shows the comparison.

What the code gives us today:

- The newest snapshot of a project is the one with the highest id. About 24 queries of `crates/adapters/storage` rely on this (newest, previous, trends, incremental baseline, naming rules, scan advice). A snapshot of an old commit stored as an ordinary snapshot would become "the newest": the next normal scan would be an incremental scan against an old state, trends would jump back, and the explorer would show old code.
- The snapshot flag `expired` (ADR 0179) hides a snapshot only from retention, not from these queries.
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
- **No new MCP tool and no new parameter in this step.** The tool list is at its limit (ADR 0241). `verify_change` and `impact_of_diff` keep answering `CMP-403`; the text of the answer points to the interface and the console. An agent that may scan can call the console. A later parameter `base` of `rescan` is possible and needs its own decision.
- A release is a stored scan by definition and is never scanned here.

### 2. The work folder

- The tree of the base commit is **written by CodeSkimr itself** into `<data folder>/base-work/<project id>/<commit>/`. It is neither a `git worktree` nor a checkout: both write into the clone (`.git/worktrees`, the index), which ADR 0255 forbids. No Git program is started.
- The writer is the reader of `CommitText` extended to walk a tree. It keeps all its rules (isolated options, object size and delta chain checked before decoding, link, submodule and non-regular file are skipped, nothing is filtered or converted). New limits, all in `consts`: the number of files, the sum of bytes and the depth of the tree (`compare.base_scan_max_files`, `..._max_bytes`, `..._max_depth`); a tree over a limit stops with the new code `CMP-405` and writes nothing more.
- **Every path is built from plain components** as in ADR 0256 B2: no `..`, no root, no `.git` in any spelling, no reserved Windows name, no backslash, no control character, at most the maximum length. Names that differ only by case or by Unicode form are a collision: the second is skipped and counted, never written over the first. Every part is checked with `lstat` before it is written and no link is followed. The folder is created with the rights of the user only.
- For a sub project (ADR 0256) only its sub path is written.
- The folder is **deleted when the scan ends**, whether it succeeded, failed or was cancelled, and leftovers are removed at the next start (as the probe clone of ADR 0256 point 3). Only the folder of this scan is deleted: the path is rebuilt from the ids and checked to lie under `base-work/`, never taken from a request.
- The commit must be in the clone. A tag or branch that the last fetch did not bring is fetched first by the normal fetch of the project (login rules of ADR 0253, the project's credential only). A folder source without a `.git` has no history: `CMP-405` with a note.

### 3. The scan

- It is a **full scan of the work folder**, levels 1 and 2, as a job of the scan queue (ADR 0223), one at a time with the other scans, with progress and the stop button. A cancelled scan stores nothing.
- **The project file of the base commit is ignored.** The scan uses the current project file of the project (layers, rules, excludes). It is the only way to compare like with like, and it keeps the foreign file of an old commit out of the program (ADR 0255).
- The channel in the scan log stays what it is (ADR 0072): the button is `browser`, the console is `terminal`. That the scan is a base scan is told by the flag of point 4, never by a field of a request.

### 4. Where it is stored and what it is not

- **Migration 0076** adds `snapshots.base_only` (`INTEGER NOT NULL DEFAULT 0`, appended at the end of the migration array, schema version 75). A base snapshot has `base_only = 1`, its commit and the label that was asked for (tag, branch or commit).
- Every query that means the history of the project ignores `base_only = 1`: the newest and the previous snapshot, the incremental baseline, trends, hotspots, naming rules, scan advice, retention (ADR 0179), the watcher, the explorer and every analysis of the newest state. **A guard test** reads all SQL constants of the storage crate and fails when a query on `snapshots` neither filters `base_only` nor is on a short list of queries that must see them (the comparison base, the list of scans, the delete). A new query cannot forget the flag unnoticed.
- The comparison sees them: `resolve_base` finds the base snapshot like any other scan, and `scans.list` shows it with the mark "base scan".
- **At most `compare.base_snapshots_kept` base snapshots are kept** per project (default 3, in `config/default.toml`). A fourth removes the oldest through the sweep of ADR 0179. The button "Delete base scans" on the page Scans removes them all.

### 5. What the comparison says

A base snapshot is a full scan with the naming rules of this program, so `CMP-301` cannot happen for it. The answer names the commit it read and says that the base was scanned by the program, today, with the current project file.

### 6. Mock

Mock 164 a, b, c (`codeskimr/mocks/basis-scan/` in the project files): the offer in the notice of `CMP-403`, the running scan with progress and "Stop", and the finished state.

### 7. Work packages

1. The tree writer with its limits and the work folder (`adapters/source`), with the security tests below.
2. Migration 0076, the flag, the guard test, retention of at most three, `scans.list` mark.
3. The scan job, `CMP-405`, `codeskimr scan --base`, cleanup at start.
4. The button and the running state in the Change view (mock 164), manual de and en.

## Consequences

- The history, the trends and every view of the newest state stay as they are; a base scan changes none of them.
- A base scan of a large project costs as much as its first full scan (minutes on vscode-main); the interface says so before it starts, and it can be stopped.
- Disk use grows by at most three more snapshots per project.
- An old program cannot open the database after the migration (`STO-301`), as with every migration.
- One more code: `CMP-405` (the tree cannot be read as a work folder: over a limit, no history, commit not found after the fetch).

## Security review

Canary and attack tests that package 1 and 3 must bring: a base tree with a link to a file outside, a link to a folder, a submodule, a file named `..`, a path with `.git` in the spelling of Windows (`GIT~1`, trailing dot), two names that differ only by case, a tree with more files, bytes or depth than the limits, and a pack with a delta bomb (as `pack_tests.rs`); a secret in a base file that is masked like in a normal scan; a project file in the base commit that is never read; a cancelled scan and a failed scan that leave no folder behind; a request that names a path or a folder instead of an id is refused. The work folder is never inside the clone or the project folder.
