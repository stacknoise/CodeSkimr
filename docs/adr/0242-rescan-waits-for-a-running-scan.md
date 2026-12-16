# 0242 – `rescan` waits for a running scan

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
