# 0315 – "Work in progress" is an area of its own for the branches and folders agents work on

Status: accepted (the product owner asked on 2026-12-30 to separate "Change", which looks back between snapshots and releases, from an area that shows what an agent is working on now, chose the name "Work in progress" ("Laufende Arbeit") and the icon "pulse", and asked for the build to start, and accepted the ADR on a decision card on 2026-12-30). Label `blueprint-change`, `security-sensitive`. Follows up ADR 0291 (a review guides a person through a change), ADR 0305 (base scans) and ADR 0295 (MCP tool switches).

The concept and the mocks 171 to 178 (dark theme) are kept in the project files of the product owner, not in this repository. In short: a list of the pieces of work (one row per branch or folder with phase and review state), a page per work with the tabs Task, Changes, Review and History, and settings for the followed sources.

## Context

ADR 0291 gave the Change view a tab "Review": risk levels, ticks, "changed again". It answers "what is different between two snapshots or releases". A person who reviews what an agent is doing now asks another question: what is this agent working on, does it match the task, and what came back since I looked. Checked on main (2724a21):

- A Git project reads **one branch** (`ProjectSource::Git { url, branch, credential }`). Other states are read only by base scans (ADR 0305): fetched into `refs/codeskimr/base/...`, written to a work folder by CodeSkimr itself, scanned, stored with `snapshots.base_only = 1`, at most `compare.base_snapshots_kept` (3) per project. A base scan is made for one state on request, not for following a branch.
- The server of the UI does not watch folders; only `codeskimr scan --watch` does.
- `refs.rs` reads only a repository whose `.git` is a folder of its own: no link, no worktree. A folder that is a Git worktree is scanned as a folder, its branch and commit stay unknown.
- A review (`review`, `review_item`) is bound to snapshot ids (`ReviewScope.base`, `targets`) and survives deleted snapshots only through the symbol keys and hashes of its items.
- The MCP tool list is near its cap (ADR 0241, 70 000 characters). MCP runs in the app on the person's PC; an agent in a cloud container cannot reach it (project rule: no CodeSkimr queries in a container).

## Options

1. **A. A tab "Work" in the Change view.** Rejected by the product owner: it mixes two questions, and a running branch has no end that a release has.
2. **B. An area of its own, "Work in progress", with one entry per branch or folder.** Chosen.
3. **C. Treat every agent branch as a project of its own.** Rejected: it copies settings, layers and rules per branch and makes the comparison against `main` impossible.

## Decision

### 1. The area and what stays

- A new menu entry "Work in progress" (icon: the pulse, path `M3 12h4l3-8 4 16 3-8h4`, viewBox 24), route `/work`. The tab "Review" **stays** in the Change view for releases and snapshots (mock 178). The review view (queue, detail, objecting) is **one component** used by both; it hangs on a review, whether or not the review belongs to a piece of work. No existing review is migrated or moved.
- The menu entry is switched on only when the area is usable (setting `work.enabled`, default off until the packages 2 to 4 are on main). Nothing half built is shown on main.
- Texts in `locales/de` and `locales/en`; the German name is "Laufende Arbeit".

### 2. A piece of work

A **work** is one of two things:

- a **branch** of a Git project that matches a configured pattern (default `claude/*`), or
- a **folder** on this machine that the person adds as a source.

A work has a phase (plan, work, review, done; "dropped" for a branch that is deleted without a merge), a task text, a fork point and the newest **work state**. Table `agent_work` (migration appended at the end of the array): project, kind (`branch`, `folder`), name, phase, fork commit, task text, task source, created, updated, merged. The task text is **text of the agent or of a person**: it is shown as plain text marked "not trusted", never executed and never put into an AI prompt.

### 3. Reading a branch (packages 2)

