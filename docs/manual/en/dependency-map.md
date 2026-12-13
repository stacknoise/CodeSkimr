# Dependency map

The dependency map shows the **layers** of the active project as boxes and how they depend on each other. It answers: does the program follow its architecture, and where not?

It needs layers. Set them in the UI (the hint on the empty map leads there) or declare them in `.codeskimr.toml`, and scan again ([Projects and scan](projects-and-scan.md#layers)). Without layers the screen says "No layers to show".

The page has several views, and each one is described the same way: what it is for, how to open it, how to use it, what you can read from it and an example.

| View                                                    | Level                  | What it is for                                                  |
| ------------------------------------------------------- | ---------------------- | --------------------------------------------------------------- |
| [Map](#map)                                             | Layers                 | Does the project keep to its layering?                          |
| [Modules](#modules)                                     | Modules                | Where is it safe to change, where risky, where are the cycles?  |
| [Matrix](#matrix)                                       | Modules (or files)     | Which module uses which, with exact numbers?                    |
| [Bundled edges](#bundled-edges)                         | Modules (or files)     | What does the coupling of the whole project look like?          |
| [Picture of the layers](#picture-of-the-layers)         | Layers                 | What may each layer use, for people who do not think in tables? |
| [Path](#path)                                           | Any                    | How does the code get from one symbol to another?               |
| [Namespaces and type focus](#namespaces-and-type-focus) | Namespaces, Type focus | Who uses a namespace or type, and what does it use?             |

## Map

The map shows every layer as a box and every dependency between layers as a line. It is the view for the question whether the project keeps to its layering.

![The dependency map with its layers](../../screenshots/visual/graph-petrol.png)

### How to open

Open **Dependencies** in the left bar. The level "Layers" and the view "Map" are the default.

### Layout

- One box per layer, one row per layer, outer layers on top (the order of your `[[layers]]`). The layer bands have a small gap between them.
- The side panel at the right is always there: without a selection it says "Nothing selected" and the map does not jump when you select or clear a box.
- A line between two boxes means "uses". Its label counts the references behind it.
- If two layers use each other, the two lines run side by side, each with its own number.
- Dashed lines are probable dependencies. They are thin and grey and turn yellow only where they touch the selected box.
- Lines against the declared layering are marked in the violation colour, and the legend shows how many there are. A banner above lists the violations ("Show" selects them).
- Lines that belong to a cycle are marked only while a module is selected, and then only those that touch the selected module; without a selection they stay grey.
- The layout is calculated by CodeSkimr (layered drawing), so the same project always gives the same picture.

### Controls

- Mouse wheel zooms; drag the empty background with the left mouse button (or use the middle button or hold `Space`) to pan; `F` (or the button "Fit to view") fits the map to the window.
- Click a box to select it. Its lines are coloured by direction ("uses" and "used by"), all other lines turn weak. The side panel shows the layer, its number of references, what it **uses** and what it is **used by**, each with the count.
- A second click on the selected box clears the selection. The choice is kept while the browser window stays open.
- Boxes that are not connected to the selected one step back (they turn faint; hover or focus makes one fully visible again).
- `Enter` with a layer selected opens the explorer for the project.
- The legend explains every kind of line, also the thin grey ones ("other dependency"). A click on a legend entry hides that kind of line; the entry turns grey and is struck through, and a second click brings the lines back. The totals under the map still count every line.

The levels and the menu "Display" apply to all views and are described under [Levels and display](#levels-and-display).

### What you can read

| Question                                      | Answer                                                                                                                                              |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Does the project keep to its layering?        | There is no red line. Every red line is a dependency the layer rule forbids; the number on it says at how many places.                              |
| Which layer is the foundation, which the top? | A layer with many lines going out but few coming in sits on top. A layer that many lines lead into carries the others: a change there reaches many. |
| How tightly are two layers tied together?     | Two lines side by side with numbers in both directions mean both layers use each other. That is often the first step towards a cycle.               |
| What does a change in a layer reach?          | Select the box. "Used by" names the layers that feel a change there.                                                                                |

### Example

A project has the layers `ui`, `service` and `data`, and `ui` may only use `service`. You see a red line from `ui` to `data` with the number 7. Select the box `ui`: the side panel names `data` under "Uses", and "Show" in the notice at the top selects the violations. Seven places in the UI reach past `service` to the data; those seven places are your task list.

## Modules

The view "Modules" shows the namespaces of the project as modules, one box per module in the row of its layer. It is the view for the question where a change is safe and where it is not.

### How to open

Choose the level **Modules** in the toolbar.

### Layout

The panel at the right has a table and three lists:

- **Table.** For every module: how many places in other modules use it (`in`), how many places in it use other modules (`out`), its **stability** `out / (in + out)` and its number of types. The unit is places in the code, not distinct modules or types.
- **Cycles.** Modules that depend on each other in a ring. Each cycle names the dependencies to take away to end it, the one with the fewest places first; this is a suggestion by the number of places to change, not a statement about which direction is right.
- **Against the layering** and **Stands out.** Dependencies between modules that the layers do not allow, and modules that many places use and that depend on a clearly less stable module.

A stability of 0 means many depend on the module and it depends on little, so it should change rarely; 1 means the opposite. A module without any dependency has none.

### Controls

- The button "Show the places" under a dependency that ends a cycle, or that goes against the layering, lists the places of that dependency: file and line, and which symbol of one module uses which symbol of the other. It lists at most `graph.max_places` of them and says how many more there are.
- Code that lies outside every namespace (for ABAP the files directly in the starting folder, the root package) forms the module **(root)**. It is listed, drawn and counted like any other module, in the matrix, the map, the bundled edges and for agents; its name is `(root)` there.
- More modules than `graph.max_modules` are not drawn or listed (the most referenced stay). Cycles and the two lists always count all modules.

The same numbers are available outside the UI:

| Where        | How                                                                                                   |
| ------------ | ----------------------------------------------------------------------------------------------------- |
| Command line | `codeskimr modules` (`--json` for scripts); `--from` and `--to` name a dependency and list its places |
| Agents (MCP) | `get_dependencies` with `level` `module`; `from_module` and `to_module` name a dependency             |

### What you can read

| Question                                     | Answer                                                                                                                                      |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Where is it safe to change?                  | Modules with stability close to 1 depend on a lot and are used by little; a change there stays small.                                       |
| Where is it risky?                           | Modules with stability close to 0 are used by many; change them with care.                                                                  |
| What stands in the way of a clean structure? | A cycle shows modules that can only be understood and changed together, and the suggestion names the dependency that is cheapest to remove. |

### Example

The module `billing` has `in` 42 and `out` 3, so stability about 0.07: it is used almost everywhere and needs hardly anything itself. Plan changes to its public interface as a task with a checklist, not on the side.

## Matrix

The matrix shows as a table which module uses which, with the number of places in every cell. It is the view for exact numbers and for paths back against the layering.

![The matrix of the modules with a selected cell and its side panel](../../screenshots/matrix/matrix-petrol.png)

### How to open

The switch "View" at the left of the toolbar changes the picture from the map to the **matrix**. The matrix is available for the level "Modules"; on another level the entry is greyed out and its tooltip says so.

### Layout

- The matrix has the same modules as rows and as columns. A row uses a column, and the number in the cell is how many places use it. The number is always written in the cell.
- The modules are grouped by layer, the layer that the others use first, and inside a layer the modules that use nothing come first. A dependency in the intended direction therefore lies below the diagonal; a dependency that goes back lies above it.
- A cell that breaks the layers is red, a cell that belongs to a cycle has an orange frame, and the colour of the other cells gets stronger with the number of uses.
- A line under the heading counts modules, relations, violations and cycles.
- The matrix draws the modules of the level "Modules" and, like it, at most `graph.max_modules` of them.

### Controls

A click (or the cursor keys) selects a cell. The panel at the right then names:

- the two modules, the number of uses and the number in the opposite direction,
- whether the relation is allowed, part of a cycle or a violation,
- the layers, and it lists the places in the code.

The panel also lists every violation of the layers as a button that selects its cell.

**Display and search**

- "Group by layers" can be switched off.
- The search field marks the matching modules and dims the others.
- "Copy as Markdown" copies the table.
- From 60 modules on, a press on the name of a layer folds it away; a button above the table shows it again.

**Reading a large matrix**

- The heads stay in view while the grid scrolls: the module names at the top, the layer, the name and the path at the left. A row shows the name of a module and, apart from it and in grey, its path; a column shows the name only, and the head is as high as the longest name needs.
- Module names appear in their short form, the full path is the tooltip. Only when two modules share a short name, the path stands beneath it in grey. The same holds for the panel of the bundled edges, whose list of modules is sorted by short name; with many modules the circle grows so that the labels do not overlap.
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

**Files instead of modules.** The dropdown "Level" next to the switch "View" lets the matrix and the bundled view draw **files**.

- A file stands in the layer of its module; a dependency is the number of references from one file to another.
- At most `graph.max_files` files are drawn (the most referenced stay); cycles and violations count all files.
- The places in the code of a relation between two files are not listed yet; on the level "Modules" they are.

### What you can read

| Question                    | Answer                                                                                                                                                               |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Are there paths back?       | A cell above the diagonal is a dependency against the intended direction. If the area above the diagonal is empty, the layering is clean.                            |
| Who depends on whom?        | A full row means this module uses many others. A full column means many use this module; it is a hub.                                                                |
| Are there cycles?           | Orange frames mark cells that lie in a cycle. Two cells that mirror each other across the diagonal and are both filled are the simplest case: A uses B and B uses A. |
| Where does coupling gather? | Dark cells show the strongest relations; a block of dark cells near the diagonal is an area that is easy to split off.                                               |

### Example

In the row `web.checkout` you see a red cell in the column `data.orders` with the number 4. A press names the places: four calls that bypass the service boundary. The side panel shows the opposite direction is 0, so you resolve it by routing the four places through the module `service.orders`.

## Bundled edges

The bundled edges show all dependencies between modules as one picture: lines with a similar path run as one strand through the middle, so a large project does not turn into a tangle. It is the view for the overall shape of the coupling.

![The bundled edges of the modules](../../screenshots/bundled/bundled-petrol.png)

### How to open

The third entry of the switch "View" shows the **bundled edges**. They are available for the level "Modules".

### Layout

- The modules stand on a circle, grouped by layer with an arc for each layer.
- A line is a dependency between two modules.
- Red lines are violations of the layers and always stay visible.
- The slider "Smoothing of the bundles" goes from loose lines to tight strands.

### Controls

- Choose a module, in the picture or in the list at the right, and the lines stand out: what it uses, what uses it, and every violation of the layers (red, always visible). The rest is faded.
- The panel names whom the module uses, who uses it, the number of violations, a cycle, and its strongest relations; a press on one of them chooses the module on the other side.
- "Only violations" shows just the red lines.

### What you can read

| Question                                            | Answer                                                                                                             |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Are there strands running across the whole project? | A thick strand between two groups of modules shows strong coupling.                                                |
| Which module is a hub?                              | A module with many lines in all directions. Select it to see whether its edges are red.                            |
| Are there violations of the layers?                 | Red lines. They always stay visible; "Only violations" shows just them.                                            |
| Where do I find exact numbers?                      | The picture is good for the overall shape; for exact numbers and the places in the code use the [matrix](#matrix). |

### Example

You select the module `util`: the lines show that almost every module uses it and it uses nothing itself. That is healthy. If `util` used a module of a higher layer, that line would be red.

## Picture of the layers

The picture of the layers shows every layer as a band with its modules, and the dependencies between the bands as arrows. It is the version for people who do not think in tables.

![The layers as bands with their modules and the arrow between them](../../screenshots/layers-picture/layers-picture-petrol.png)

### How to open

The switch "View" also offers the **picture** of the layers on the level "Layers"; on another level the entry is greyed out.

### Layout

- Every layer is a band, the outermost on top, with its modules as small boxes (name and number of files) and the layers it may use in the head of the band.
- Between two bands one arrow shows how many references go from one layer to the other. A grey arrow is allowed.
- A red arrow breaks the layer rule or a rule of the screen **Rules**. It is drawn beside the bands in between if it skips some.
- Modules that belong to no layer stand in a dashed column on the right, with dashed arrows to the layers they use. No rule judges them.
- A cycle between two modules of one layer and a broken rule inside one layer appear as chips under the modules.
- A cycle that runs through several layers has no chip; it is listed on the tab "Modules" of the dependency map.
- A break that only the dependency map sees, without a rule, is marked "Presumed" in the side panel.

### Controls

- Like the map it zooms with the mouse wheel and pans by dragging; "Fit to view" shows it whole again, and the legend sits under the picture.
- Pressing a red arrow or a rule chip selects it. The side panel names the two layers, the rule, the number of places and the check, and lists the places as pairs of symbols; a name opens the symbol in the explorer.
- **Show** switches between all arrows and the violations only; the legend hides a kind of line.
- Until the project is scanned and has layers, the picture says what is missing.
- Only references that are certain are judged, as on the screen Rules.

### What you can read

| Question                  | Answer                                                                                                                |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| What may each layer use?  | The layers a band may use stand in its head. A grey arrow is allowed, a red one is not.                               |
| Is a layer clean?         | A band without a red arrow is clean.                                                                                  |
| Where do I start?         | A red arrow names two layers, the rule and the number of places; the side panel lists the places as pairs of symbols. |
| What is not assigned yet? | Modules in the dashed column belong to no layer: that is the list of what you still should assign.                    |

### Example

You see a red arrow from `Interface` to `Data` with the number 3 and the rule "Interface may not use Data". A press lists three pairs, for instance `OrderView.load` uses `OrderTable.read`. A press on `OrderView.load` opens it in the Explorer, and you route the access through the service layer.

## Path

The path shows the shortest chain from one symbol to another: how does the code get from here to there? It follows the references the scan found, step by step: calls, reads and writes of fields and the use of types. It says for every step how it is used and how sure it is.

![The path from `Basket.Total` to `Pricing.Price` with its step](../../screenshots/call-path/call-path-petrol.png)

### How to open

- In the Explorer, open a function or method and open the dropdown **Path** and choose **Path from here** or **Path to here**. The entry fills one end and opens this view. The view then lists the symbols that fit the other end; a press on one takes it.
- Or choose **Path** in the switch "View" of the dependency map and choose both ends there. The view works on every level.

### Controls

- **From** and **To** name the two symbols, shortened to the name of the symbol; the whole path is the tooltip. **Choose** opens the search; **Swap** exchanges the ends.
- While only one end is set, the view lists the symbols that can be reached from it, or that reach it, nearest first with the number of steps. **Choose** then offers only these symbols; the search field narrows them by name. If both ends would be the same symbol, the other end is emptied.
- If there is no path in the chosen direction but one the other way round, the view says so and offers **Swap start and target**.
- **Depth** limits how many steps the search goes (up to 12), **Paths** how many paths it lists (up to 5). The shortest path comes first.
- **Count test code** lets references from tests count as steps; by default they do not.
- **Show** switches between the steps as a table and the sequence diagram of the chosen path. The diagram draws only the calls of the path; a presumed call is dashed.
- A press on a path row chooses it. A name in the table opens the symbol in the Explorer.
- **Check with level 2** is greyed out when level 2 is not available for the project or every step is already checked; the tooltip says which.

| Where        | How                                                                                               |
| ------------ | ------------------------------------------------------------------------------------------------- |
| Command line | `codeskimr path --from <symbol> --to <symbol>`; `--depth`, `--paths`, `--include-tests`, `--json` |
| Agents (MCP) | `find_path` with `from`, `to`, `depth`, `paths` and `include_tests`                               |

### What you can read

| Question                                   | Answer                                                                                                                                                                                |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Does the code get from A to B?             | A path row says yes. It lists the steps in order with their file and line and says in the column **Use** whether a step is a call, a read, a write or the use of a type.              |
| How sure is the path?                      | A step is **Checked** when the reference is certain or level 2 produced it, and **Presumed** when the scan is not sure which symbol is called. A path is as sure as its weakest step. |
| Which symbols could a presumed step reach? | The step lists the other symbols the place may call. One of them may be the real one.                                                                                                 |
| Which layers does the path cross?          | The row names the layers in the order the path passes them.                                                                                                                           |
| What does "no path" mean?                  | Only that the scan found no chain within the depth. Calls through reflection, from outside the project or by name strings are not in the index, so a path may exist anyway.           |
| What does the note about the limit mean?   | The search stopped at its limit. A shorter or another path may exist; raise the depth or narrow the question.                                                                         |

### Example

You want to know whether the web controller reaches the database. You press **Path from here** at `Shop.OrderController.Place` and choose `Shop.OrderTable.Insert` as the target. The view lists one path of three steps through `Shop.OrderService.Place`, marked **Presumed** because the second step could also call another store. A press on the name of that step lists the alternatives; you open the real one in the Explorer.

### Limits

- Only the active project is searched, not several at once.
- The path follows references, not a run of the program: it shows that a call is possible, not that it happens.

## Namespaces and type focus

The levels "Namespaces" and "Type focus" do not show the whole architecture but the neighbourhood of one namespace or type: the chosen entry in the middle, the ones that use it above, the ones it uses below.

### How to open

- **Namespaces:** choose the level "Namespaces" in the toolbar.
- **Type focus:** choose the level "Type focus". It is available when the explorer has a type selected.

### Layout

**Level "Namespaces".** It is built like the type focus:

- One namespace stands in the middle (at first the one with the most references), the namespaces that use it above, the ones it uses below.
- A name is split at its dots: the box shows the last part, the rest is the small breadcrumb.
- More than 24 neighbours per side are cut and noted. Long rows wrap into several lines (`graph.row_boxes`).

**Level "Type focus".** It shows one type in the middle (its name in the box, the namespaces as a small breadcrumb below, the rows centred on the type), the types that use it above and the types it uses below. More than 12 types per side are cut and noted.

### Controls

- A click selects a box and shows the details at the right, a double click makes it the middle.
- With a selection, the boxes that are not connected to it step back.

### What you can read

| Question                               | Answer                                                                                                           |
| -------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Who depends on this namespace or type? | The boxes above. They feel a change.                                                                             |
| What does it need itself?              | The boxes below. You have to know them to understand it.                                                         |
| Is the neighbourhood too large?        | A note names the cut neighbours: then the entry has more than 24 (namespaces) or 12 (types) neighbours per side. |

### Example

In the type focus on `OrderService`, `OrderController` and `InvoiceJob` stand above, `OrderRepository` and `PriceCalculator` below. If you change `OrderService`, check the two above first; the ones below are what you read to understand what it does.

## Levels and display

The levels "Layers" (default), "Namespaces", "Modules" and "Type focus" are in the toolbar and reload the map. The toolbar stays when a project has no layers, so the other levels can still be chosen. With only one layer the map says that a dependency map needs at least two.

The four levels are shown in every view (map, matrix, bundled, picture).

- A click on a level leads back to the map of that level.
- What does not work on a level is greyed out and a hint says why.
- The on/off switches sit in the menu "Display", which shows the number of options that are on and stays open while you switch.
- The switch "all connections weak" shows or hides the lines that do not belong to the selection; "violations only" hides every line that does not break the layering.

## Known limits

- A note under the map says when some imports name a package of the same cargo workspace but no symbol of it (for example because the build generates the symbol), with the number and the packages. The map counts such an import as one dependency on the package as a whole, so the lines are complete, but what is used of the package stays unknown. `get_architecture` and `check_rules` give the same numbers as `unresolved_uses`.
- The map shows layer relations only. A line counts as "against the layering" when its source layer has a `may_use` list that does not name the target layer ([Projects and scan](projects-and-scan.md#layers)); a layer without `may_use` has no limit.
- Use the map as a hint, not as a verdict.
