# 0133 – The retention is set per project, and the project file gives its space back

Status: accepted (approved by the product owner on 2026-11-30 on the decision card "Yes, as in the ADR")

## Context

The database file of a large project is much bigger than what it holds. The measurement of `codeskimr db-sizes` for vscode-main (rc.7) lists tables and indexes of about 22 GB in a file of 33.7 GB:

- **Five copies.** `snapshots.retention_count` is 5, and a full scan writes every row again (ADR 0032 shares rows only for files an incremental scan carries over). 153.5 million rows in `symbol_references` are five times the 30.7 million references of one scan. One copy is about 4.4 GB, three quarters of it references and their three indexes. A small test project shows the same: every scan adds a whole copy.
- **About 11.7 GB outside every table and index.** That is the write-ahead log (the file `1.db-wal`), free pages (counted in the header of `db-sizes`), or both; the two are measured apart before the work starts (`db-sizes` shows free pages, the file sizes show the log). The program sets no `journal_size_limit` and does not truncate the log after a scan, so the log file keeps the size of its largest write; deleting the old scans (`prune`) leaves free pages that the file keeps. The file size the UI shows includes the log.

The retention is one value for all projects (`[snapshots] retention_count`). A small project can keep five scans cheaply, vscode-main cannot. The product owner asks that the number of kept scans can be chosen per project (2026-11-30). The details of the options are in `entscheidungen/db-groesse-verkleinern.md` of the project folder.

## Options

1. Lower the global default. Costs the history of every project.
2. A retention per project, stored in the project file (like the scope, ADR 0102), with the global value as default.
3. Keep five scans but thin out the old ones (delete their references and fingerprints). The comparison needs the references of the older scan (impact, ADR 0097), so this is its own decision; not part of this one.
4. For the space outside the tables: truncate the log after every scan (A1), and offer a compacting of the file on request (A2). Turning on `auto_vacuum` needs a `VACUUM` of the whole file first, so it is not done automatically.

## Decision

Options 2 and 4.

1. **Retention per project.** The table `project_settings` (key, integer value) in the project file (ADR 0095, one migration) holds the key `retention_count`. A project without the key uses `snapshots.retention_count`. The value is 1 to the larger of `snapshots.retention_max` (new, default 20) and the global `snapshots.retention_count`, so a global value above 20 is never refused for a project; 0 or a value above that limit is the error PRJ-104 (`project_retention_invalid`). The value lives in the project file and not in `.codeskimr.toml` of the project folder, because that file is versioned with the code and shared by a team, while the number of kept scans is a matter of one machine's disk. Removing the project removes the value with it; a scan does not touch it, as with the scope.
2. **Effect.** The next scan reads the value of the project instead of the global one (`prune_before_load`, the final prune and the scan log use the same number). A lower number deletes the older scans at the start of that scan, a higher one keeps more from then on. Nothing is deleted when the number is saved.
3. **Commands.** `retention.get` (read) returns the effective value, whether it is the project's own or the default, the scans that are kept and the size of one copy (from the last `db-sizes` measurement of the file, else the size of the file divided by the kept scans, as an estimate). `retention.set` (manage, with the token) takes the project and a number or null (back to the default). The console has `codeskimr retention [project] [--set N | --default]`; the UI has a card "Kept scans" on the tab "Scan" of the project page. Because a lower value deletes data, the UI asks for confirmation ("N older scans are deleted by the next scan") and the console prints the same sentence and asks, unless `--yes` is given. `snapshots.retention_count` itself stays a setting that the UI does not change (ADR 0118), because it is global and deletes.
4. **A1: the log is cut back.** Every connection that writes sets `journal_size_limit` (a fixed 256 MiB). The setting belongs to the connection, so it is set in `ProjectDb::prepared`, the one place that opens a connection for every process of the product (UI, console, MCP); the read-only connections write no log. A scan ends with `wal_checkpoint(TRUNCATE)` after its commit, with a short wait (5 s): a reader that still holds the log (for example the measurement of `db-sizes`) leaves part of it, which is logged and no error; the next scan cuts it. This returns only the log file, not the pages the old scans left in the file.
5. **A2: compacting on request.** The command `projects.compact` (manage) and `codeskimr compact [project]` run `VACUUM` on the file of a project that no scan writes. `VACUUM` writes a new copy, so it needs free disk space for the new file (about the used bytes) and for the log that grows meanwhile. The check is 2 × `used_bytes` of the last measurement (else of the file size) plus a reserve of 1 GiB; the command checks the free space of the disk first and fails with the new code STO-502 (`not_enough_space_to_compact`, class 5 like STO-501) before it touches the file. A `VACUUM` that fails or is stopped leaves the old file unchanged (SQLite works in a temporary copy and replaces the file only at the end). `VACUUM` needs the file alone: the command first reads the job register (ADR 0120) for a scan of the project in any process, and then tries `VACUUM` with a short wait: a reader that the register does not show, such as a long measurement of `db-sizes` in another process, or a writer, makes the file answer busy, which is reported as the existing lock error (STO-302, `transaction_conflict`) with the hint to wait for it. The UI shows the action "Shrink file" in the dialog of the sizes; it is greyed out with the reason as tooltip while a scan runs or when the free pages are less than a tenth of the file, and it says how much disk space it needs. It is never started by itself.
6. **Not part of this decision:** thin old scans (option 3), smaller reference rows and indexes that are built on first use (ADR 0125, in progress), compression.

## Consequences

- **Order matters for the size.** Deleting the old scans of a lower retention does not make the file smaller: SQLite keeps the freed pages in the file and the next scan reuses them. The file shrinks only after "Shrink file" (A2), which is why A2 belongs to this decision. For vscode-main (22 GB of objects in five copies, 11.7 GB outside them): A1 returns the log; a retention of 2 and one full scan delete three copies and leave about 13 GB as free pages; "Shrink file" then brings the file to roughly 9 GB (estimate from the measurement above). Without A2 the file stays at about its present size but stops growing.
- A project with a retention of 1 cannot be compared with an older scan (CMP-201, as today for a project with one scan). The card says so.
- One migration, one new table, three commands (`retention.get`, `retention.set`, `projects.compact`), the codes PRJ-104 and STO-502; BLUEPRINT 6.2 (retention) and the error catalogue are updated.
- The truncate at the end of a scan adds the time that SQLite needs to copy the last log content into the file; it was due anyway, so the next read does not get slower.
- `VACUUM` rewrites the whole file and can take many minutes for a large one; that is why it is an action of its own with a check of the free space.

## Addendum (2026-11-30, with the console and the card)

- **The console does not ask on the terminal.** `codeskimr retention --set N` saves a number that deletes scans only with `--yes`; without it, it saves nothing, says how many scans the next scan would delete and how to confirm, and the answer carries `saved: false` and `deleted_scans`. This works the same in scripts and needs no terminal reading. A number outside the limit is refused with PRJ-104 before that question.
- **A scan that finds nothing changed also prunes.** `confirm` deletes the scans beyond the number, as a scan that writes does, so a lowered number takes effect without a change in the code.
- **`projects.compact` takes the scan lock of the project** (`PRJ-302` while a scan runs, here or in another process, ADR 0120) instead of reading the register only; the console reads the register but writes no row (issue #963). The check of the free disk space asks for the one file.
- **Versions:** `PRJ-104` and `STO-502` are since 1.2.0.
