# 0196 – The layers as stacked bands (mock 83)

Status: accepted (the product owner chose all six visualisations of mocks 78 to 83 on 2026-12-06 and accepted this ADR on a decision card the same day, with the choice "files instead of types" for the boxes). Label `blueprint-change`: it adds a view to a screen of blueprint 15.

## Context

The page "Layers" (ADR 0065, ADR 0112) is an editor: a tree of namespaces on the left, the layers on the right. It says how the layers are set, not how the code behaves against them. The dependency map shows the layers as boxes in rows, with one line per pair; with many modules that is hard to read, and the allowed and the forbidden directions look alike until one looks at the colour. Mock 83 (variant chosen on 2026-12-06) draws the layers as stacked bands instead.

## Decision

1. **A tab "Picture" on the page "Layers"**, beside the tab "List" (the editor as it is today). The choice is a `ToggleGroup`; the page keeps the choice in the address (`?view=picture`, ADR 0157). Without a scan, or without layers, the tab is greyed out with the reason as tooltip (design rule 5).
2. **The picture.** One band per layer, outermost first, as in the layer list. In a band the modules of the layer as small boxes (name, number of files), a line "may use: …" from the layer rule, and chips for what happens inside the band: a cycle between two of its modules, a rule (`forbid`) that is broken inside it. Modules that no layer owns stand in a dashed column "No layer" beside the bands, with what they use and what uses them; no rule judges them, and the column says so.
3. **The arrows.** Between two bands one arrow per pair of layers, with the number of references behind it as its only label; no line from module to module. An allowed direction is grey; a direction that breaks the layer rule or a `forbid` rule is red, and it is drawn also when it skips bands (a red line runs beside the bands in between). A dashed brown arrow leads from a module without a layer to the layers it uses. The legend names the three kinds; like the legend of the dependency map it switches the kinds (ADR 0172, design rule 11).
4. **Selection.** A press on a red arrow, on a chip or on a module selects it; the side panel (design rule 3) shows what it is: for a violation the two layers, the rule, the number of places and the verdict (`Checked` or `Guessed`, ADR 0171), the places as `ExplorerLink` pairs (the symbol that refers, the symbol it reaches), and the other violations of the project as a list that selects the next. Module: its layer, files, used by, uses.
5. **The data are the ones that exist.** No new command, no new table: `layers.get` (layers, namespaces), `graph.modules` (modules with layer, types and coupling, the edges with `violates_layering` and `in_cycle`, the cycles) and `rules.show` (what a layer may use, the violations with places and the symbols for the explorer). The pairs of layers are summed from the edges between modules in the web client by one pure function (`picture/model.ts`), tested without a browser. A violation that comes from a `forbid` rule is read from `rules.show`, a violation of the layer rule from both; the two are never counted twice.
6. **Differences from the mock, on purpose.** (a) The boxes show the number of **files**, as Anton chose on 6 December (not of types). The module report gets a field `files`, the number of files that hold the types of the module (the symbol rows already know their file, so it costs no new query); a file with types of two modules counts in both. (b) The choice "Level: Module" is left out: the picture uses the modules as the dependency map does at depth 0; a coarser level comes with the dependency map's own depth if it is wanted. (c) "Add rule" is not part of the first step: the rules editor (ADR 0134) has it, and the button links there.
7. **Size.** The picture is a pure function of the data to boxes in layout units and is drawn as one SVG, so the three themes need only the colour tokens. More than `graph.max_modules` modules: the modules the report leaves out are said in a line under the picture (`modules_more`), as in the dependency map. The page does not scroll sideways (design rule: a picture lies in a box that scrolls).
8. **Not part of it:** editing layers by dragging in the picture; a time line of violations (that is the hotspot map, mock 80).

## Change of 2026-12-07

After the first release candidate the product owner asked for the picture to behave like the other diagrams. Decision 1 changes, the rest stays:

1. The picture moves from the page "Layers" to the page "Dependencies". It is a third entry "Picture" of the switch "View" there, beside "Map" and "Matrix" (ADR 0192), and is possible on the level "Layers"; on another level the entry is greyed out with the reason as tooltip. The page "Layers" is the editor again, without a switch; the address no longer carries `?view=picture`.
2. Like the map, the picture zooms with the mouse wheel around the pointer and pans by dragging the background (the same navigation as the map); "Fit to view" fits it again. The legend lies under the picture, as under the map; without a scan or layers the picture says what is missing instead of a greyed-out tab.
3. The name of a layer and its line "may use: …" are one text, so that a long name no longer runs into the line; the line of an arrow ends at the base of its head, so that it no longer pokes through the tip.

From here on, "the page Layers" in Context and Consequences above reads "the page Dependencies": that is where the picture lives. A view that belongs to one level (the matrix, the picture) gives way to the map when another level is chosen, so the switch always shows what is drawn; the picture is read again when a scan ends. (The file name keeps its old words so that links to it stay valid.)

## Consequences

- No new command, no new table; a new field `files` in `graph.modules` and `get_dependencies` (from the symbol rows, without a new query); otherwise only `web/`, `locales/` and the manual.
- Texts in German and English (`layers.ftl`), the manual chapter on layers gets a picture (refreshed by the next refresh of the manual pictures, ADR 0166).
- A violation that `graph.modules` and `rules.show` both see is shown once; if they ever disagree, `rules.show` wins, because it is what the check and the CI use.
