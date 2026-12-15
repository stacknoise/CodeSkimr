# 0189 – The key figures of every scan are kept for good, for the trend view

Status: accepted (the product owner decided on 2026-12-06 on a decision card that the figures are collected from now on, so that the trend view of 1.3 finds history; this ADR covers collecting only, there is no screen yet). It carries out the question 6 of `entscheidungen/erweiterungen-nach-1-0.md` (A3 "Trends over time", "durable key figures").

## Context

A project keeps only its newest snapshots (retention, ADR 0133); older ones are hidden and then deleted (ADR 0179). A trend over months needs the figures of scans whose snapshots are long gone. A trend view is planned for 1.3. If nothing is stored until then, the view starts empty. Storing a handful of numbers per scan costs next to nothing.

## Decision

1. **Table `trend_points`** (migration 0042), one row per scan: `project_id`, `snapshot_id`, `created`, `commit_hash`, `mode`, `program_version` and the figures. A scan that wrote a snapshot stores its row in the same write; a scan that found nothing changed stores a copy of the newest row of the snapshot it confirmed, with its own time, commit and mode, so every scan is a point on the time line.
2. **The figures** (numbers only, no path, name or source text; about 150 bytes a row):
   - size: `files`, `symbols`, `refs` (the totals of the snapshot), `callables`, `loc` (lines of the callables);
   - complexity: `cc_sum`, `cc_max` (cyclomatic, over the callables), `mi_avg` (maintainability index, mean over the callables);
   - coupling: `ce_sum`, `ce_max`, `instability_avg` (from the coupling rows of the snapshot);
   - `syntax_problems` (rows of `file_syntax_problems` of the snapshot).
   Callables are function, method and constructor, the same kinds that the measurement gives a body (`SymbolKind::is_callable`), so the roll-ups of types are not counted twice. An absent measure (no callable, no coupling) is 0, and a mean is `NULL`.
3. **Retention does not touch them.** `snapshot_id` is a plain number without a foreign key, and neither the hiding of a snapshot nor the sweep (ADR 0179) nor `scan_log::trim` deletes from `trend_points`. The rows go with their project only (`ON DELETE CASCADE`), so removing a project removes its figures (no data of a project that no longer exists is kept). A test fails if the sweep takes a row.
4. **No new limit.** The number of rows is the number of scans; a project with several scans a day gets about 100 KB in ten years. Thinning (a point per day) is for the trend view to decide, with the data in hand.
5. **What is not stored yet.** The violations of the convention check are not stored with a scan today (the check runs on demand), so they are not part of the first figures; adding them needs the check to run at scan time and is a separate decision (issue #1457).
   Decided by Anton on 2026-12-15 and built: the check runs after every scan that changed something, for folder projects, and four counts are stored (`convention_new`, `convention_held`, `convention_errors`, `convention_warnings`, migration 0056). The step analyses the files a second time, so it costs scan time of its own; the budget of ADR 0183 belongs to `codeskimr check` and not to the scan. Measured on this repository (about 350,000 lines of Rust and TypeScript, release build, 2026-12-15): a scan with a change takes 58 to 59 s without the step and 62 to 63 s with it (about +4 s, +6.5 %); the check alone takes 7 s. A failure of the step is only logged (`conventions_not_stored`). Limit: a scan that found nothing changed copies the counts and does not check again, so a change of `.codeskimr.toml` or of the baseline shows in the counts only from the next scan that changes a file. Figures of a snapshot that level 2 replaces later (`replace_level2`) stay as the scan wrote them.
6. **Nothing reads the table yet.** No screen, command or tool; the Rust side offers no query. The trend view adds that with its own ADR. The table is listed in the table of sizes with its tooltip (`projects-db-about-trend-points`).

## Consequences

- The schema version is 42; an older build stops with `SchemaTooNew` on such a file.
- The write of a scan runs one more aggregate over the measures of the snapshot (one pass over `metric_rows` of its callables and over its coupling rows); to be measured on vscode-main with the next release candidate.
- Scans before the update have no point; the series starts with the first scan after it.
