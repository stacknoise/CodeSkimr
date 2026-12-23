# 0280 – Layers can share a row or stand in a side lane

Status: proposed on 2026-12-23; the product owner chose the variant "B with side lane" of mocks 141 to 143 (`mocks/parallele-schichten/`) in the thread of the same name. Label `blueprint-change`: it refines blueprint 4.2 and ADR 0031.

## Context

The order of the `[[layers]]` decides two things today: which layer owns a name (the first that matches wins) and the row of the layer in the pictures (one row each, outer layers on top, ADR 0031). Layers that stand beside each other in a real project, such as `i18n` and `driven adapters` (neither may use the other) or `web`, `tools` and `examples` beside the Rust crates, therefore look as if one lay above the other. The rules cannot say it either way: `may_use` (ADR 0054) already lets two layers ignore each other, and every dependency between them is a violation. Only the pictures lack the idea.

## Decision

1. **A layer can have a `level`** in `.codeskimr.toml`: a whole number from 1 up. Layers with the same number share one row, in the order of the list; rows are drawn in the order of their numbers, outer rows on top. A layer without `level` is in the row of its place in the list plus one, so a file without levels is drawn as before and nothing has to be migrated. Gaps between numbers do not leave empty rows. `level = 0` or a text other than `"side"` is `CFG-101`.
2. **`level = "side"` is the side lane.** A layer in it belongs to no row. The map draws the side layers in a column beside the rows (one box under the other, in the order of the list) inside one stripe of its own. Their order in the lane has no meaning.
3. **Levels change nothing about rules.** `may_use`, `violates_layering`, `check_conventions` (CHK-103) and the rules of ADR 0104 do not read the level. A dependency between layers of one row or between a side layer and a row is a violation exactly when `may_use` does not allow it; without a `may_use` there is no limit, as before. The order for the owner of a name stays the order of the list.
4. **Where the level is edited.** The layer editor ("Layers") gets a dropdown "Position" for every layer (own row, level 1 to n, side lane) and a preview of the rows beside the lists; the three columns of the screen can be resized by dragging. `layers.get` and `layers.set` carry `level` (a number or `"side"`, left out for none). `layers.set` writes what it gets; the tools that rewrite the layers as a whole (`edit_architecture`) keep the `level` of a layer of the same name.
5. **Storage.** The project table `layers` gets the column `level` (migration 0064): NULL for none, the number for a row, 0 for the side lane.
6. **Where the level is drawn.** The dependency map (`graph.layers`): the stripe of a row is shared by its layers (their `bands` have the same `rank`, `y` and `height`), the side lane is a `lane` band with `x` and `width`. The module map takes the row from the level. The picture of the layers (files and modules as cells), the matrix and "Suggest layers" follow in later packages; until then they treat the layers in the order of the list, as before.

## Consequences

- Existing project files and databases work unchanged. A project with levels written by this version and read by an older one fails to read the file; the file has to be edited by hand there.
- `layer_map` returns `side` next to `names` and `layout`; code that reads the boxes of `graph.layers` finds the side boxes after the rows (rank after the last row).
- `BandOut.rank` is the rank of the boxes in the layout (rows counted by their level), no longer the position of the layer in the list. The colour of a row follows the rank, so a layer without boxes (no namespace matched) takes no row of its own any more; files without `level` that have no such layer draw as before.
- The arrows (`links`) to a side layer end at its box in the column, because the box of a side layer is a normal box of the layout (checked by eye on the built map, Mock 142 B, and by the `graph_wrap` tests).
- MCP: `get_architecture` and `edit_architecture` do not show or write `level` yet. `edit_architecture` keeps the level of a layer that keeps its name (`with_exact_layers_keeping_levels`); a renamed layer loses it. A level in the MCP tools is a later package.
- A layer without `level` at list place 2 stands in row 3; if another layer has `level = 3`, both share that row. The preview of the editor shows this, the manual says it at the field "Lage".
- No new dependency; one migration.
- Open for later packages: the layers picture, the matrix groups, and "Suggest layers" proposing parallel layers for namespaces that do not use each other.
