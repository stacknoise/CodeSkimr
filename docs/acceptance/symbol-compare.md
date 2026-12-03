# Acceptance: comparing two symbols side by side (ADR 0154)

State of 2026-12-03, `main` at `bf0df9f` (packages 1 to 5 of ADR 0154 merged: #1115, #1138, #1141, #1191). Verdict: **met** for the criteria below; open points are listed at the end.

## What was run

A real project, a copy of the folders `crates/application` and `crates/domain` of this repository (260 Rust files, 7,507 symbols, 59,228 references; level 2 not enabled). Built binary of `main`, own data folder (`CODESKIMR_DATA_DIR`), one `scan`, then `check` for the findings of `CHK-102` and `compare-symbols` on what it found.

## Results

| Criterion (ADR 0154) | Observed |
|---|---|
| Two symbols side by side with the rows of their difference | `check_metric_thresholds` against `check_graph` (finding of `CHK-102`, 92 %): `1 lines only on the left, 0 only on the right, 8 changed`, the head of each side with place and figures, `Similarity: 92 %`, then the rows in two columns marked `~` and `-`. |
| A place as a side, the way a finding names it | The same two functions as `path:first-last` (`validate.rs:79-90` and `validate.rs:68-78`): the same kind of rows (1 only left, 9 changed instead of 8, because the line range 79-90 was taken by hand and is longer than the function, which ends at line 88); no similarity, as for every place. |
| The similarity is the measure of `CHK-102` | 92 % for the pair that `check` reports with 92 %; the pair `McpLogLevel::label` and `TokenClass::label` reports 100 % in both. |
| The same symbol twice is refused | `CMP-401`. |
| Lines the file does not have are refused | `validate.rs:9000-9001` ends with `CMP-402`. |
| A file the scan does not read is refused and shows nothing | `.git/config:1-2` ends with `SRC-201`. |
| `--json` carries `schema`, `stale` and the rows | `schema` 1, `stale` false, `removed` 0, `added` 3, `changed` 4, `rows_skipped` false for the pair of `label` methods. |
| The jump from a finding of `CHK-102` | Covered by `ConventionsScreen.test.tsx` (button only active for `CHK-102`, click asks `symbols.compare` with the two places) and the e2e `ui-compare` in three themes (finding, then comparison with the title `file:line ⇄ file:line`). |
| The screen from the explorer | Covered by `CompareScreen.test.tsx` and the e2e `ui-compare` (button "Compare…", search in pick mode, then the screen); the images are in `docs/screenshots/symbol-compare/` and in the manual (chapters Explorer and Rules, de and en). |
| Registry, REST, console and screen agree | The console and the screen use the same command `symbols.compare`; `docs/cli.md`, `docs/compare.md` and `docs/ui.md` describe them. |

## Open points

- The screen was not clicked through by hand in a browser on this real project; its behaviour is covered by the component tests and the e2e tests on small projects.
- The text of `compare-symbols` printed the maintainability with all decimals (`mi 64.16102179839343`); found in this run, fixed together with this report (one decimal, as on the screen; issue #1196).
- The state of the comparison is not in the URL yet (issue #1142, ADR 0157).
