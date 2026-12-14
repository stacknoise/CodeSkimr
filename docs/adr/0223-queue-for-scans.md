# 0223 – A queue for scans instead of the refusal

Status: accepted (product owner, 2026-12-11: "Eine Warteschlange wäre gut", unlimited length, one queue for all scans, level 1 and level 2, all projects, UI and console, a third tab "Wartend" in the panel of the background processes). Follow-up of ADR 0120 and ADR 0123, and of the scan lock (rc.24).

## Context

Since the scan lock (rc.24) a second scan of a project is refused with `PRJ-302` while one runs, in this program or another. A level 2 run of another project is skipped (`busy`) while `level2.max_parallel_runs` runs go on, and a scan beyond `MAX_PARALLEL_SCANS` is refused with `PRJ-501`. The product owner has to wait and click again; he wants to hand the work over and let it run one after the other.

## Options

1. Keep the refusals, show a better message. Rejected: the user still has to come back.
2. One waiting place per project, further requests merge. Offered on a card, rejected by the product owner.
3. A queue of any length, oldest first, for every kind of scan work. Chosen.

## Decision

Option 3.

- **The wait is the lock.** The scan lock of a project is a file lock, so it holds across the app, the console and the MCP server. `Scanner::run` and `Scanner::run_level2` no longer fail when the lock is taken: they try it every `SCAN_LOCK_POLL` (250 ms) until it is free or the cancel token of the job is raised (`PRJ-303`). A holder that crashes frees the lock by itself, so a queue never waits for a dead scan.
- **One queue in the app.** `RunningScans::start_scan` (scans started in the UI) puts a scan that cannot start now (its project is scanned in the app, or `MAX_PARALLEL_SCANS` run) into a queue of tickets, oldest first, and starts it when no older scan of the same project waits and a place is free: the scans of one project keep their order, a scan of a quiet project does not wait behind a waiting scan of another. At the cap of parallel scans the order across projects is not strict (the one that polls first takes a freed place). A scan that finds the queue empty and a free place starts at once, as before. The cap on parallel scans stays as the limit across projects. A scan of another process on the same project is waited for through the file lock.
- **Level 2.** A run of level 2 that finds no place (`level2.max_parallel_runs`) is no longer stored as skipped `busy`: it waits in the queue of `Level2Runs` in the order it came, and runs when a place is free. A later run does not pass a waiting one. The pause after a run (`level2.ui_cooldown_seconds`) still skips with `paused`. A level 2 run that waits keeps its project marked as scanning, so no further scan of the project starts before it.
- **Visible and stoppable.** A waiting scan or level 2 run is a row of the job list with the state `waiting` (the state exists since ADR 0123), with the token that stops the wait, so `jobs.cancel` and the button "Abbrechen" work on it. A cancelled wait ends as `cancelled` without a scan. The panel "Hintergrundprozesse" gets a third tab "Wartend" between "Laufend" and "Beendet"; "Laufend" lists only running jobs, and the number on the button of the panel still counts every open job.
- **Not part of it.** The rescan of an MCP server (`ExclusiveScans`) still refuses a scan of the same project that the app or the register shows; a scan of another program that the register does not show makes it wait at the file lock without a way to cancel.  `codeskimr scan` in a console waits for the lock without a row of its own that says "waiting": its row of the register is written when it starts and shows as running without a stage until its turn (a register state `waiting` needs a stale rule of its own and comes with its own issue). Commands that need the project exclusively (`projects.remove`, `projects.compact`, the rescan of an MCP server) keep refusing with `PRJ-302`: a queue behind a removal would run a scan of a project that is gone.

## Consequences

- `PRJ-302` and `PRJ-501` no longer reach the user from a scan in the UI; they stay for removal, compaction and the MCP rescan. The text of `PRJ-302` stays.
- A queued scan that waits behind a long level 2 run starts only when the level 2 run has ended (it holds the project).
- Limits are in `consts` (`SCAN_LOCK_POLL`); no new setting.
- Changes blueprint 10.3 (state `waiting` shown) and the panel; label `blueprint-change` is not needed, because the job register and the state exist already.

## Addendum 2026-12-14: the console scan waits as `waiting` (issue #1641)

A scan of the console, the watch mode or an MCP server that waits for the scan lock is written into the job register as `waiting` and becomes `running` with its first progress. The row beats while it waits, so a dead waiting process is read as `lost` by the same stale rule as a running one; `jobs.cancel` stops the wait. The register states of the SQL (`jobs`) that named `running` now name `running` and `waiting`.
