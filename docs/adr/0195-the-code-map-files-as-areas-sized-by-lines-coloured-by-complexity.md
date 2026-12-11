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

## Change of 2026-12-11

With a real project of some thousand files the map showed hundreds of areas without a name, and the headings of narrow folders ran into their neighbours (decision 2 and 4 above). The product owner chose, from mocks 96 to 99, to look into one folder at a time (mock 97, variant B). Decisions 2 and 4 change, the rest stays:

1. **One folder at a time.** The map opens on the overview: one area for every folder group, sized by its lines, coloured by the complexity of its files weighted by their lines, with name, lines and number of files as far as they fit. A click on a folder (or `Enter`) opens it: the map then shows the subfolders as frames with their files inside, and the files lying directly in the folder as a frame of the folder's own name. A folder that holds nothing but one subfolder is passed.
2. **Way back.** Above the map the folders on the way are buttons (the last one is plain text), `Esc` goes one folder back, and a dropdown "Folder" (sorted alphabetically, "All folders" first) jumps to any group. The shown folder is kept while the tab is left and is forgotten when the project changes or when a new scan no longer has the folder.
3. **No text over text.** A heading is cut to the width of its frame (first "name · lines", then the name, then the name with "…"); a frame that is too small for a heading (under 84 × 40 units) has none, and its tooltip names it. A number is shown whole or not at all, never cut.
4. **Small areas are bundled.** Files (or, in the overview, folders) whose area would be under 34 × 16 units (60 × 34 for folders) become one hatched area per frame with the label "+ n". It keeps their lines and the highest complexity among them, and its tooltip names the count. The bundle is not a button.
5. No new command and no new table: the layout is still computed in the browser from `stats.code_map`. Zooming with the mouse wheel (mock 98) is not part of this step.

## Consequences

- No new table, no migration: the answer is read from `files` and the metrics of the newest snapshot.
- The answer names the newest snapshot, so a project that was never scanned shows the hint of the other tabs.
