# 0192 – The dependency matrix as a third view of the dependencies page

Status: accepted (the product owner chose "modules first" on a decision card on 2026-12-06; mock 78; the product owner chose all six visualisations of the mocks 78 to 83 for building on 2026-12-06; the bundled edges follow as ADR 0193).

## Context

The map of the dependencies page draws boxes and lines. With many modules the lines become a tangle, and a violation or a cycle is hard to find in it. A dependency structure matrix (DSM) shows the same facts in a grid that stays readable with hundreds of modules: row uses column, the number in the cell is the count of uses, and the order of the rows carries the meaning.

## Decision

1. **A switch of the view** on the dependencies page: "Map" (today's page, unchanged), "Matrix", and later "Bundled" (ADR 0193). It is a second switch beside the existing level switch; the matrix is shown for the level "Modules". On another level the entry "Matrix" is disabled with a tooltip that says so (UI rule: unavailable but visible).
2. **Data: no new command.** The matrix is drawn from the answer of `graph.modules` (the modules with their layer, the links with count, `violates_layering` and `in_cycle`) and from `graph.module_places` for the places of one cell. The matrix therefore shows the modules that `graph.max_modules` keeps; the note "n more modules" of the map tells how many are left out. Cycles and violations are found among all modules, as on the map.
3. **Order.** The rows and columns are the same list. Modules are grouped by layer, the layer that the others use first (the lowest layer of the map), the top layer last; a module of no layer forms the last group. Inside a group the modules are ordered by depth: a module that uses nothing stands first, a module that uses others stands after them; modules of a ring (strongly connected) are ordered by name. A dependency along the allowed direction therefore lies below the diagonal, and a dependency against the order lies above it.
4. **Cells.** The number is the count of uses; the colour of the cell grows with the count (a ramp with a fixed number of steps, never colour alone: the number stays in the cell). A cell above the diagonal that breaks a layer rule is red, a cell on a ring is framed in orange. Both marks are written in the legend and in the side panel as words ("Rule", "Layer", "Cycle"), so the colour is not the only carrier. The diagonal is empty.
5. **Interaction.** A click on a cell selects it; the side panel names the relation, the count in both directions, the kind (Cycle / Violation), the layers and the places (name of the symbol, click opens the Explorer; the places come from `graph.module_places`). Hovering a row or column marks both. The cursor keys move the selection. With a module search the matching rows and columns are marked and the rest dimmed. "Group by layers" can be switched off (then the order is by depth only); collapsing groups for very many modules is not part of this step (the grid scrolls). "Copy as Markdown" copies the table of the visible cells.
6. **Scale.** The grid scrolls in both directions with fixed row and column heads; the cell size is a token of the design (a CSS value of the screen), the colour ramp is a fixed number of steps in `consts.ts` (no literals in code). The page keeps its rules for tables (sorting does not apply to a matrix; the head text is not cut).
7. **Not in this step.** The level "Files" of the mock (rows are files) needs a file-level module report from the server and is a separate step with its own measurement. Until then the entry "Level" of the matrix offers "Modules" only.
8. **Texts, accessibility, manual.** All texts in `locales/de` and `locales/en` (graph.ftl). The grid is a real table with row and column heads, so a screen reader reads "row Cart, column Orders, 2". The manual gets one section in the product description.

## Consequences

- No change of the server, the database or the scan; the feature costs only the frontend and the texts.
- The matrix inherits the limit of `graph.max_modules`; a project with more modules shows the most referenced ones and says so. If that is too little for the matrix, the limit becomes its own parameter in a later change.
- The file level and the module level of the matrix and the bundled view (0193) share the data of one dependency list; the shape of that list is decided in 0193 so that both stay consistent.
