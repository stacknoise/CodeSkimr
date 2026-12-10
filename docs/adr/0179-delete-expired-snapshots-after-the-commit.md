# 0179 – The snapshots beyond the retention are hidden by the scan and deleted after its commit

Status: accepted (the product owner chose option A, "after the commit, in chunks", on the decision card of 2026-12-04 for issue #808)

## Context

A full scan of a large project deleted the snapshots beyond the retention inside its own write transaction, before it loaded (`prune_before_load`, ADR 0133). On vscode-main (rc.1) that step took 299.7 s of a write of 23 minutes (issue #808). The measurement on a test database of 6 million references, 16 million fingerprints and 3 million pending references showed about 5 µs per deleted row, linear in size, 28 s with the three reference indexes already dropped; scaled to 50 million references it matches the 300 s. The cost is the removal of the rows and of their secondary indexes. A pragma does not help.

`docs/storage.md` (ADR 0125 discussion) said that moving the delete behind the commit "does not pay, because the reference indexes would then be built over the old and the new rows". That holds for the total work, and this ADR accepts it: the index build over one more snapshot costs less than the deletion it takes off the critical path, and the deletion is no longer inside the one transaction that every other writer waits for.

## Options (from the issue)

1. Delete after the commit, in chunks, with a marker that hides the snapshot first.
2. Drop and rebuild the secondary indexes of `pending_references` and `symbol_rows` around the delete: about one third less, no schema change.
3. Keep as is and say in the scan screen that the first full scan after many scans is slow.

## Decision

Option 1.

1. **Migration 0039** adds `snapshots.expired` (`INTEGER NOT NULL DEFAULT 0`).
2. **The scan hides.** The step `prune` of the write (and the scan that finds nothing changed) sets `expired = 1` on every snapshot beyond the retention and removes the rows of their scans from `scan_log` (the times of their steps go with them). That is a few rows. From then on no list, history or comparison offers the snapshot; the newest snapshot is never hidden, so the queries for the newest one are unchanged. The step `prune_before_load` is gone: nothing is deleted or dropped before the load. Scans stored by older versions still carry that step name in their history, so the screen keeps its text.
3. **The sweep deletes.** `ProjectDb::sweep_expired` deletes the hidden snapshots of a project, oldest first, in writes of its own: the shared rows (references, fingerprints, metrics, symbols, pending names) in slices of 500 files (`SWEEP_SLICE_FILES`, the same slicing as the removal of a project), then the rest of the snapshot (`SNAPSHOT_CONTENT_DELETE`, measured at about 1 µs per row in #715) and its row. Between two writes it looks at a stop flag. Rows that a retained snapshot still shares are kept, as before.
4. **Where it runs.** `SqliteStore` starts the sweep in a background thread right after `persist` and after a scan that found nothing changed, so the scan ends when the snapshot is committed. A program that ends after the scan waits for it (`SqliteStore::finish_sweeps`, called by the console scan); the server does not wait, and closing the store stops a sweep after its current write. A sweep that is stopped, or that fails (logged as `sweep_failed`), is finished by the sweep of the next scan: the marker stays, rows that are gone are not looked for again.
5. **Cost.** The reference indexes are built over the rows of the hidden snapshot too (until the sweep ends), and the sweep deletes with all indexes in place, so the total work is larger than before; it is off the critical path. The file keeps the freed pages (`codeskimr compact`, ADR 0133).

## Consequences

- The write of a full scan loses the 300 s of the deletion (measured on a test database in the issue; the scan itself on vscode-main is measured by the product owner with the next release candidate).
- Disk use is higher while the sweep runs: the old snapshot is still in the file.
- The schema version is 39; an older build stops with `SchemaTooNew` on such a file.
- No change of the retention numbers, the history or the comparison: a hidden snapshot is not shown, as a deleted one was not.
