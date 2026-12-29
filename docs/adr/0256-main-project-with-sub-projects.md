# 0256 – A main project with sub projects

Status: accepted (by the product owner, 2026-12-18, with the card "Ja, annehmen und mergen"; idea and choices of the product owner, 2026-12-18: mocks 106 B, 107 B, 108 B, 109 A+B+C chosen by decision cards; shared clone for Git and "a chosen folder blocks the folders below it" confirmed in the thread). Label `blueprint-change`, `security-sensitive`. Mocks: `codeskimr/unterprojekte/` in the project files (numbers 106 to 109). Follows up ADR 0126 (bridges). It builds on the work of the Git thread, planned as ADR 0255 (Git projects read their clone, local project file); that ADR is not on main yet, so the points that depend on it (3, 5) are to be checked against it when it lands.

## Context

Many repositories hold more than one program: `src/backend` in C#, `src/web` in TypeScript, perhaps an app. Today the user has two choices: one project for the whole folder (one scan, one language mix, layers and rules over everything) or several unrelated projects that do not know each other. The first mixes concerns, the second loses the link: the only function that really has to work across the parts is the bridge (ADR 0126), a contract that one language provides and another consumes.

The idea: a project may be a **main project** that only holds together other projects, its **sub projects**. Each sub project is a full project. The main project is a bracket.

## Decision

### 1. Model

- A project has an optional `parent`. A project with sub projects is a **main project**. Only one level exists: a sub project cannot be a main project (no nesting).
- A sub project has its own database file, scans, snapshots, layers, rules, baseline, notes, instructions and settings, exactly like a project without a parent. Nothing of this is shared or summed up by the main project.
- A main project has **no symbols and no scan of its own**. It has a name, the source (folder or Git repository), the list of its sub projects and the bridge rules (point 5). Search, explorer, statistics, conventions and every other analysis work on one sub project at a time.
- A sub project stores a **sub path**: a relative path below the main source (`src/backend`). Its source is the main source plus this path. Source and credential are the main project's; a sub project cannot have its own.
- The files outside every sub project (`docs`, `tools`, the root) are **not scanned** by default. The dialog may offer them as one more sub project, named `<main> (rest)`, which excludes the other sub paths. Its sub path is the root with an exclusion list (the sub paths of the other sub projects). It exists **only for folder sources**: a cone-mode sparse set cannot express exclusions, and a Git clone must not load content outside the union of the sub paths. It is the **only exception** to the rule of point 2 (it lies above the others); the core knows this case explicitly and accepts it only as the sub project with the root as sub path, and only once per main project. Browse and scan apply the same exclusion list, so "rest" never scans a file of another sub project.

### 2. Adding: browse first, scan later

- The dialog "Add project" (mock 106 B) asks "A project" or "Several sub projects". The second leads to a tree with a preview of what will be created (mock 107 B).
- The tree comes from a **browse**: one walk of the folder with the same exclusions as a scan (`.gitignore`, default exclusions, `.claude/`) that only counts files and lines per folder and looks for marker files and extensions. It parses nothing and writes nothing into any database.
- Markers that mark a folder as a suggestion come from the language packs and `consts` (for example `*.sln`, `*.csproj`, `package.json`, `Cargo.toml`, `build.gradle.kts`). A suggestion is shown but never chosen by itself.
- **A chosen folder blocks every folder below it and every folder above it.** Sub paths never overlap. The tree shows blocked folders greyed, with the reason ("lies in backend"). The core checks the same rule again, so a client that skips it gets `PRJ-` error and nothing is created. The rule holds the same way when a sub project is **added later** to an existing main project: the folders of the existing sub projects, and every folder above or below them, are blocked in the tree and refused by the core.
- Names of sub projects are editable in the preview. A name is unique among all projects.
- Creating the sub projects and the main project is one step: all or none. After it, every new sub project is queued for a scan (the general scan queue, ADR 0223).

### 3. Git: one shared clone

- For Git, the browse uses a **probe clone**: `git clone --depth 1 --filter=blob:none --no-checkout` into a temporary folder of CodeSkimr. It brings the tree of the newest commit and no file content. The probe clone is **deleted as soon as the dialog ends**, whether by "create", "cancel", an error or a closed window. A probe clone that is left over (crash) is removed at the next start. Credentials are those of the dialog, never the system's helper (ADR 0253).
- A main project with a Git source owns **one clone** in the data folder (ADR 0255, planned: it is kept and read like a folder). The clone is a **sparse checkout** in cone mode. Its set of folders is the union of the sub paths of the sub projects that exist. Content outside the set is never loaded.
- A sub project scans its sub path inside that clone. One update (fetch) serves all sub projects; the commit of each scan is stored with the sub project, so `web` may stand on a newer commit than `backend` (the freshness hint of point 6).
- Adding a sub project later adds its folder to the sparse set and loads it. Removing a sub project takes its folder out of the set when no other sub project uses it. The clone has an owner count (the sub projects that use it, with or without a parent); it is deleted when the count reaches 0, never earlier. Removing the main project with "remove all" brings the count to 0; keeping the sub projects without a parent (point 4) keeps the clone for them.
- The sub path is a relative path of plain names. It is checked like the import path of instructions (S-07): no `..`, no root, no link followed, and it must lie inside the clone or folder after resolving.

