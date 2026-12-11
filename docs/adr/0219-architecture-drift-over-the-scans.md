# 0219 – Architecture drift: layer violations, cycles and coupling over the scans

Status: accepted (the product owner accepted it on a decision card on 2026-12-10; mock 93, chosen by the product owner on 2026-12-10 from the concept `entscheidungen/analysefunktionen-konzept.md`). Label `blueprint-change`. It carries out point 5 of ADR 0189 ("what is not stored yet") and adds the first reader of `trend_points`. It builds on ADR 0194 (hotspots read the same table), ADR 0171 (checked and assumed are shown apart) and the baseline of the rule check.

## Context

`trend_points` (ADR 0189) holds size, complexity and coupling of every scan, but not the two numbers that show whether an architecture erodes: the violations of the layer rules and the cycles between modules. They are computed on demand today (`check`, the rules page, the module graph) and never per scan. The product owner decided on 2026-12-10 that CodeSkimr does not read Git history, so a release or a rule change cannot be taken from tags or commits.

## Decision

1. **More figures per scan.** Migration 0049 adds nullable columns to `trend_points`: `layer_violations_new`, `layer_violations_old` (violations that are not in the baseline, and those that are: the "legacy" of the mock), `module_cycles` (strongly connected groups of two or more modules) and `rules_digest` (digest of the layer and rule configuration the scan was evaluated with). A column is `NULL` when the scan could not compute it (no layers configured, level of the scan too low, evaluation failed). `NULL` is a gap in the chart, never a 0. Scans before the update keep `NULL`; there is no back-fill, the series starts with the first scan after the update. Numbers only, no path or name.
2. **Computed by a step right after the scan** (`DriftStep`, like the alert step), from the final snapshot (after the second pass, which makes more references certain), by the same use cases as the rule check (no second implementation of the rules). The rules need the project file and the stored references, so the count cannot run inside the storage write; it updates the newest point of the snapshot. A failure is logged and never undoes the snapshot. A scan that found nothing changed copies the figures of the confirmed snapshot unless the rules digest changed; then it evaluates again. The cost is measured on vscode-main with the next release candidate.
3. **Markers without Git.** There are two kinds, both derived from `trend_points` alone: "program version" where `program_version` differs from the row before (a full scan after an update can make a jump, so the mark explains it) and "rules changed" where `rules_digest` differs from the row before. No release, no tag, no commit text. The marks are computed when the report is asked for, nothing extra is stored.
4. **Use case `drift.report`** in the application layer: input project, window (days or all), grouping (scan, day, week; the last point of a group counts), output the series per figure with markers, and a table "now / 30 days ago / 6 months ago" with a verdict per figure (better, worse, same, "better since version X"). A figure counts as "same" within a tolerance of 5 percent that lives in a constant of the application layer (`DRIFT_SAME_TOLERANCE_PERCENT`, no literal in code). Legacy is shown apart (switch "Show legacy apart"), and a change of the baseline is a "rules changed"-like marker so that a baseline update does not look like an improvement.
5. **Surfaces**, all from the one use case (principle "what the console can, the UI can"): page `/drift` in the UI (mock 93, entry in the sidebar after the statistics), `codeskimr drift <project> [--window] [--group] --json`, REST `GET /api/projects/{id}/drift`, one MCP tool `get_drift` (read only, no new right). Texts in de and en through Fluent, new errors in `errors/error-codes.toml`.
6. **Diagrams** follow the diagram rule of the product owner: zoomable and pannable, legend and line choice at the bottom, no overlapping texts (long names shortened, full name in the tooltip), marker labels move aside when they would touch. Colours from `design/tokens.toml`. Keyboard and screen reader get the table below the charts as the alternative.
7. **Retention.** The new columns follow ADR 0189 point 3: neither hiding, sweep nor `scan_log::trim` touches them. A project with several scans a day stays far below 1 MB in ten years; thinning is not needed.

## Consequences

- Schema version rises; an older build stops with `SchemaTooNew` on such a file.
- `docs/storage.md`, the manual (page "Architecture drift", without internals) and the table of sizes tooltip are updated.
- Packages: (1) migration, figures in the scan write, tests including the sweep test and the gap rule; (2) use case `drift.report`, CLI, REST, MCP with contract tests; (3) UI page with charts, markers, table, texts, manual. Package 3 starts when the shape of the report in package 2 is fixed.
- Risk: layer violations depend on the configured layers; a project without layers has only cycles and coupling, and the page says so instead of showing zeros.

## Change of 2026-12-10 (while building package 1)

- **"Without use" is not part of package 1.** The count of the statistics screen depends on the test folders, the approximate languages and the exception list (ADR 0101) of the screen. Counting it in the scan with other settings would show two numbers for the same thing. The column `unused_likely` follows in its own migration once the statistics screen and the scan share one function for the count; the chart row "Ohne Verwendung" of mock 93 appears then (a gap until then).
- Point 2 is as written above: a step after the scan, not part of the storage write.