- A poll (`work.poll_seconds`, default 60, at least 15) lists the refs of the remote that match the pattern and fetches only tips that changed. It reuses the hardened fetch of ADR 0256 and 0305: a fixed refspec built from the checked name into `refs/codeskimr/work/<id>/...`, never over an existing reference, never moving `HEAD`, limits in bytes and seconds, no program started. The pattern is a plain glob over ref names, checked against the rules of a Git ref name.
- **Limits of the poll.** The list of refs offered by the remote is read up to `work.max_refs` (default 2 000 refs) and `work.max_ref_list_bytes` (default 1 MiB); more is a failure of the poll (`WRK-`), not a cut list. The fetch of a tip is shallow with `work.fetch_depth` (default 50, at most 200) and loads at most `work.fetch_max_bytes` (default 256 MiB) and runs at most `work.fetch_seconds` (default 120); a tip whose fork point lies deeper gets the fallback below, said in the view. At most `work.max_branches` (default 10) branches are followed per project and at most `work.scans_per_hour` (default 30) work states are scanned per project and hour. **For the whole machine** at most `work.machine_polls_parallel` (default 2) polls run at the same time and at most `work.machine_scans_per_hour` (default 60) work states are scanned over all projects. A branch beyond a limit is listed as "not followed".
- **Backoff.** After a failed poll (network, login, limit) the interval of that project doubles up to one hour and returns to `work.poll_seconds` after a success. A refused login stops the polling of that source until the person acts, so a remote with credentials is not asked every minute.
- A **work state** is a full scan of the tip, written into a work folder by the writer of ADR 0305 and scanned under its rules: **level 2 only under the isolation of ADR 0252; where the machine has none (for example macOS, where ADR 0252 adds nothing), a work state gets level 1 only and the view says so, never a silent fall back to a run without isolation**, the project file of the branch is ignored, one scan at a time in the scan queue (ADR 0223). A new push while a scan runs replaces the waiting request; a running scan is not cancelled.
- The **fork point** is the merge base of the tip and the branch of the project. If it cannot be computed within the hardened options, the tip of the project branch at the first state is used and the view says so. A work state is compared with the fork point, not with the tip of `main`; when `main` moved, the view says how many commits and whether any of them touch symbols of the work.
- **Folders** are watched by the watcher of ADR 0029, started by the server for sources of kind `folder` (a person can switch each source off). Rule for a folder source: it must exist, must not lie inside the data folder of the program, must not be a link, must lie under a root that the settings allow (`work.folder_roots`; empty means no folder source) and the watcher never follows a link out of it; otherwise `WRK-` "source folder not allowed". The wait is `source.watch_debounce_ms` as today; level 2 does not run, usages are provisional. Detecting a Git worktree is **not** part of this ADR (see "Not decided here").
- **Merge detection:** the tip is contained in the project branch, or the branch is gone and its name or task appears in a squash commit message of the project branch since the fork point (a hint only: the message is a cleaned foreign string, it is never taken as a command, and it never moves a work to the phase "done" by itself; only the person marks a work as done, or the tip is contained in the project branch). A branch that is gone without either is "dropped".

### 4. Storage and retention

- A work state is a snapshot with `base_only = 1` and a new column `snapshots.work_id` (nullable, foreign key to `agent_work`), so every guard of ADR 0305 applies at once: history, trends, newest and previous snapshot, retention, explorer and exports ignore it. The guard test lists `work_id` as a column that makes a query a candidate.
- Retention is its own: `work.states_kept` per work (default 5), and `work.keep_days_after_merge` (default 30) after the merge or drop. The sweep deletes states, never the review or the task text. `compare.base_snapshots_kept` is unchanged and counts only base scans.
- A review gets `work_id` (nullable) and the flag `follows_work`: its target is the newest work state. Items keep their symbol key and hashes, so they survive deleted states.

### 5. Task against result, "since you looked", objecting (packages 4 and 5)

