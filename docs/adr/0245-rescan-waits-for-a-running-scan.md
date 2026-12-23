# 0245 – `rescan` waits for a running scan

Status: accepted (concept `agenten-optimum-konzept.md`, idea 13, wave D; the product owner asked on 2026-12-16 to continue with wave D). Label `blueprint-change` (changed behaviour of a tool).

## Context

`rescan` and `refresh: "if_stale"` (ADR 0232) scan through the lock of the running app. If a scan of the project already runs (from the UI, the console or another agent), the call failed with `PRJ-302`. An agent cannot do much with that: it retries blindly or reads a stale snapshot. The UI already queues such scans (ADR 0223).

## Options

1. **Leave it.** The agent gets `PRJ-302` and has to guess when to retry.
2. **The call waits in the queue of the scans and then scans** (chosen). The same queue as the UI, so the order is fair and the waiting scan shows in the list of jobs.
3. **Return the running scan without scanning again.** The running scan may have started before the agent's edit, so its snapshot can miss the change that made the agent ask.

## Decision (option 2)

1. `rescan` and the scan of `refresh` use `RunningScans::start_scan` instead of `start`: they wait for their turn, oldest first, and scan afterwards (incremental, so a scan right after another one is cheap).
2. The call ends when the scan ends. Whoever cancels the waiting job ends the wait with `PRJ-303`.
3. No new argument and no new code. `PRJ-302` stays for the callers that do not queue.

## Consequences

- Two agents (or an agent and the UI) no longer fail each other; the second one answers from a snapshot that includes its own changes.
- A call can take as long as the scans in front of it. The tool answers only when the scan is done; clients with a short timeout can retry, and the retry queues again.

## Addendum (issue #1834, review of #1833)

The wait has no upper bound and does not notice when the client gave up, so a client that repeats its call after a time limit stacked waiting threads and, one by one, later scans. The product owner chose to merge the waiting calls (2026-12-20), not to limit the wait by time:

1. Per project one `rescan` waits in the queue and scans. A `rescan` that arrives while it still waits (or while the scan is not yet started) hangs on its result.
2. The scan looks at the paths of all merged calls together (the whole project if one names none). Each call gets in `unmatched_paths` only the paths it named itself.
3. A call that arrives after the scan started is not merged: its change may be newer than the scan, so it queues for a scan of its own.
4. Cancelling the waiting job ends all merged calls with `PRJ-303`.
5. Not changed: no time limit, no new code. A client that gives up and asks again leaves its blocked call until the scan of the group starts; such a call only waits on a condition and costs no scan, but the number of waiting calls is not bounded. The scans no longer pile up: per project at most one waiting and one running scan. A limit of the number of waiting calls would need a code of its own and is left to a later decision.
