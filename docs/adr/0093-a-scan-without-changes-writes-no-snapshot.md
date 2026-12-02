# 0093 – A scan that finds nothing changed writes no snapshot

Status: accepted (decision of Anton of 2026-11-24, card "Soll ein Scan ohne Änderung keinen neuen Stand mehr schreiben?": "Ja, bestehenden Stand bestätigen"; after the hand test of 1.0.0-rc.6 of the same day, in which an incremental scan of `microsoft/vscode` without any change took 56.8 s)

## Context

An incremental scan (blueprint 7) analyses only the files whose hash changed. Everything after that ran all the same, also when no file had changed: the discover stage read every symbol of the newest snapshot, the resolve stage resolved the base lists of all files again against the whole symbol table, the measure stage measured every symbol, and the persist stage wrote a new snapshot, carried every row over to it, rebuilt the read models and pruned the oldest snapshot. In the hand test of rc.6 on Windows (`microsoft/vscode`, 16,717 files, no file changed) that was 15.3 s for the discover stage, 23.8 s for the resolve stage and 17.3 s for the persist stage, 56.8 s in all, for a result that is the snapshot the project already had.

## Options

1. Make each of the stages cheaper for a scan with few changes. That is worth doing, but the work still grows with the project when the answer is known after the discover stage.
2. Write a new snapshot that shares every row with the previous one, without resolving and measuring. The read models are stored per snapshot, so they would have to be copied or rebuilt, which is most of the time of the persist stage.
3. Stop after the discover stage: the newest snapshot is the result of the scan.

## Decision

Option 3.

- **When.** An incremental scan found nothing changed if the newest snapshot exists and the scan sees exactly its files, each with the stored hash and language. The pipeline compares them itself and does not rely on what the discovery adapter marked. A new file, a file that is gone, a file that could not be analysed before (its hash is not the stored one, or it is in no snapshot) and a scan that fell back to a full one (other naming rules, no stored names) are changes. A scan restricted to paths looks only at those paths, as before.
- **What runs.** The discover stage reads the files of the newest snapshot without its symbols (`ProjectRepository::latest_head`); the symbols are read only once a change is known (`snapshot_symbols`). The analyze, resolve and measure stages pass through. The persist stage writes no snapshot: it sets the creation time and the commit of the compared snapshot to those of this scan and its mode to incremental (`SnapshotStore::confirm`), in one statement. If another process wrote a snapshot in between, the compared one is no longer the newest; nothing is stamped and the scan fails with `STO-302` (retryable).
- **Layers.** The layers of a project are no scanned file (`.codeskimr.toml`), and the layer graph was built with every snapshot. Now the store builds the layer graph of the newest snapshot again when the layers of the project are saved with another value (`save_project`), which the scan does before it starts. Layers that changed therefore show after the next scan as before, with or without a changed file.
- **Settings.** A setting that goes into resolving or measuring (`scan.max_candidates`, say) applies to the names a scan resolves. An incremental scan resolved only the names its changes reached and the base lists, so such a setting has needed a full scan to apply everywhere before this decision too; a scan without changes now applies it nowhere.
- **What the listeners see.** The scan ends like any other: the stages report their progress, `SnapshotCreated` is published with the confirmed snapshot and says `unchanged`, the result of the scan names the warnings the snapshot stores, the alert step runs, the report of the scan is stored, and level 2 runs where the caller asked for it. `rescan` of MCP returns the id of the newest snapshot, which is a new id only if something changed.
- **The screen.** The progress card says "No file changed · N checked" where it said "0 of 0 files", when the end event says `unchanged`.

## Consequences

