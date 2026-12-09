# Dependency map

The dependency map shows the **layers** of the active project as boxes and how they depend on each other. It answers: does the program follow its architecture, and where not?

It needs layers. Set them in the UI (the hint on the empty map leads there) or declare them in `.codeskimr.toml`, and scan again ([Projects and scan](projects-and-scan.md#layers)). Without layers the screen says "No layers to show".

## Reading the map

![The dependency map with its layers](../../screenshots/visual/graph-petrol.png)

- One box per layer, one row per layer, outer layers on top (the order of your `[[layers]]`). The layer bands have a small gap between them. The side panel at the right is always there: without a selection it says "Nothing selected" and the map does not jump when you select or clear a box.
- A line between two boxes means "uses". Its label counts the references behind it.
- If two layers use each other, the two lines run side by side, each with its own number.
- Dashed lines are probable dependencies. They are thin and grey and turn yellow only where they touch the selected box.
- The legend explains every kind of line, also the thin grey ones ("other dependency"). A click on a legend entry hides that kind of line; the entry turns grey and is struck through, and a second click brings the lines back. The totals under the map still count every line.
- A second click on the selected box clears the selection. The choice is kept while the browser window stays open.
- Lines against the declared layering are marked in the violation colour, and the legend shows how many there are. A banner above lists the violations ("Show" selects them). Lines that belong to a cycle are marked only while a module is selected, and then only those that touch the selected module; without a selection they stay grey.

The layout is calculated by CodeSkimr (layered drawing), so the same project always gives the same picture.

**Which questions the map answers.**

| Question                                      | What you see                                                                                                                                        |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Does the project keep to its layering?        | There is no red line. Every red line is a dependency the layer rule forbids; the number on it says at how many places.                              |
| Which layer is the foundation, which the top? | A layer with many lines going out but few coming in sits on top. A layer that many lines lead into carries the others: a change there reaches many. |
| How tightly are two layers tied together?     | Two lines side by side with numbers in both directions mean both layers use each other. That is often the first step towards a cycle.               |
| What does a change in a layer reach?          | Select the box. "Used by" names the layers that feel a change there.                                                                                |

_Example:_ A project has the layers `ui`, `service` and `data`, and `ui` may only use `service`. You see a red line from `ui` to `data` with the number 7. Select the box `ui`: the side panel names `data` under "Uses", and "Show" in the notice at the top selects the violations. Seven places in the UI reach past `service` to the data; those seven places are your task list.

## Using it

- Mouse wheel zooms; drag the empty background with the left mouse button (or use the middle button or hold `Space`) to pan; `F` (or the button "Fit to view") fits the map to the window.
- Click a box to select it. Its lines are coloured by direction ("uses" and "used by"), all other lines turn weak. The side panel shows the layer, its number of references, what it **uses** and what it is **used by**, each with the count.
- The level "Layers" (default), "Namespaces", "Modules" or "Type focus" in the toolbar reloads the map. The toolbar stays when a project has no layers, so the other levels can still be chosen. With only one layer the map says that a dependency map needs at least two.

**Level "Namespaces".** It is built like the type focus:

- One namespace stands in the middle (at first the one with the most references), the namespaces that use it above, the ones it uses below.
- A click selects a box and shows the details at the right, a double click makes it the middle.
- A name is split at its dots: the box shows the last part, the rest is the small breadcrumb.
- More than 24 neighbours per side are cut and noted. Long rows wrap into several lines (`graph.row_boxes`).

**Level "Type focus".** It shows one type in the middle (its name in the box, the namespaces as a small breadcrumb below, the rows centred on the type), the types that use it above and the types it uses below. It is available when the explorer has a type selected. More than 12 types per side are cut and noted.

The levels "Layers", "Namespaces", "Modules" and "Type focus" are shown in every view (map, matrix, bundled, picture).

- A click on a level leads back to the map of that level.
- What does not work on a level is greyed out and a hint says why.
- The on/off switches sit in the menu "Display", which shows the number of options that are on and stays open while you switch.
- The switch "all connections weak" shows or hides the lines that do not belong to the selection; "violations only" hides every line that does not break the layering.

More controls:

- Boxes that are not connected to the selected one step back (they turn faint; hover or focus makes one fully visible again).
- `Enter` with a layer selected opens the explorer for the project.

## Modules

The level "Modules" in the toolbar shows the namespaces of the project as modules, one box per module in the row of its layer (ADR 0108). The panel at the right has a table and three lists:

- **Table.** For every module: how many places in other modules use it (`in`), how many places in it use other modules (`out`), its **stability** `out / (in + out)` and its number of types. A stability of 0 means many depend on the module and it depends on little, so it should change rarely; 1 means the opposite. A module without any dependency has none. The unit is places in the code, not distinct modules or types.
- **Cycles.** Modules that depend on each other in a ring. Each cycle names the dependencies to take away to end it, the one with the fewest places first; this is a suggestion by the number of places to change, not a statement about which direction is right.
- **Against the layering** and **Stands out.** Dependencies between modules that the layers do not allow, and modules that many places use and that depend on a clearly less stable module.

Code that lies outside every namespace (for ABAP the files directly in the starting folder, the root package) forms the module **(root)**. It is listed, drawn and counted like any other module, in the matrix, the map, the bundled edges and for agents; its name is `(root)` there (ADR 0201).

More modules than `graph.max_modules` are not drawn or listed (the most referenced stay). Cycles and the two lists always count all modules.

The button "Show the places" under a dependency that ends a cycle, or that goes against the layering, lists the places of that dependency: file and line, and which symbol of one module uses which symbol of the other. It lists at most `graph.max_places` of them and says how many more there are.

The same numbers are available outside the UI:

| Where        | How                                                                                                   |
| ------------ | ----------------------------------------------------------------------------------------------------- |
| Command line | `codeskimr modules` (`--json` for scripts); `--from` and `--to` name a dependency and list its places |
| Agents (MCP) | `get_dependencies` with `level` `module`; `from_module` and `to_module` name a dependency             |

**What you can read from the module view.** The table answers three practical questions.

- _Where is it safe to change?_ Modules with stability close to 1 depend on a lot and are used by little; a change there stays small.
- _Where is it risky?_ Modules with stability close to 0 are used by many; change them with care.
- _What stands in the way of a clean structure?_ A cycle shows modules that can only be understood and changed together, and the suggestion names the dependency that is cheapest to remove.

_Example:_ The module `billing` has `in` 42 and `out` 3, so stability about 0.07: it is used almost everywhere and needs hardly anything itself. Plan changes to its public interface as a task with a checklist, not on the side.

## Matrix

![The matrix of the modules with a selected cell and its side panel](../../screenshots/matrix/matrix-petrol.png)

The switch "View" at the left of the toolbar changes the picture from the map to the **matrix** (ADR 0192). The matrix is available for the level "Modules"; on another level the entry is greyed out and its tooltip says so.

The matrix is a table with the same modules as rows and as columns. A row uses a column, and the number in the cell is how many places use it. The modules are grouped by layer, the layer that the others use first, and inside a layer the modules that use nothing come first. A dependency in the intended direction therefore lies below the diagonal; a dependency that goes back lies above it. A cell that breaks the layers is red, a cell that belongs to a cycle has an orange frame, and the colour of the other cells gets stronger with the number of uses. The number is always written in the cell.

A click (or the cursor keys) selects a cell. The panel at the right then names:

- the two modules, the number of uses and the number in the opposite direction,
- whether the relation is allowed, part of a cycle or a violation,
- the layers, and it lists the places in the code.

More controls of the matrix:

- "Group by layers" can be switched off.
- The search field marks the matching modules and dims the others.
- "Copy as Markdown" copies the table.
- A line under the heading counts modules, relations, violations and cycles. The panel lists every violation of the layers as a button that selects its cell.
- From 60 modules on, a press on the name of a layer folds it away; a button above the table shows it again.
- The matrix draws the modules of the level "Modules" and, like it, at most `graph.max_modules` of them.

**Reading a large matrix.**

- The heads stay in view while the grid scrolls: the module names at the top, the layer, the name and the path at the left. A row shows the name of a module and, apart from it and in grey, its path; a column shows the name only, and the head is as high as the longest name needs.
- The row and the column under the pointer are marked with their heads, and the tooltip of a cell names both modules in full.
- "Zoom" makes the cells smaller or larger.
- "Only modules with relations" leaves out the modules that use nothing and are used by nothing.
- A small overview at the bottom right (from 30 rows on) shows the whole matrix with the part on the screen framed. A press on it moves the grid there.

**Folders.** The modules whose names share the same path (`frontend.src.views.room` has the path `frontend.src.views`) and lie in one layer form a folder.

- From 20 modules on the matrix starts with the folders closed: one row and one column per folder, and the number is the sum of the uses between the modules of two folders.
- A press on the name of a folder opens it and shows its modules.
- The two icons in the top left corner of the matrix ("Open all folders" and "Close all folders") do it for all. "Group by folders" switches the folding off.
- A press on a cell of a closed folder lists the pairs of modules behind it; a press on a pair opens both folders and selects it.

**Focus.** A press on the name of a module in a head, or the button "Focus on …" in the panel, shows only this module, the modules it uses and the modules that use it (at most 40, the strongest first). The overview then shows the whole matrix with the place of the module marked. The dropdown "Show" goes back to the whole matrix.

The dropdown "Level" next to the switch "View" lets the matrix and the bundled view draw **files** instead of modules. A file stands in the layer of its module; a dependency is the number of references from one file to another. At most `graph.max_files` files are drawn (the most referenced stay), cycles and violations count all files. The places in the code of a relation between two files are not listed yet; on the level "Modules" they are.

**What you can read from the matrix.**

- _Are there paths back?_ A cell above the diagonal is a dependency against the intended direction. If the area above the diagonal is empty, the layering is clean.
- _Who depends on whom?_ A full row means this module uses many others. A full column means many use this module; it is a hub.
- _Are there cycles?_ Orange frames mark cells that lie in a cycle. Two cells that mirror each other across the diagonal and are both filled are the simplest case: A uses B and B uses A.
- _Where does coupling gather?_ Dark cells show the strongest relations; a block of dark cells near the diagonal is an area that is easy to split off.

_Example:_ In the row `web.checkout` you see a red cell in the column `data.orders` with the number 4. A press names the places: four calls that bypass the service boundary. The side panel shows the opposite direction is 0, so you resolve it by routing the four places through the module `service.orders`.

## Bundled edges

![The bundled edges of the modules](../../screenshots/bundled/bundled-petrol.png)

The third entry of the switch "View" shows the **bundled edges** (ADR 0193), for the level "Modules". The modules stand on a circle, grouped by layer with an arc for each layer. A line is a dependency between two modules; lines with a similar path run as one strand through the middle, so a large project does not turn into a tangle. The slider "Smoothing of the bundles" goes from loose lines to tight strands.

Choose a module, in the picture or in the list at the right, and the lines stand out: what it uses, what uses it, and every violation of the layers (red, always visible); the rest is faded. The panel names whom the module uses, who uses it, the number of violations, a cycle, and its strongest relations; a press on one of them chooses the module on the other side. "Only violations" shows just the red lines. The picture is good for the overall shape; for exact numbers use the matrix.

**What you can read from the bundled edges.** The picture is for the overview: are there strands running across the whole project? A thick strand between two groups of modules shows strong coupling. A module with many lines in all directions is a hub; select it to see whether its edges are red. Red lines are violations of the layers and always stay visible. For exact numbers and the places in the code, use the matrix.

_Example:_ You select the module `util`: the lines show that almost every module uses it and it uses nothing itself. That is healthy. If `util` used a module of a higher layer, that line would be red.

## Picture of the layers

![The layers as bands with their modules and the arrow between them](../../screenshots/layers-picture/layers-picture-petrol.png)

The switch "View" also offers the **picture** of the layers (ADR 0196) on the level "Layers"; on another level the entry is greyed out. Like the map it zooms with the mouse wheel and pans by dragging; "Fit to view" shows it whole again, and the legend sits under the picture.

**What the picture shows**

- Every layer is a band, the outermost on top, with its modules as small boxes (name and number of files) and the layers it may use in the head of the band.
- Between two bands one arrow shows how many references go from one layer to the other. A grey arrow is allowed.
- A red arrow breaks the layer rule or a rule of the screen **Rules**. It is drawn beside the bands in between if it skips some.
- Modules that belong to no layer stand in a dashed column on the right, with dashed arrows to the layers they use. No rule judges them.

**Chips and notes**

- A cycle between two modules of one layer and a broken rule inside one layer appear as chips under the modules.
- A cycle that runs through several layers has no chip; it is listed on the tab "Modules" of the dependency map.
- A break that only the dependency map sees, without a rule, is marked "Presumed" in the side panel.

Pressing a red arrow or a rule chip selects it. The side panel names the two layers, the rule, the number of places and the check, and lists the places as pairs of symbols; a name opens the symbol in the explorer. **Show** switches between all arrows and the violations only; the legend hides a kind of line. Until the project is scanned and has layers, the picture says what is missing. Only references that are certain are judged, as on the screen Rules.

**What you can read from the picture of the layers.** It is the version for people who do not think in tables: what may each layer use? Which arrows are allowed, which are not? A band without a red arrow is clean. A red arrow names two layers, the rule and the number of places; the side panel lists the places as pairs of symbols, so you know where to start. Modules in the dashed column belong to no layer: that is the list of what you still should assign.

_Example:_ You see a red arrow from `Interface` to `Data` with the number 3 and the rule "Interface may not use Data". A press lists three pairs, for instance `OrderView.load` uses `OrderTable.read`. A press on `OrderView.load` opens it in the Explorer, and you route the access through the service layer.

## Known limits

A note under the map says when some imports name a package of the same cargo workspace but no symbol of it (for example because the build generates the symbol), with the number and the packages. The map counts such an import as one dependency on the package as a whole, so the lines are complete, but what is used of the package stays unknown. `get_architecture` and `check_rules` give the same numbers as `unresolved_uses`.

The map shows layer relations only. A line counts as "against the layering" when its source layer has a `may_use` list that does not name the target layer ([Projects and scan](projects-and-scan.md#layers)); a layer without `may_use` has no limit. Use the map as a hint, not as a verdict.