- **Task against result:** the changed symbols of the newest work state against the task text (allowed modules, expected symbols; read from the optional file `.codeskimr/task.md` of the branch tip through the reader of ADR 0291, or typed by a person). **Format and size of the file:** at most `work.task_file_bytes` (default 16 KiB), UTF-8, read once line by line in linear time; the first paragraph is the free text (at most 2 000 characters; heading lines such as `# Task` and empty lines before it are skipped, so a file that starts with a heading shows its first paragraph of prose), then at most 200 lines of the form `module: <name>` or `symbol: <name>` (each at most 200 characters); other lines are ignored; a larger file is not read (`WRK-`) and the view says so. Output: changed inside the task, beyond it, expected but not changed. The person decides per symbol; a decision never changes the repository.
- **Since you looked:** the changes between the work state at the person's last review action and the newest one.
- **Objecting:** an item gets the state "objected" with a reason and kind. The way back depends on the agent: **text to copy** for a cloud agent (the person pastes it into the agent's session), a task annotation (ADR 0068) for an agent on this PC. **The text to copy is built only from cleaned and shortened parts:** the kind of objection comes from a fixed list, the reason is what the person typed, and every name or message that comes from the foreign branch (symbol names, file paths, the task text) stands inside a marked quote (`quote: "..."`), is cut to `work.copy_name_chars` (default 120) characters and listed at most `work.copy_items` (default 20) times, the rest as "and N more". The whole text has at most `work.copy_chars` (default 4 000) characters and says its length. It never contains a branch's own instruction text as such, and the interface shows the person what will be copied before it is copied. When a later work state changes the objected symbol, only it returns to the queue, marked "improved". Objections are stored with the review. **Names of authors** (from commits of a followed branch or from a review) are shown only through the server and under the rules of ADR 0263, in the whole area, and never appear in a copied text, a log or an export.
- **Environment changed:** a ticked item whose own hash is unchanged, but whose direct callee changed signature or content, gets the state "environment changed" (depth 1, setting up to 3).

### 6. Permissions, limits and errors

- Adding or switching a source needs the right `scan`. Reading needs `read`. Objecting and ticking need `annotate`, as for reviews today.
- Every string from a remote (branch names, commit messages, the task file) is cleaned and length-capped before it is stored or shown; names never reach a path, a command line or a log line unescaped.
- A new error group `WRK` in `errors/error-codes.toml` with de and en texts: pattern invalid, too many branches, state not readable, task file too large, source folder not allowed.
- Logs name the work id and the code, never a credential or an absolute path outside the data folder.

## Not decided here

- **Writing the review state into a file in the branch** for a merge gate in CI (concept package 6). It writes into a foreign branch and needs its own ADR.
- **Plan approval and the MCP tool for plan and task** for agents on this PC (package 7). It needs room in the tool list and its own ADR; the tool would be a write tool and stays off until switched on (ADR 0295).
- **Git worktrees as a source** (reading the branch of a worktree). It loosens the checks of `refs.rs` and needs its own security review.

## Consequences

- Change and Work in progress compute risk, review state and comparison with the same code. The only new input is the fork point.
- Disk use grows by at most `work.max_branches` times `work.states_kept` snapshots per project, plus the time each scan needs; the interface shows the cost before a source is switched on.
- An agent in a cloud container is seen at its pushes, not at every save. The interface says so.
- Migration: `agent_work`, `snapshots.work_id`, `review.work_id`, `review.follows_work`, appended at the end of the array. An old program cannot open the database after it (`STO-301`).

## Work packages

1. This ADR.
2. Poll, fetch and work states: `agent_work`, `work_id`, retention, guard test, merge detection, error group `WRK`, command `work.*` (console and REST), settings.
3. The area: list, work page with the tabs "Task", "Changes", "Review", "History", the shared review component, settings (mocks 171, 174, 177), menu entry behind `work.enabled`.
4. Task against result and "since you looked" (mocks 172, 175).
5. Objecting with the way back as text, "environment changed".
6. and 7. Not part of this ADR.

## Addendum (package 4)

- A task file over `work.task_file_bytes` is not an error of the work: `work.task` answers the state `too_large` (the failure of the reader is `SRC-501`), so the group `WRK` gets no code for it. `work.task_file_bytes` is at most 1 MiB.
- Invisible format characters (zero width, direction marks and overrides, soft hyphen, byte order mark) are removed from the free text and refuse an entry line, like control characters.
- `work.task` needs the right `read_source` (it hands out text of the branch); the types that carry the text show only counts in `Debug`.

## Addendum (reuse of a branch name), accepted

Status of this addendum: accepted. The product owner chose on 2 January 2027 that a returning branch name is a new work (answer "yes, a new work" to the question in issue 2576).

A branch name can come back after its work ended: the branch was merged and deleted, and an agent starts a new branch with the same name. Migration 0078 keeps one row per `(project_id, kind, name)`, so the poller cannot follow that branch; the new tip is ignored.

- **Rule.** If the branch of a work disappeared and the poller ended the work as `done` (the listing missed it in several polls in a row, as for any ended work), the same name with a tip that is not the tip the work ended on is a new work with its own review. The old work stays in the history. A work that a person dropped stays dropped: its name is never followed again, also if the branch disappears later and comes back; that is plain logic of the timer, the index below protects only running works.
- **The tip the work ended on** is kept in a new nullable column `agent_work.end_commit`, which migration 0080 adds. The poller sets it when it ends a work as `done`: the tip it fetched last, or, after a restart of the program, the newest state of the work that is not the fork state; `NULL` if it knows none (works that ended before this migration). The retention of the states does not matter then, because the tip is not read from the states later. A reappearing branch with `end_commit` `NULL` counts as a new work.
- **Schema.** Migration 0080 adds `end_commit` and replaces the unique index `agent_work_by_name` by a partial unique index over the works that are running (`WHERE phase NOT IN ('done', 'dropped')`), plus a plain index of the same columns for the lookups. Refs are per work id already (`refs/codeskimr/work/<id>/`).
- **Lookups by name** take the running work of that name, or the newest one when none is running. Only the poller looks a work up by name; `submit_plan` and `get_work_feedback` act on running works only, and `work.drop` (by id) changes nothing on a work that has ended.
- **Same tip again** gives no new work; a reappearing branch with the tip it ended on is the same history.

## Security review

Canary and attack tests that the work packages must bring: a branch name with a leading `-`, `..`, a control character or a very long name is refused; a task file with an instruction aimed at the agent or at an AI prompt is shown only as text; a pattern that matches thousands of refs stays under `work.max_branches`; a remote that offers more than `work.max_refs` refs or `work.max_ref_list_bytes` bytes fails the poll and is polled again only with the backoff; on a machine without isolation a work state gets level 1 only and no indexer starts; the text to copy for an objection with a hostile symbol name stays inside its quote and under `work.copy_chars`; a task file over `work.task_file_bytes` is not read; a folder source inside the data folder, behind a link or outside `work.folder_roots` is refused; a branch tree with a link, a submodule or a `.gitattributes` filter writes nothing outside the work folder (the tests of ADR 0305 run on work states too); a work state never changes the newest snapshot, trends or retention of the project.