### 4. The project list and pages (mock 108 B)

- The list shows a main project with an arrow and the sub projects below it, one level of indent. Each sub project shows its own state. A click on a sub project opens its normal project page with the path "main ›" in front.
- A click on the main project opens its own page with the tabs "Sub projects" (name, folder, languages, lines, last scan, state, action "Scan"), "Bridges" and "Summary". Buttons: "Scan all" (queues every sub project) and "Add sub project" (opens the tree again, blocked folders greyed).
- "Remove" on a main project asks what happens to its sub projects: remove all, or keep them as projects without a parent (their source then is the sub folder or, for Git, the clone is kept for them). "Remove" on a sub project removes only that project.
- The project switcher in the header names `main › sub`. MCP tools and the CLI take a sub project as `main/sub` or its unique name.

### 5. Bridges across sub projects (mock 109 A, B, C)

- The rules stay in the project file of the **main project** (`.codeskimr.toml` in the folder; for Git the local project file of ADR 0255). The sides of a rule get an optional `project` (the name of a sub project, or `*` for all). Without it the rule is a rule inside one project, as today.
- The bridge pass of the main project reads the **newest snapshot of each sub project that a rule names**, read-only, from their separate databases. It stores nothing in the sub projects. The view is computed per request from the newest snapshots, as for a single project (ADR 0126), so a rescan of one sub project is enough to refresh it.
- A link is always "declared", never "checked" (as today). Every link names its two sub projects and the snapshot of each. When a snapshot of one side is older than that of the other, the page says so and offers "Scan" for the older one (mock 109 A). A rule whose sub project has no scan yet shows no links and the reason.
- Mock 109 B (diagram) and C (links as usages inside one sub project) draw the same data. In C the usages of a symbol list the bridge links to other sub projects with a chip "Sub project web", behind a switch; a click switches the project in the explorer. A project without a parent has none of these rows.
- `get_bridges` accepts a main project and then returns the links with both sub projects named.
- **No other function crosses sub projects.** Usages, impact, paths, comparison, "Does it exist yet" and statistics stay inside one sub project. This is a limit of this ADR, not a promise.

### 6. Freshness

Every sub project has its own scan time and commit. Where data of several sub projects is shown together (the main page, bridges), each row carries its own time, and a warning appears when the sub projects differ by more than the setting `projects.stale_hint` (default 1 day, in `config/default.toml`).

### 7. Security rules (from the security review of this ADR)

**Bridges (B1).**
- A `project` in a bridge rule is resolved **only through `parent`**, never through the global list of project names. A name that is not a sub project of this main project is refused with a new code; it is never skipped silently. `*` means all sub projects of this main project.
- The bridge pass opens the databases only by the path in the project table, never by a path or number from a rule or a client. It opens them read-only (SQLite `mode=ro` and `query_only`), also when a database is in a migration or in a scan, and reads a fixed snapshot id per side, so no half state appears.
- Where the rules live: for a Git source the local project file (ADR 0255, planned) applies and a `.codeskimr.toml` in the repository is ignored (decision of the product owner, 2026-12-18). For a folder source the file in the folder is foreign input, because it may come from a cloned repository, and is handled by the rules above.

**Sub paths (B2).**
- The sub path is checked at **every scan and every read**, not only when the project is created: each component with `lstat` and no following of links; the scan itself follows no link out of the clone or folder. A sub path that became a link after a fetch is refused.
- Refused: a component that starts with `-`, a component `.git` in any spelling (trailing dots or spaces, 8.3 names, `:` streams and drive letters on Windows), backslash, NUL, control characters, reserved Windows names, and paths over a maximum length.
- Every Git call puts `--` before path lists and is a fixed call without a shell (as rule 2b of ADR 0252).
- A project name contains no `/`, so `main/sub` is never ambiguous in MCP and CLI.

