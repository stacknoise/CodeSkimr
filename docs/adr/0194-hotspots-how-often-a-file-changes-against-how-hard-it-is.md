# 0194 – Hotspots: how often a file changes against how hard it is

Status: accepted (the product owner accepted it on 2026-12-06 on a decision card; mock 80, variant chosen by the product owner on 2026-12-06 with "all six visualisations"). It builds on ADR 0189 (key figures per scan) and ADR 0081 (statistics screen).

## Context

A file that is complex and changed often is where defects and cost gather. The statistics screen ranks by complexity and size, but not by how often code changes. The key figures of ADR 0189 are per scan and per project, so they cannot say which file changed. Snapshots are deleted by the retention (ADR 0179), so the history of a single file must be kept apart from them, as the key figures are.

CodeSkimr does not read Git history. "Changed" here means: the file had a different content hash in a scan than in the scan before. This is stated on the screen.

## Decision

1. **Table `file_trend`** (migration 0043), one row per file and per scan in which its content hash differs from the newest row of the same path in the same project (or the path has no row yet): `project_id`, `path`, `snapshot_id` (plain number, no foreign key), `created`, `content_hash`, `loc`, `cc_max` (highest cyclomatic complexity of its callables, 0 without), `baseline` (1 for the first row of a path, which is a first sighting and not a change). Rows go with their project only (`ON DELETE CASCADE`); retention, hiding and the sweep never delete them. Numbers and paths only, no source text.
2. **Written with the scan**, in the same write as `trend_points` (a scan that wrote a snapshot). A scan that found nothing changed writes nothing, so it is no change. Scans before the update have no rows; the first scan after it writes the baseline rows, so a project shows hotspots after at least 5 scans with the new version (below that the screen says so; `HOTSPOT_MIN_SCANS`).
3. **Query `stats.hotspots`** (project, window of the last 10, 30 or 100 scans, default 30): per path the number of changes (rows with `baseline = 0` whose scan lies in the window), the complexity now (newest row), the complexity at the start of the window, `loc`, and the rank. Files that no longer exist in the newest snapshot are left out. The quadrant limits are the share of changes (20 % of the scans of the window, a constant `HOTSPOT_CHANGE_SHARE_PERCENT`) and `metrics.cyclomatic_medium_max` of the metric thresholds, so a project that changes its threshold changes the red field. A second query `stats.hotspot_history` gives the series per scan for one path (complexity and changes) for the side panel.
4. **Screen**: third tab "Hotspots" on the statistics page (mock 80): bubble chart (x = changes, y = complexity, bubble = lines), red quadrant for hot spots, side panel with module, changes, complexity (now and before), rank, trend chip and the two series, "Show as table" gives the same ranking as a sortable table with jump to the explorer (UI principles of docs/ui.md). Texts in de and en. The level "Files" is the first step; the levels "Symbols" and the module filter follow in the same screen when the figures per symbol exist (not part of this decision). Each file in the answer also names its first type, so the name opens the explorer (the file itself has no place there).
5. **Console and MCP**: both commands are reachable over REST like the other `stats.*` commands. The statistics have no console command today, so none is added here; no MCP tool yet.

## Consequences

- Schema version 43; an older build stops with `SchemaTooNew`.
- The write of a scan runs one more insert over the files of the snapshot (compared by hash against the newest row of the path, index on `project_id, path, id`); to be measured on vscode-main with the next release candidate. The size is about the number of changed files per scan, not the number of files.
- Renamed or moved files start a new series; this is named in the manual.
- A full scan after an update of the program (new hashing or configuration) may mark many files as changed once; the screen shows no special case, the manual names it.

## Addendum: MCP tool `get_hotspots`

The ranking, the trend and the limits live in `codeskimr_application::hotspot_rank`; the view and the read-only MCP tool `get_hotspots` (permission `read`) use the same code, so both give the same order. The tool judges nothing by thresholds of its own: it lists `changes`, `complexity` and `trend` and leaves "hot" to the reader.

Note (ADR 0263, 2026-12-20): the decision that CodeSkimr reads no Git history is lifted for projects that switch Git information on; this ADR stays as the fallback for all other projects.
