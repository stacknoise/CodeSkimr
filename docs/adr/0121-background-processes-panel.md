# 0121 – Panel "Hintergrundprozesse": one list of what runs

Status: accepted (decision of the product owner of 2026-11-23: after 1.0, directly stage B with a list on the server; the three open questions of the concept are answered with its recommendations, see "Decisions"). Follow-up of ADR 0120 (job register) and ADR 0072 (stage 2). Mocks: `hintergrund-{laufend,beendet,leer,kopfzeile}-{hell,petrol,dunkel}`.

## Context

The UI cannot tell whether something runs in the background. A scan has its own events and screen, stage 2 has its own events, a statistics query and an HTML export are plain request and answer calls that the browser waits for, and since ADR 0120 the scans of other processes are rows of the job register. The hand test of rc.3 could not see a hanging export or a slow statistics page, and a second browser window sees none of the first one's calls. The panel needs one list with one vocabulary: what runs, what waits, what ended, with progress where there is some and a way to stop it where that is possible.

## Options

1. The browser alone lists what it knows (stage A of the concept): its open calls, plus the scan and stage 2 events. Rejected on 2026-11-23: other windows and other processes stay invisible, and "cancel" for statistics and export can only be "discard the answer".
2. The server keeps a list of its own jobs, merges it with the register of ADR 0120 and answers `jobs.list`; the panel only draws it. Chosen.

## Decision

**The list of the server.** A new part `Activity` in the application layer keeps the jobs of the server process in memory, one row each: `scan` (a scan of the app, origin `browser`), `level2` (one stage 2 run for one language), `stats` (a statistics query) and `export` (an HTML export). A row has a state (`waiting`, `running`, `finished`, `failed`, `cancelled`), the project, the numbers `done` and `total` (`total` 0 means the amount is not known and the bar is a moving stripe, as for a scan stage), the times of the start and the end, the code of a failure and a few labels (mode of a scan, stage, language, snapshot). Nothing in it is a path, a name or a text of the project. It is not stored: it lives as long as the server (decision 1 below).

**Who fills it.** Scan and stage 2 are not changed: one listener on the event bus (`ScanProgressed`, `SnapshotCreated`, `ScanStopped`, `Level2Progressed`, `Level2Finished`) turns their events into rows, so there is one source of truth for the screen "Scans und Leistung" and the panel. A run of stage 2 that waits for a free place (`Level2Runs`) is a row in state `waiting` with its place in the queue. Statistics and export report themselves: a command takes a `JobHandle` (`Activity::begin(kind, project)`), calls `step(done, total)` at the places where it has a natural loop (a statistics query, a section or a batch of symbols of the export; where there is none, `total` stays 0), asks `cancelled()` there, and closes the row with its result; a handle that is dropped without a result closes the row as failed, so a panic or an early return never leaves a running row.

**One answer.** `jobs.list` (right `read`) answers `schema` 2 and the rows of the list of the server and of the register (ADR 0120), newest first: the running and waiting ones, and the closed ones up to `JOBS_ENDED_KEEP` (20). The rows of the register keep their own rules (24 hours, 50 closed); the panel shows the newest 20 closed ones of both together. The wire id is a string, `s<n>` for a row of the server and `r<n>` for a row of the register, so `jobs.cancel` can address both; a row has `kind` (`scan`, `level2`, `stats`, `export`), `origin` (`browser`, `terminal`, `watch`, `mcp`), `cancelable` and the fields of schema 1. The screens that read schema 1 today (ADR 0120) move with it; the client is generated from the same description.

**Events.** `job_changed` (ADR 0120) is sent for every row of both sources and gets the state `waiting`; a new `job_progressed` (`job`, `done`, `total`) carries the progress of the rows that have no event of their own (statistics, export) at most `JOB_PROGRESS_INTERVAL` (500 ms) per job. The panel needs nothing else: it reads `jobs.list` when the stream connects and applies the two events.

**Cancel.** `jobs.cancel` (right `scan`, ADR 0120) now takes the string id. A scan of the app is stopped with `RunningScans::cancel`, a run of stage 2 with its token (a waiting one leaves the queue), a row of the register by its flag, statistics and export by the token of their handle, which they look at between their steps. They end with the new code `JOB-102` `job_cancelled` (info, like `PRJ-303`), which the screens show as a quiet "cancelled" and not as an error. A job that cannot be stopped (an agent's scan, a job that has ended) is `JOB-101`. Cancelling statistics or export does not leave a half result: the answer is dropped. Retry ("Erneut") is a screen function: the panel runs the command that started the job again for a scan and for an export; for statistics it opens the page.

**Clearing.** `jobs.clear` (right `read`, not read only, so it needs the token like every writing call) empties the list of the closed jobs of the server and hides the closed rows of the register that exist at that moment. The mark is kept in memory too.

**The screen.** A symbol left of the bell in the top bar turns while something runs and shows the number of running and waiting jobs; a failed job turns the number red until the panel was opened. The panel is a drawer on the right like the panel of alerts (same width, opening, closing, `Esc`, keyboard), with the tabs "Laufend" and "Beendet", the state, the bar or stripe, the elapsed time, "Abbrechen" or "Erneut" and the code of a failure per row, and "Liste leeren" at the foot of the second tab. The status bar says "n Hintergrundprozesse laufen" and opens the panel. The empty state says that nothing runs. The screen "Scans und Leistung" stays as it is and the panel only points to it. All texts are in `locales/` (de, en); tables and the list follow the principles of the product (sortable columns where it is a table, unavailable functions greyed out with the reason).

**Decisions of the concept.** (1) Closed jobs do not survive a restart of the server (session only). (2) A failure is not also an entry of the panel of alerts: one place for one thing. (3) The screen "Scan" stays as it is.

## Consequences

- One list for everything that takes time; two browser windows and the terminal see the same. The list costs a mutex and a small `BTreeMap` in the server; the idle cost is zero (no timer: the register is read by the watcher of ADR 0120 as before).
- Blueprint 10.3 (events: `job_progressed`, state `waiting`; commands `jobs.list` schema 2, `jobs.cancel` with the string id, `jobs.clear`) and 11.3 (`JOB-102`) change; label `blueprint-change`.
- Statistics and export become cancelable only at their step boundaries; a single long query cannot be interrupted. The panel says "wird abgebrochen" until the step ends.
- Export still returns its page in the answer (up to the limit of 64 MB). Writing it to a file, which the concept names as a possible side effect, is not part of this ADR.
- Limits live in `consts` (`JOBS_ENDED_KEEP`, `JOB_PROGRESS_INTERVAL`), none in the code.
- Work packages: (1) the list of the server, `jobs.list` schema 2, `jobs.cancel` for all kinds, `jobs.clear`, the events, statistics and export as jobs; (2) the panel, the symbol of the top bar and the status bar in three themes with the screenshots; (3) retry, the handbook and the reviews (the label `security-sensitive` for the widened `jobs.cancel`).
