# 0220 – Change coupling: files that change in the same scans

Status: accepted (the product owner accepted it on 2026-12-11). It builds on ADR 0194 (hotspots, table `file_trend`) and ADR 0193 (file-level dependencies). Mock 89 (variant for scans, no Git).

## Context

Some files always change together without any reference between them: a template that mirrors the shape of an order, a SQL schema and its repository. The scan does not see that dependency. The product owner decided on 2026-12-10 that CodeSkimr does not read Git history, so the usual source (commits) is not available. ADR 0194 already keeps, per file and per scan, whether the content hash changed (`file_trend`).

## Decision

1. **Source: `file_trend`, no Git.** Two files are *changed together* in a scan if both have a row with `baseline = 0` for the same `snapshot_id`. No new table and no new migration are needed; nothing is stored beyond what ADR 0194 keeps (paths and numbers).
2. **Coarser than Git, said openly.** One scan can bundle several commits, so independent files can look coupled when the project is scanned rarely. The screen, the manual and every answer name the resolution ("per scan") and the number of scans read. A pair needs at least `min_shared` (default 5) shared scans.
3. **Noise filters** (inputs of the command with defaults held as constants, switchable in the screen): scans in which more than `max_files` (default 30) files changed are skipped (mass edits, formatting); scans written by another program version than the scan before are skipped (their hashes may change without a change of the file); window of the last scans (default 100, options 30/100/300). A scan of unknown version is never skipped for that reason.
4. **Measure.** For a pair A, B: `shared` = scans in which both changed; `coupling` = `shared / min(changes(A), changes(B))` in percent (how reliably the less changed file drags the other along). Ranking: coupling, then `shared`. Only files that still exist in the newest snapshot count.
5. **Hidden or visible.** Each pair is marked *hidden* if the newest snapshot has no certain reference between the two files in either direction (ADR 0193 file level, also across bridges), otherwise *dependency in code*. A filter "only without dependency" shows the hidden pairs.
6. **Query `stats.change_coupling`** (project, window, minimum, filters, limit); each pair carries its last three shared scans (time and number of changed files, no source text) for the side panel, so no second query is needed. Reachable over UI, REST, CLI (`codeskimr coupling <project> --json`) and MCP (one tool `find_change_coupling`, read-only). Paths and counts only.
7. **Screen**: a new tab "Change coupling" on the statistics page next to "Hotspots", no new sidebar entry (decided by the product owner on 2026-12-10; mock 89): KPI row, sortable table with column handles, jump to the explorer, side panel for the selected pair, switches as in the mock. Texts in de and en; new error codes are registered first.

## Consequences

- No schema change; an older build is unaffected.
- The pair query joins `file_trend` with itself per scan. The work is bounded by a fixed limit of 100 changed files per scan that no input can lift (the default of 30 can only be raised up to it, `max_files = 0` means the limit): pairs per scan grow with the square of the changed files, so larger scans are always skipped and counted as skipped, and each pair keeps only its three newest shared scans while it is collected; to be measured on vscode-main with the next release candidate.
- Renamed or moved files start a new series (ADR 0194), so their old pairs do not carry over.
- After an update of the program the first scan may mark many files as changed once; the version filter hides that scan.
- Less exact than Git: the manual states this and recommends reading the result as a hint, not as proof.

Note (ADR 0263, 2026-12-20): the decision that CodeSkimr reads no Git history is lifted for projects that switch Git information on; this ADR stays as the fallback for all other projects.
