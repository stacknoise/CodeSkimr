# 0315 – "Work in progress" is an area of its own for the branches and folders agents work on

Status: proposed (the product owner asked on 2026-12-30 to separate "Change", which looks back between snapshots and releases, from an area that shows what an agent is working on now, chose the name "Work in progress" ("Laufende Arbeit") and the icon "pulse", and asked for the build to start; the ADR waits for his decision card). Label `blueprint-change`, `security-sensitive`. Follows up ADR 0291 (a review guides a person through a change), ADR 0305 (base scans) and ADR 0295 (MCP tool switches).

Concept: `konzepte/entscheidungen/agenten-bereich-konzept.md` in the project files. Mocks 171 to 178 (`codeskimr/mocks/mensch-schleife/`, dark theme).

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
- At most `work.max_branches` (default 10) branches are followed per project and at most `work.scans_per_hour` (default 30) work states are scanned per project and hour. A branch beyond the limit is listed as "not followed".
- A **work state** is a full scan of the tip, written into a work folder by the writer of ADR 0305 and scanned under its rules: level 2 only under the isolation of ADR 0252, the project file of the branch is ignored, one scan at a time in the scan queue (ADR 0223). A new push while a scan runs replaces the waiting request; a running scan is not cancelled.
- The **fork point** is the merge base of the tip and the branch of the project. If it cannot be computed within the hardened options, the tip of the project branch at the first state is used and the view says so. A work state is compared with the fork point, not with the tip of `main`; when `main` moved, the view says how many commits and whether any of them touch symbols of the work.
- **Folders** are watched by the watcher of ADR 0029, started by the server for sources of kind `folder` (a person can switch each source off). The wait is `source.watch_debounce_ms` as today; level 2 does not run, usages are provisional. Detecting a Git worktree is **not** part of this ADR (see "Not decided here").
- **Merge detection:** the tip is contained in the project branch, or the branch is gone and its name or task appears in a squash commit message of the project branch since the fork point (a hint only; the person can mark a work as done). A branch that is gone without either is "dropped".

### 4. Storage and retention

- A work state is a snapshot with `base_only = 1` and a new column `snapshots.work_id` (nullable, foreign key to `agent_work`), so every guard of ADR 0305 applies at once: history, trends, newest and previous snapshot, retention, explorer and exports ignore it. The guard test lists `work_id` as a column that makes a query a candidate.
- Retention is its own: `work.states_kept` per work (default 5), and `work.keep_days_after_merge` (default 30) after the merge or drop. The sweep deletes states, never the review or the task text. `compare.base_snapshots_kept` is unchanged and counts only base scans.
- A review gets `work_id` (nullable) and the flag `follows_work`: its target is the newest work state. Items keep their symbol key and hashes, so they survive deleted states.

### 5. Task against result, "since you looked", objecting (packages 4 and 5)

- **Task against result:** the changed symbols of the newest work state against the task text (allowed modules, expected symbols; read from the optional file `.codeskimr/task.md` of the branch tip through the reader of ADR 0291, size-capped, or typed by a person). Output: changed inside the task, beyond it, expected but not changed. The person decides per symbol; a decision never changes the repository.
- **Since you looked:** the changes between the work state at the person's last review action and the newest one.
- **Objecting:** an item gets the state "objected" with a reason and kind. The way back depends on the agent: **text to copy** for a cloud agent (the person pastes it into the agent's session), a task annotation (ADR 0068) for an agent on this PC. When a later work state changes the objected symbol, only it returns to the queue, marked "improved". Objections are stored with the review; the text never contains an author name (ADR 0263).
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

## Security review

Canary and attack tests that the work packages must bring: a branch name with a leading `-`, `..`, a control character or a very long name is refused; a task file with an instruction aimed at the agent or at an AI prompt is shown only as text; a pattern that matches thousands of refs stays under `work.max_branches`; a branch tree with a link, a submodule or a `.gitattributes` filter writes nothing outside the work folder (the tests of ADR 0305 run on work states too); a work state never changes the newest snapshot, trends or retention of the project.
