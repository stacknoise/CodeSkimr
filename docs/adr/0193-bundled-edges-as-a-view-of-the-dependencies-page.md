# 0193 – Bundled edges as a third view of the dependencies page

Status: accepted (the product owner chose "with the file level" on a decision card on 2026-12-07; mock 82; the product owner chose all six visualisations of the mocks 78 to 83 for building on 2026-12-06). Follows ADR 0192. The file level is the second package of this ADR (point 7); the first package is the module level.

## Context

The map of the modules turns into a tangle with many modules. A bundled picture (hierarchical edge bundling) puts the modules on a circle, grouped by layer, and lets dependencies with a similar path run as one strand through the middle. It shows the whole shape at a glance; exact numbers stay with the matrix (ADR 0192).

## Decision

1. **Third entry "Bundled"** in the switch "View", for the level "Modules", greyed out with a tooltip on other levels, like the matrix.
2. **Data: no new command in this step.** Drawn from `graph.modules` (modules with layer, links with count, `violates_layering`, `in_cycle`). The leaves of the circle are the modules, grouped by layer (the arc of a layer is the "parent"); a strand runs from a module through the layer arcs it passes to the module it uses. At most `graph.max_modules` modules, with the same note on the rest as the matrix.
3. **Bundling.** A dependency is a curve (B-spline through leaf, layer centre points and leaf) with the strength ("smoothing of the bundles") set by a slider, default 0.85, kept in the page state (not stored). Nothing is computed on the server.
4. **Selection.** Hovering a module lights its strands for the time of the hover; a click chooses it (a second click lets go) and keeps the strands lit. Chosen or hovered: its outgoing edges (petrol) and incoming edges (violet) stand out, the rest is faded; violations stay red always. The side panel names the module, who it uses, who uses it, violations and cycles, and lists the strongest relations; a click on a row names the modules involved, the name of a module opens the Explorer.
5. **Not only colour.** Direction is also in the legend and the side panel in words; the side panel carries the same facts as text, and its list of all modules is the way to choose a module with the keyboard (the picture itself is for the mouse).
6. **Filter "Only violations"** shows only the red strands.
7. **The file level is the second package.** The leaves of the mock are files. It needs a file-level report from the server (`graph.files`: files grouped by module, the dependencies between files with count, layer violation and cycle, at most a limit of files with the rest counted) and a switch "Level: Modules / Files" on the bundled view and the matrix. It is built in its own pull request after the module level and has its own measurement on a large project; until it is merged the level is "Modules".
8. **Texts and manual.** de/en in `graph.ftl`, a section in the manual (product description), colours from the design tokens.

## Change of 2026-12-07: the file level (point 7)

- **Command `graph.files`** (read): the files with the most references (`graph.max_files`, default 300, new in `[graph]`), each with its module (the namespace that owns most of its top-level symbols; with a tie the first by name, an approximation for files that hold several namespaces) and layer, the dependencies between files (certain references without tests, counted per pair of two different files), the marks `violates_layering` (the layers of the two modules do not allow it) and `in_cycle`, `files_more` and the number of rings. Rings and violations are found among all files.
- **Ports:** `ReferencePlaces` gets `file_edges` and `file_owners` (one SQL aggregate each, in `sites.rs`); the report is `codeskimr_application::file_report`.
- **Frontend:** a dropdown "Level" (Files, Modules) in the bars of the matrix and the bundled view. On "Files" the answer of `graph.files` is put in the place of the modules (`filesAsModules`), so both views are drawn by the same code. The layers (bands) are those of the modules.
- **Not in this step:** the places of a dependency between two files (a note says so) and the type level.
- **Measurement:** the SQL aggregates run once per request over the references of the snapshot, as `graph.module_places` does; the figures on a large project are added to the pull request.

## Deviations from the mock

- The leaves are modules, not files (point 7).
- "Highlight" is not a dropdown: a module is chosen in the picture or in the list (the list is the way for the keyboard, every entry is a button that reacts to Enter and Space).
- Incoming strands use the accent colour of the theme, not violet.
- The chosen module is kept when "Only violations" is switched.

## Consequences

- Frontend only; no database or scan change.
- The picture inherits the 200 module limit. The curve code is a small pure function with tests (path of a strand, order of the leaves).
- If the layer arcs prove too coarse as bundling stations, the namespace tree can serve as hierarchy in a later change.
