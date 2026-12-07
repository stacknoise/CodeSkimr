# 0195 – The code map: files as areas, sized by lines, coloured by complexity

Status: accepted by the product owner on 2026-12-07 (mock 79, chosen by the product owner on 2026-12-06 with "all six visualisations"). It sits on the statistics screen next to the hotspots (ADR 0194) and reads the newest snapshot like the other tabs of ADR 0081.

## Context

The rankings of the statistics screen show the heaviest files one by one. They do not show how the weight lies over the whole project: where the big areas are, which of them are hard. A treemap shows both at a glance: every file is an area, the area is its size, the colour says how hard it is.

## Decision

1. **Tab "Code map"** on the statistics page (it stands left of "Hotspots"). It shows the files of the newest snapshot as a treemap (squarified layout): area = lines of the file, colour = the highest cyclomatic complexity of its callables, in six bands relative to the limit `metrics.cyclomatic_medium_max` (up to a quarter, a half, three quarters, the limit, one and a half times the limit, above).
2. **Groups.** The files are grouped by their folder, cut at the second level (`src/vs/editor/x.ts` stands in the group `src/vs`; files in the root or one folder deep stand in the group of that folder or in `.`). The outer frames are the groups with their name and their lines, the inner areas are the files. A folder is no module of the dependency map, so the first step does not say "module"; the module grouping of the mock follows with the module map.
3. **Command `stats.code_map`** (read only, REST like the other `stats.*` commands): the files of the newest snapshot with path, language, lines, highest complexity and the first type (for the jump to the explorer), every file counts, test files too (the map shows where the weight lies, not what is used), the largest first, at most 2000 files (`CODE_MAP_LIMIT`, a constant); `total` names all files, `others_loc` the lines of the files beyond the limit, which the screen shows as a note.
4. **Screen**: a click or `Enter` on an area selects the file; the panel at the right shows path, group, lines, complexity, the limit and a button to the explorer (the name of the file is the jump). Small areas show no text; the tooltip names every file. The colour legend names the six bands. Keyboard: every area is focusable, as in the hotspots. Texts in de and en; manual de/en.
5. **Not in the first step** (the mock names them as choices): the colour "violations of the convention check" (shown greyed out with the tooltip "This colour follows in a later version", because no check result is stored with a scan yet), the colours "age" and "change frequency", the level "symbols", and the list of the heaviest symbols in the panel. Each needs figures or a stored check that do not exist yet; they are separate decisions. The area stays "lines".
6. **Limits of the layout**: the layout is computed in the browser from the answer; 2000 areas stay responsive. A project with more files shows the largest 2000 and says so.

## Consequences

- No new table, no migration: the answer is read from `files` and the metrics of the newest snapshot.
- The answer names the newest snapshot, so a project that was never scanned shows the hint of the other tabs.
