# 0120 – Job register: scans of other processes in the UI

Status: accepted (decision of the product owner of 2026-11-24 on issue #694: the full form with state and progress, built on the job register of the concept "Hintergrundprozesse"; confirmed for this package on 2026-11-28). Follow-up of ADR 0092 and ADR 0095. Gap F (and the base of gap D, `scan --watch`) of the list of 2026-11-27.

## Context

A scan that runs in another process is invisible to the UI. `codeskimr scan <folder>` in a console, a re-scan of `codeskimr scan --watch`, or a `rescan` of `codeskimr mcp` run in processes of their own. The running scans and their progress live in the memory of the server process (`RunningScans`, the event bus of the WebSocket), so the projects screen shows such a project as "not scanned" and "Scans und Leistung" says that no scan runs (found in the hand test of M4 with rc.6, issue #694). The product owner expects "wird gescannt" and the progress, whoever started the scan. The panel "Hintergrundprozesse" (concept of 2026-11-23, stage B) needs the same thing: one register of what runs, with a state, that every process can write and the server can read.

## Options

1. Mark only "a scan runs" in the database (project, start time, stage), no progress. Rejected by the product owner on 2026-11-24.
2. A job register in the catalog database: every process that scans writes its job (state, stage, counters, a heartbeat); the server reads it and turns it into the events it already sends. Chosen.
3. The console hands the scan to a running server over REST. The scan would then depend on a server being up and on its token; a console scan must work without any server. Rejected.
4. A file or a socket per job. Another place for state next to the catalog, with its own cleaning and locking. Rejected.

## Decision

Option 2.

**The register.** A table `jobs` in `catalog.db` (created with `CREATE TABLE IF NOT EXISTS` like the other catalog tables). One row is one run of one process: `id`, `kind` (`scan`; the column leaves room for the later kinds of the panel), `project`, `origin` (`terminal`, `watch` or `mcp`, the labels of `ScanOrigin`), `mode` (`full` or `incremental`), `owner` (a random token that a process draws once at its start), `state` (`JobStatus`: `running`, `finished`, `failed`, `cancelled` or `lost`), `stage`, `done`, `total` and `stage_elapsed_ms` (the numbers of `ScanProgressed`), `started`, `updated` and `ended` (milliseconds of the wall clock), `code` (the id of the error code of a failure), `snapshot` (the snapshot a finished scan wrote or confirmed) and `cancel_requested`. A row holds ids, labels and numbers, never a path, a name, a source text or a credential. The server's own scans (started in the UI) stay in memory and are not written to the register: the stream already carries them, and one scan must not appear twice.

**Who writes.** Every process that runs a scan but does not serve the UI: `codeskimr scan` (a re-scan of `--watch` is a new row each time, origin `watch`) and `codeskimr mcp` (origin `mcp`). A mirror subscribes to the event bus of the scanner (the one the summary of the CLI is built from), inserts the row when the scan starts, updates stage and counters at most every `JOB_WRITE_INTERVAL` (500 ms) and closes the row with the outcome. A heartbeat updates `updated` every `JOB_HEARTBEAT` (2 s) while the job runs, so that a stage with no progress (a long persist step) is not taken for a dead scan. **A failure of the register never fails or slows a scan**: it is logged once and the scan goes on without a row.

**Stale rows.** A row that says `running` and whose `updated` is older than `JOB_STALE` (10 s) is `lost`: its process ended without closing it (a crash, a closed console window, a power cut). Readers treat it so; the first reader that sees it writes `lost` and `ended`. A clock that goes backwards makes a row look fresh, never lost. Closed rows are deleted when they are older than `JOB_KEEP` (24 hours) or when more than `JOB_KEEP_COUNT` (50) of them exist, by whoever inserts a row. Removing a project deletes its rows. No process id is stored: a heartbeat needs no operating-system call and works the same on all three systems.

**Who reads.** The server starts a watcher thread that reads the register every `JOB_POLL` (2 s) and compares it with what it saw before; rows of its own `owner` are skipped. A new running row, a changed stage or counter and a closed row become events on the bus, so the WebSocket and every screen get them without a new transport:

- progress is the existing `ScanProgressed` (same fields, same meaning), so the screen "Scans und Leistung" shows a console scan like any other;
- a new event `JobChanged` (`job`, `kind`, `project`, `origin`, `state`, `code` only for a failure, `snapshot` only for a finished scan) on every change of the state of a job: started, finished, failed, cancelled, lost. On the wire it is `job_changed`, ids and labels only like every event (blueprint 10.3). The screens refresh the project list when it arrives.
- a scan that ended without a snapshot is also announced as the existing `ScanStopped`, so the failure display needs no new case.

The watcher reads a table of at most `JOB_KEEP_COUNT` plus the running rows; the cost of reading it every two seconds is negligible and it needs no subscription management.

**The project list.** `projects.list` marks a project as running when its scan runs in the app or has a running (not stale) row in the register. A new field `running_in` of a row says where: `browser` (the app), `terminal`, `watch` or `mcp`, and the project is not offered for another scan, a removal or a rename in the UI meanwhile, with a tooltip that names the origin (principle of the product: a function that is not available is shown, greyed out, with the reason). The commands refuse it too: `projects.rescan`, `projects.remove` and the scans of the UI answer `PRJ-302` while a live row of another process exists for the project. The window between the check and the start is accepted: the single writer of the project file keeps the data intact, the loser waits or fails with the busy timeout as before.

**Commands.** `jobs.list` (right `read`) answers the running and the recently closed rows, newest first, with the fields above and the state as the reader sees it (stale = `lost`). `jobs.cancel` (right `scan`; input: the job id) sets `cancel_requested` on a running row of another process; `JOB-101` if there is no such job or it ended already. The writer process reads the flag with its heartbeat and cancels the token of its scan the way a UI cancel does, so nothing is written and the row ends as `cancelled`; a console prints `PRJ-303` and ends. A scan of the app itself is still cancelled with the commands that exist. Both commands are REST commands of the registry (they appear in the OpenAPI document and the generated client); neither is an MCP tool, because an agent has no use for stopping the scans of its host's other processes. New error code: `JOB-101` (new prefix `JOB`).

**The UI.** The project list shows "wird gescannt (in der Konsole)" instead of "nicht gescannt" (also for a project that has a snapshot: its figures stay, which is the separate bug #695 and not part of this ADR). "Scans und Leistung" shows the stage and the counters like a scan of the app, a chip with the origin, and the button "Abbrechen" (calls `jobs.cancel`). A `lost` scan is shown once as "Scan ohne Lebenszeichen beendet" with the start time and is then gone from the running list. A list of the recent jobs (state, origin, project, start, duration, code) is a table with sortable columns and width handles. All texts are in `locales/` (German and English).

**What this ADR does not do.** It does not build the panel "Hintergrundprozesse" (statistics and HTML export as jobs, the drawer in the header): `jobs.list` and `JobChanged` are the source that panel will use, with the kinds added then. It does not watch folders for the UI (`scan --watch` stays a console command; the UI sees its re-scans like any other console scan). It does not fix #695.

**Security.** The register lies in the catalog file in the data directory, with the rights of that directory, and every process of the user can already write there; a row can change only what the screen shows and set the flag that cancels a scan, so a forged row gains nothing that the user's own processes could not do. `jobs.cancel` stops a process of the same user through the flag and never by a signal or a process id. The wire form carries no paths and no names. The pull request that adds `jobs.cancel` carries the label `security-sensitive` for the review of the guard order and the flag.

## Consequences

- A scan from any process is visible in the UI within `JOB_POLL` of its start, with progress, and can be cancelled from there.
- Blueprint 6.2 (catalog: the list of projects, the highest number, the identity, **and the job register**), 10.3 (events and commands) and 11.3 (the prefix `JOB`) change; label `blueprint-change`. ADR 0095 keeps its decision: the catalog still holds nothing that belongs to a project's data, and a project's removal removes its rows.
- The catalog gets many small writes while a console scan runs (two per second at most); they are single-row updates in WAL mode and do not delay the project files.
- A heartbeat of 2 s and a stale limit of 10 s mean that a dead scan shows as running for up to 10 s. A machine so loaded that the heartbeat stops for 10 s shows a live scan as lost; the next heartbeat of the process then fails to find a running row, writes it again as `running`, and the screen follows with the next event.
- All limits live in `consts` (`JOB_*`), none in the code.
- Work packages: (1) the register, the mirror in `scan` and `mcp`, the watcher and the events in the server, `jobs.list`; (2) the UI of the project list and of "Scans und Leistung" with state and progress; (3) `jobs.cancel` with its flag and the guard, and the handbook.