- A scan without changes costs the walk over the folder with the hashes and one read of the file list. Resolving, measuring and writing are gone (41 s of the 56.8 s above), and of the discover stage the read of all symbols.
- The history of snapshots holds one entry per change, not one per scan. The retention (`[snapshots] retention_count`) therefore reaches further back, and a scan without changes no longer prunes the oldest snapshot.
- The creation time of a snapshot is the time of the last scan that confirmed it, and its mode is the mode of that scan. Nothing but the screens reads the mode.
- What is left of the time is the hashing: every file is read to compare its hash. Comparing size and modification time first would need both stored per file (a migration) and trusts the file system; it is not part of this decision.
- A file that is left out for good (an encoding that is not read) is in no snapshot, so discovery sees it as new in every scan. The snapshot therefore records each such file with the hash and language it had (`snapshot_skipped_files`, schema version 21, issue #684), and a scan takes it as unchanged while it looks the same. A file whose failure may pass (a timeout, a locked file) is not recorded: the next scan tries it again. A snapshot written before schema version 21 has no such rows; the first scan after the update goes the whole way once and records them. As with the files of a snapshot, a version that learns to read such a file sees it again when the file changes or with a full scan, not with an incremental scan that finds nothing changed.

## Addendum 2026-11-27 (every scan is a row of the history)

Decision of Anton of 2026-11-27: every scan appears as its own row in "Letzte Scans" (screen, `codeskimr scans`, `scans.list`, MCP), also a scan that found nothing changed, shown with "0 changed". It changes the consequence "The history of snapshots holds one entry per change, not one per scan" and the way `confirm` records a scan; the rest of this ADR stands (no snapshot is written for such a scan).

- **Table `scan_log`** (schema version 26, `0026_scan_log.sql`): one row per scan with `snapshot_id`, `created`, `commit_hash`, `mode`, `duration_ms` and `files_changed`. A scan that writes a snapshot logs it as its own (in the same transaction); a scan that finds nothing changed logs the snapshot it confirmed, with `files_changed` 0 and the duration from the start of its discover stage (`Confirmation::began`). Several rows can therefore share one snapshot. The migration logs every snapshot that exists once, with what the snapshot row holds.
- **`confirm` keeps setting time, commit and mode of the snapshot row.** The snapshot row stays "the newest scan that saw this state" (freshness of the MCP answers, status of the project); the history reads `scan_log`, not these columns, so no information is lost.
- **Retention.** A log row goes with its snapshot (`ON DELETE CASCADE`). A snapshot keeps the row of the scan that wrote it (the oldest, with the real duration and changed files, which is never dropped) and at most the newest `snapshots.retention_count` rows after it; the writer drops the others when it logs a confirmed scan. No new setting: the history is bounded by retention times (retention plus one), and `keep` in the answer counts snapshots, which the screen says as "states". *Amended by ADR 0155: the bound becomes the newest `scans.recent_count` rows plus the row of the scan that created each kept snapshot, and the screen says "snapshots".*
- **Identity.** `ScanEntry` and the wire type `ScanOut` get `scan`, the id of the log row, unique in the list; `snapshot` names the state. Requests (`base`, `target` of the comparison, `--base`, `--target`) still name snapshots, which is what can be compared.
- **Comparison.** The default compares the two newest entries; if both name the same snapshot, the answer is a comparison of a snapshot with itself and says nothing changed (the screen shows "Nichts geändert" / "Nothing changed" instead of "the scans differ in no symbol"). A named snapshot stands for its newest entry, except that a base equal to the target stands for the oldest entry of that snapshot. `CMP-101` now means the base snapshot is newer than the target snapshot; the same snapshot twice is allowed. The screen names entries by `scan` and sends the snapshots.

## Addendum 2026-12-02 (a full scan that finds nothing changed)

Decision of Anton of 2026-12-02 (card "Soll auch ein vollständiger Scan ohne Änderungen nur bestätigen?", answer "Ja, außer bei neuer Programmversion"): a **full** scan that sees exactly the files of the newest snapshot, each with the stored hash and language, confirms the snapshot like an incremental scan and writes none. Until now only an incremental scan did, so "Full scan" in the menu of the tab Scan created a snapshot with 0 files changed.

- A full scan still writes a snapshot when the newest one was written by another program version (a new version can read the same files differently), when it has no stored names (other naming rules, `names_stored`), or when it was stored before the version was kept. `PreviousState::by_this_version` carries it, read from the `program_version` of the scan that wrote the snapshot (`scan_log`).
- Other naming rules than those of the snapshot (for instance another starting folder) also make the scan write a snapshot (`ScanRun::naming_changed`). A scan that confirms records its own kind: a confirmed full scan is logged and stamped as `full`, not as incremental.
- A setting that goes into resolving or measuring applies to a full scan only if a file changed; the decision "Settings" above holds for a full scan now as well.