**Git clones (B3).** The probe clone and the shared clone use the same hardened Git loader as the existing load, which enforces at least:
- only https (ssh only where the load allows it today), `GIT_ALLOW_PROTOCOL` set, no `ext::`, no `file://`, no local path as source;
- no user configuration: `GIT_CONFIG_GLOBAL` and `GIT_CONFIG_SYSTEM` empty, `GIT_CONFIG_NOSYSTEM=1`, `GIT_TERMINAL_PROMPT=0`, an empty environment besides what is needed; commands in `.git/config` and hooks of the user do not apply;
- no submodules (`--no-recurse-submodules`), no LFS filter (a `.lfsconfig` of the repository would name a foreign URL), no `filter`, `textconv` or `fsmonitor` entry;
- credentials never on the command line and never in the remote URL stored in `.git/config`; error texts and "copy details" are redacted;
- limits for the probe clone: a time limit, a maximum number of trees and bytes (`--filter=blob:none` still fetches all trees), and an abort when the window is closed;
- folders: an own sub folder of the CodeSkimr temp folder with rights 0700 and a random name; the clean-up at start deletes **only** entries with the fixed prefix in that folder and follows no link; deleting a clone first checks that its path lies below the data folder and is no link; the path comes from the project table, never from a client.

**Access (B4).** In 1.1 there are no rights per project (the team stage, #289, comes later). Access therefore counts **per main project as a whole**: every read path (server, MCP, CLI, export) checks a sub project against the caller exactly as it checks a single project. A call that names a main project returns only the sub projects that this access may see, should access be limited per project one day. Keeping a sub project "without a parent" (point 4) changes no right.

**Browse (H4).** `projects.browse` follows the same path checks and limits as "add a folder project" (no links out of the folder, no system folders, a maximum number of entries and depth, a time limit), is reachable only through the local server with the token, and its error texts name no path beyond what the user typed.

**Concurrency (H3).** Each shared clone has a lock (write against read): a fetch or a change of the sparse set waits for running scans of that clone and blocks new ones until it is done, so no scan sees a half-changed working tree.

## Consequences

- Storage: a column `parent` and `sub_path` in the project table (migration), no new database. Main projects have no database file content beyond what a project has today.
- Blueprint: the project model, B.1 (project list), the bridge section (rule sides with `project`), the MCP tool list and the CLI (`projects add --sub-projects`, `projects scan <main>`) change. They are adjusted in the implementation packages, each with a label `blueprint-change`.
- Security review (label `security-sensitive`): sub path validation, the probe clone (temp folder permissions, deletion on every end, no helper credentials), the sparse set, and reading the snapshot of another project database for bridges (rules in point 7).
- New error codes are registered in `errors/error-codes.toml` (overlap, unknown sub path, nesting, probe clone failed, a bridge rule that names a project outside the main project).
- Texts in German and English in `locales/`.

## Work packages

1. Model and storage: `parent`, `sub_path`, rules for overlap and nesting, `projects.add_group` all-or-none, CLI and MCP names.
2. Browse for folders: walk, counts, markers, exclusions, `projects.browse`.
3. Browse and shared clone for Git: probe clone, sparse checkout, one fetch for all, clean-up (coordinate with the work on ADR 0255).
4. UI: dialog 106 B and tree 107 B, list and main page 108 B.
5. Bridges: `project` on rule sides, bridge pass over several snapshots, freshness hint, page 109 A, `get_bridges`.
6. Bridges in the explorer (109 C) and the diagram (109 B).
7. Manual, changelog, tests on a demo repository with three sub projects.

## Addendum (#1920): the lock lasts for the whole scan

The lock of H3 was held only while the clone was swapped. Now `FetchedSource` carries a `SourceHold`; the scan keeps it from the fetch to its end (`ScanRun.hold`), and a fetch of the same clone waits until every hold is gone (it polls the cancel token, so a cancel ends the wait). Fetches of one clone run one after the other, because each swaps the working tree; so two sub projects of one clone are scanned one after the other, not at the same time. Level 2 reads the clone after the level 1 scan has ended; that read is not covered by the hold yet (follow-up #1985). A cancel ends every wait, also that of a fetch that waits for the turn behind another fetch.

## Addendum (#2467): one dialog for import and export of all levels

The dialog of mock 163 adds no command and no way to write. It reads `instructions.files` and then calls `instructions.import` and `instructions.export` **once per level, with the id of that project** (the ids come from `projects.groups` of the main project). Each call is checked as before: the right of that project (point B4, access per main project), the folder of that project (a sub project's folder is the main folder plus its sub path, `PRJ-107`), the fixed file names, no link, no replacing without `replace` (INS-104 for a Git project). No path is built from the sub path: a file of the main folder that lies inside a sub folder is left out of the main listing and imported through the listing of the sub project, relative to its own folder. A file that exists is replaced only if the person ticks its row. The web test asks only the projects of the group and shows that a file of a sub folder never goes to the main project.

The folder of a sub project is looked at again at every use of these commands: `instructions.files`, `import` and `export` take the folder of the sub project only if its sub path below the folder of the main project is a real folder with no link on the way and is the very folder that is registered (`folder_guard.rs`, ADR 0256 B2). A sub folder that was swapped for a link after the project was added gives `INS-104`, and nothing is read or written there.
