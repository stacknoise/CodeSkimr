# Design rules of the browser UI

Status: accepted, ADR 0169 (Anton, 2026-12-03). These rules bind every UI pull request (blueprint 15, `CLAUDE.md`). They collect the principles Anton has set one by one (dates in brackets) and add the ones that were still unwritten. The detailed behaviour of each shared component stays in [`docs/ui.md`](ui.md); this page says **what must be used** and **what enforces it**. A rule without a check is marked `check: review` and is a candidate for the next lint or test. The catalogue of the elements (which component, measures, do and don't, with live examples) is the style guide page (`web/styleguide/`, start it with `npm run styleguide` in `web/`).

## 1. Tables

| Rule | Source | Component | Check |
|---|---|---|---|
| Every table sorts by a press on the head. | 2026-11-27 | `shared/table` `createSorting`, `SortedHead` | `table/tables.test.ts` (marker `table-plain:`) |
| Every column has a drag handle; the handle changes only the column on its left, the other columns keep their width, the table scrolls sideways (overflow principle). Each column has a `min-width`. | 2026-11-27, 2026-12-01 | `ResizableHead`, `columns.attrs()` | `tables.test.ts` |
| A column gets its first width from its longest content (a column of one icon button is as wide as the button); the table is no wider than that until a handle fixes the widths. A cell is at most `28rem` wide by itself (`table:not([data-fixed]) td` in `app/global.css`): longer text such as a reason or a path wraps or ends in an ellipsis, so the table stays about as wide as its box. | 2026-12-05 | `columns.attrs()` (`width: max-content`) | `table/table.test.tsx` |
| Every table lets the user hide columns and change their order (gear at the right end of the last shown head cell, mock 104 A); the first column stays first and shown, the column of buttons ("Actions") moves and hides like the others; the choice is kept per table in the browser. | 2026-12-15 | `shared/table` `ColumnsMenu`, `layout.ts`, `columns.attrs()` | `table/layout.test.ts`, `table/ColumnsMenu.test.tsx` |
| Heads and values are left aligned, numbers too. Only a column of action buttons may sit on the right. | 2026-11-30 | CSS | `table/alignment.test.ts` |
| Symbol name and place (path, file) are separate columns; the place is grey. | 2026-11-28 | `ExplorerLink` | review |
| One look for every table: cell padding 6/10 px, heads 12 px in the muted colour with a line under the head, a thin line under every row, left aligned. It is set once in `shared/table/tableStyle.css` (rules in `:where`, loaded by `app/global.css`); a screen only places its table (width, fixed layout, clipping, chosen row) and sets no padding, border, head colour or alignment of cells. A table that is no list (matrix, key figures inside a row) says `data-plain`. | 2026-12-14 | `shared/table/tableStyle.css` | `table/tableStyle.test.ts` |
| A table without rows says so: "No data available" (de "Keine Daten verfügbar") under the head, muted, left aligned. It is shown by CSS for every table that has a `tbody` and no row in it (`tableStyle.css`, text from `table-empty`, set by `useEmptyText`); a table with its own text in a row (for example no hit for a filter) keeps that text; `data-plain` or `data-no-empty` switch it off. A list that is no table shows the same text. | 2026-12-17 | `shared/table/tableStyle.css`, `emptyText.ts` | `table/emptyText.test.tsx`, `table/tableStyle.test.ts` |
| A table lies in a box that scrolls sideways; a page never scrolls sideways. | 2026-12-01, blueprint 15.2 | `shared/table` | review |
| Sort and column widths are remembered (`localStorage`, address of ADR 0157). | ADR 0157 | `createSorting(..., addressKey)` | `screenState.test.ts` |

## 2. Areas can always be resized

Every border between two areas that stand side by side or one above the other has a handle: tree and source, list and detail, graph and side panel, the two sides of a comparison. The handle works by drag, arrow keys, `Home`/`End` and double click (first size); the size is kept per browser and stays between a minimum and a maximum (`shared/layout/Splitter`). An area of fixed size needs a reason in a comment with the marker `splitter-fixed:`. check: `shared/layout/splitterRule.test.ts` for side areas (#1222); other panes: review.

## 3. Right side panels

Not every screen needs a side panel. But where there is one, it looks the same everywhere. A side panel on the right shows **details of the selection** and nothing else (Anton, 2026-12-03).

- **Frame:** full height of the page (the page has no outer margin, like the explorer), a divider on the left, the colour `surface`, resizable by a `Splitter`; default width 300 px, minimum 280 px, maximum 480 px (blueprint 15.2).
- **Head:** the kind of the selection in small grey letters over its name (`SidePanelHead`); only the name of a symbol, a layer or a namespace is in the fixed-width font, any other heading is in the normal font; further tabs only when there is more than one topic (Info, Critical, Notes, Tasks, explorer only).
- **Body:** label/value rows (`shared/ui/Facts`: label small and grey, value in the fixed-width font), code with `Code`, actions as `Button` at the bottom of the matching block.
- **Belongs in the panel:** facts about the selected symbol, place or row; actions that act on it; its notes, tasks and alerts.
- **Does not belong in the panel:** filters, global settings, the main list or the main content of the screen, anything that is needed without a selection. With no selection the panel shows one line of help text (or is folded), never an empty frame.
- The same panel serves the explorer, the usages, the dependency map, the patterns in the project and the change view.

Target state: today some screens still have their own panel. The shared `Facts` component comes with #1218, the frame is the `SidePanel` component of `shared/layout` (#1223): used by the usages, the dependency map (the level "Modules" with its table has a wider range of its own, 360 to 900 px, because the table needs the room), the patterns in the project, the statistics, the instruction review and the MCP log. The explorer has no details panel in this sense: its three columns (tree, details, source or notes) each have a handle of their own (`explorer/layout.ts`). check: `splitterRule.test.ts` (every `<aside>` has a handle or names the reason; the list of known gaps is empty), review.

## 4. Buttons and dropdowns

Only `Button`, `PrimaryButton`, `DangerButton`, `DangerFilledButton`, `LinkButton`, `BareButton` and `Select` of `shared/ui` are used (#1217, #1201). Height 32 px, small and icon buttons 26 px. A text beside a control is centred vertically on it (`align-items: center` in the row). Dropdown values are sorted alphabetically (`sortedOptions`, marker `dropdown-order:` for an exception). A group of options with more than one choice is a dropdown, not a row of buttons (Anton, 2026-12-07): `ChoiceSelect` of `shared/ui/ChoiceSelect.tsx` with the label in front, alphabetical unless `ordered` names a fixed order (depths). The toolbar of the dependencies page follows it (view, depth); the row of buttons stays only for the level (layers, namespaces, modules, type focus), which is the one named exception and is shown in every view of the page, never hidden (Anton, 2026-12-08; what is not possible is greyed out with its reason as tooltip). The on/off options of a diagram toolbar sit together in one menu "Display (n)" (`SwitchMenu` of `shared/ui`, `DisplayMenu` of the graph feature): one switch per row, the menu stays open while switching, and an option that cannot be used is greyed out in it with its reason. A menu with a single option is kept on purpose, so that every diagram toolbar looks the same; the row of buttons of the level stays visible for every view. An option that is on or off, in a setting, a filter or a form, is a `ToggleSwitch` (`shared/ui/ToggleSwitch`, role `switch`, the text next to it is its name and takes the press; Anton, 2026-12-07); a checkbox (`CheckboxLabel`) is only for choosing items of a list or a tree (several rows, folders, languages). Screens that still have a checkbox for an on/off option are moved to the switch one by one. Every text input (text, number, password, search) is `TextInput` of `shared/ui/TextInput.tsx`: 32 px high, `--radius-button`, padding 0 10, 13 px (`mono` for code, paths and values read letter by letter), accent border and ring on focus; `class` only places it. A helper that belongs to one field (a picker) is the `action` of the `TextInput`, an icon button inside the field at its right end with a label and a tooltip (Anton, 2026-12-15), never a button beside or below it. Every search field (`type="search"`, also `SearchField`) has the one width of 320 px, never shrunk by its row. check: ESLint rule against raw `<button>`, `<select>` and `<input>` (checkbox, radio, range and file excepted; job `literals`; three older files named in `eslint.input-legacy.js`, a list that only shrinks, `raw-input-legacy.test.ts`), `sortedOptions.test.ts`.

## 5. Functions that are not available

They stay visible, greyed out, and the tooltip says why. During a scan every function that is not possible is locked the same way. check: review.

## 5a. Folding areas

A folded section of the tab "Scan" (`FoldSection`) shows an arrow in its head: a triangle that points right when it is folded and down when it is open (ADR 0173). The other native `details` areas (the credentials form, two on the conventions screen) use `shared/ui/FoldSummary` for the same arrow; a new `details` area takes it too. check: review.

## 6. Symbols and navigation

In a list of symbols only a click on the symbol name opens the explorer (`ExplorerLink`); a click on a row selects it. Every list of symbols offers the jump. check: `shared/ui/explorerJump.test.ts`.

## 7. Code

Code is shown with `shared/code/Code` (syntax colours, clean formatting, fixed-width font, no ligatures), never as plain text in a `<pre>`. check: `shared/code/codePlain.test.ts` (#1224): a plain `<pre>` outside `shared/code` either holds a `<Code>` (the `<pre>` is the frame) or names its reason with the marker `code-plain:`; the list of known gaps is empty (#1249). A test, not ESLint, like the other guards of this page.

## 8. Themes, colours, type

Hell, Petrol (default) and Dunkel. Components use the variables of `design/tokens.toml` only, no colour literal in a style file. Every new screen is checked in all three themes (visual checks, ADR 0166 for the pictures of the manual). Shadows of dialogs, popups, menus and drawers come from the tokens `--shadow-dialog`, `--shadow-popup` and `--shadow-drawer` (never a shadow with its own value; rings and inset edges that mark a state are fine). The dark surface behind a dialog or a drawer is `--backdrop-dialog` or `--backdrop-drawer`; a theme may draw one of them otherwise in `[overrides.<theme>]` of `design/tokens.toml` (the dark theme has a stronger shadow with a faint light edge, because a black shadow hardly shows there). A style file has no colour of its own (`rgb()`, `hsl()`, `oklch()`, other colour functions or a hex colour; `web/src/tests/shadows.test.ts` checks it). Inter 13 px for text, JetBrains Mono for code and names. Font sizes come from the scale `--font-size-caption` (10 px), `--font-size-small` (11), `--font-size-body` (12) and `--font-size-label` (13) of `design/tokens.toml` (ADR 0157 follow-up, #494); the dependency map uses it, other style files move to it when they are touched (the scale is not enforced yet). check: literal lint, visual tests, `web/src/tests/shadows.test.ts`.

Scroll bars follow the theme, too (Anton, 2026-12-17): `web/src/app/global.css` draws every bar that scrolls (the page, tables, panels, dialogs, code) thin, without arrow buttons, with a rounded thumb in `--faint` (`--muted` under the pointer; in the dark theme `--accent` and `--accent-hover`, Anton 2026-12-18) on a track without colour, with `::-webkit-scrollbar` rules. `scrollbar-color` and `scrollbar-width` are never set, anywhere: in Chromium (WebView2) they switch the WebKit rules off and bring back the system bar with its arrows on Windows (the first version, #1863, did that). A style file sets no scroll bar rules of its own; a box that scrolls only needs `overflow`. check: the style guide (section Foundations, a scrolling sample), `web/src/tests/scrollbar.test.ts`, review.

## 9. Dialogs

`shared/ui/Modal` with `useLayer` (Esc), `useDialogFocus`, a head with a title, the main action at the bottom right, "Close" or "Cancel" next to it, destructive actions need a question. Dialogs have no fixed sizes (Anton, 2026-12-03): the width follows the content between a minimum of 360 px and a maximum of 960 px (never wider than the window minus 32 px), the height follows the content up to 85 % of the window (and never below its bottom edge, the box sets `--dialog-top`) and then scrolls inside, the head and the buttons stay in view where the dialog has a scrolling body (the popup of the instructions has). The box of a dialog takes these limits with `composes: sized from "shared/ui/Dialog.module.css"` and keeps only its preferred `width`; a dialog with a wide table (the preview of a rename) adds `composes: wide from "shared/ui/Dialog.module.css"` and may grow to 1600 px; a fixed height is not allowed. check: `dialogSize.test.ts` (a centred `position: fixed` box without the limits or without the marker `dialog-fixed:` fails; so does a height above 85 vh). The dialog "Projekte wählen" (group dialog) caps the height of its body at 640 px (`--group-body-max`, Anton, 2026-12-21); it still follows the content below that, and the preview on the right scrolls from the fifth project on.

## 10. Spacing

Only the steps of `design/tokens.toml` are used (4, 6, 8, 10, 12, 16, 24, 32 px); gaps between cards 16 px, inside a card 12 px, between a label and its control 6 px; radii 4/6/8/10/14 px as in the tokens. The blocks of a card (a settings section) are groups: 24 px between the groups, 8 px between the parts of one group (the title and its note, a dropdown and its explanation); `shared/ui/Blocks.module.css` (`stack`, `group`) holds the two steps, so a section is not spaced by hand. The "Log" card of the settings follows it (Anton, 2026-12-07); the other cards move to it when they are touched. check: `shared/theme/spacing.test.ts` (#1225) refuses a `gap`, `padding` or `margin` off the scale, also in `rem`, `em` or percent, and a space in an inline `style` of a component; 46 older files are on a list (`spacing.legacy.ts`) with one entry for every deviation, so a second one of the same kind is noticed. The list only shrinks, each entry leaves it when it is cleaned (#1251). A test, not stylelint, so no new dependency.

## 11. Diagram legends

The legend of a diagram that names line types switches them (ADR 0172): a press on the colour or on the text hides the lines of that type and greys the entry out, a second press shows them again. The choice is kept for the browser window in `sessionStorage` (`shared/legend/createHiddenLines`); the entry is `shared/legend/LegendKey`. check: review; tests of the two diagrams that have a legend (`GraphScreen.test.tsx`, `GraphView.test.tsx`) and `hiddenLines.test.ts`.

## 12. Words: path and file

One word means one thing in every list, head, filter placeholder, tooltip and text of the manual (principle of the product owner, 2026-12-10).

| Word (de / en) | Always means | Example | Never used for |
|---|---|---|---|
| **Pfad** / path | the qualified path of a symbol | `Namespace.Module.Class.Function` | the place of a file or a folder |
| **Datei** / file | the place the code comes from, with its folder | `web/src/features/explorer/explorer.ts` | a symbol or its owner |
| **Ordner** / folder | a folder on the disk (project folder, scan folder) | `D:\Projekte\shop` | "Pfad" or "path" of a folder |

A column that shows a file is headed "Datei" / "File" (or "Datei des Nutzers" and so on when two files are in one row); a column that shows what holds a symbol (the qualified path before its own name) is headed "Pfad" / "Path". A search field that matches the qualified name says "Symbol oder Pfad suchen"; one that matches the file says "Datei". The fields `path` of the API and of the console stay as they are, they are no UI words. Texts that are not about code (the executable of a tool, the place of the database file) use their own word ("Programmdatei", "Speicherort"). The list of the changes of the words of one release is in the release notes.

## 13. Button texts

The text of a button, a menu entry and a dropdown button never ends in "…" or "..." (Anton, 2026-12-13): write the action out ("Update baseline", "Compare") or find a shorter description. The same holds for the label a button shows while it works ("Saving", not "Saving …"); the spinner or the disabled state tells that something runs. A window that a button opens says what it needs in its own heading. Placeholders of search fields and texts that fill a place while data is read ("Reading the rules …") are no buttons and keep their dots. Check: `web/src/tests/buttonLabels.test.ts` (list of button keys, de and en; add every new button text there).

## 14. The style guide page

`web/styleguide/` is a page of its own that draws every shared control with the real components and the real style files, so it has no copy of a look: a change to a component or to `design/tokens.toml` shows in the guide at once. Open it with a double click on `styleguide.cmd` in the repository root (it builds the page as one HTML file, `web/dist-styleguide/styleguide.html`, which is not committed, and opens it; needs Node.js), or run `npm run styleguide` in `web/` for a live view that reloads while you edit. It is not part of the app: it is not built into `web/dist`, not embedded in the program and has no route. A new shared component gets a section there in the same pull request (`Section` with `data-component` and `data-import`, which is what an agent reads); its texts and sample data go to `web/styleguide/consts.ts`. The known deviations of the UI are listed at the end of the page. check: `web/styleguide/Guide.test.tsx`, review.
