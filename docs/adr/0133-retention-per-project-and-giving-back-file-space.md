# 0133 – The retention is set per project, and the project file gives its space back

Status: proposed (requested by the product owner on 2026-11-30; waits for his approval)

## Context

The database file of a large project is much bigger than what it holds. The measurement of `codeskimr db-sizes` for vscode-main (rc.7) lists tables and indexes of about 22 GB in a file of 33.7 GB:

- **Five copies.** `snapshots.retention_count` is 5, and a full scan writes every row again (ADR 0032 shares rows only for files an incremental scan carries over). 153.5 million rows in `symbol_references` are five times the 30.7 million references of one scan. One copy is about 4.4 GB, three quarters of it references and their three indexes. A small test project shows the same: every scan adds a whole copy.
- **About 11.7 GB outside every table and index.** That is the write-ahead log, free pages, or both. The program sets no `journal_size_limit` and does not truncate the log after a scan, so the log file keeps the size of its largest write; deleting the old scans (`prune`) leaves free pages that the file keeps. The file size the UI shows includes the log.

The retention is one value for all projects (`[snapshots] retention_count`). A small project can keep five scans cheaply, vscode-main cannot. The product owner asks that the number of kept scans can be chosen per project (2026-11-30). The details of the options are in `entscheidungen/db-groesse-verkleinern.md` of the project folder.

## Options

1. Lower the global default. Costs the history of every project.
2. A retention per project, stored in the project file (like the scope, ADR 0102), with the global value as default.
3. Keep five scans but thin out the old ones (delete their references and fingerprints). The comparison needs the references of the older scan (impact, ADR 0097), so this is its own decision; not part of this one.
4. For the space outside the tables: truncate the log after every scan (A1), and offer a compacting of the file on request (A2). Turning on `auto_vacuum` needs a `VACUUM` of the whole file first, so it is not done automatically.

## Decision

Options 2 and 4.

1. **Retention per project.** The table `project_settings` (key, integer value) in the project file (ADR 0095, one migration) holds the key `retention_count`. A project without the key uses `snapshots.retention_count`. The value is 1 to `snapshots.retention_max` (new, default 20); 0 is the error PRJ-104 (`project_retention_invalid`). Removing the project removes the value with it; a scan does not touch it, as with the scope.
2. **Effect.** The next scan reads the value of the project instead of the global one (`prune_before_load`, the final prune and the scan log use the same number). A lower number deletes the older scans at the start of that scan, a higher one keeps more from then on. Nothing is deleted when the number is saved.
3. **Commands.** `retention.get` (read) returns the effective value, whether it is the project's own or the default, the scans that are kept and the size of one copy (from the last `db-sizes` measurement of the file, else the size of the file divided by the kept scans, as an estimate). `retention.set` (manage, with the token) takes the project and a number or null (back to the default). The console has `codeskimr retention [project] [--set N | --default]`; the UI has a card "Kept scans" on the tab "Scan" of the project page. Because a lower value deletes data, the UI asks for confirmation ("N older scans are deleted by the next scan"). `snapshots.retention_count` itself stays a setting that the UI does not change (ADR 0118), because it is global and deletes.
4. **A1: the log is cut back.** The connection sets `journal_size_limit` (`storage.wal_size_limit_mb`, default 256) and a scan ends its write with `wal_checkpoint(TRUNCATE)`. This changes no format and no query; a failing checkpoint (a reader holds the log) is logged and not an error.
5. **A2: compacting on request.** The command `projects.compact` (manage) and `codeskimr compact [project]` run `VACUUM` on the file of a project that is not scanned and not read by a long measurement. It needs free disk space about the size of the file, so the command checks that first and says so (STO code, new). The UI offers it in the dialog of the sizes ("Shrink file") when the free pages are more than a tenth of the file. It is never started by itself.
6. **Not part of this decision:** thin old scans (option 3), smaller reference rows and indexes that are built on first use (ADR 0125, in progress), compression.

## Consequences

- vscode-main with a retention of 2 and A1: the file goes from 33.7 GB to roughly 9 GB after the next full scan (estimate from the measurement above); the old scans are deleted as part of that scan, the step "prune before load" gets shorter.
- A project with a retention of 1 cannot be compared with an older scan (CMP-201, as today for a project with one scan). The card says so.
- One migration, one new table, two read-write commands and a new error code; BLUEPRINT 6.2 (retention) and the error catalogue are updated.
- The truncate at the end of a scan adds the time that SQLite needs to copy the last log content into the file; it was due anyway, so the next read does not get slower.
- `VACUUM` rewrites the whole file and can take many minutes for a large one; that is why it is an action of its own with a check of the free space.
