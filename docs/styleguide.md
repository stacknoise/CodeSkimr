# Style guide of the browser UI

Status: proposed, derived from the existing UI on 2026-12-14 (state `b5d4c7d`). It is the **catalogue**: for every element it says which component to use, the measures and tokens, a picture and a do/don't. The **rules** stay in [`design.md`](design.md) (ADR 0169, binding) and the per-screen details in [`ui.md`](ui.md); this page adds no rule of its own. Where the guide and `design.md` differ, `design.md` wins, and the guide is wrong.

How to use it: before you write a control, a list or a chip, find the element here and use the named component. If the element is not in the catalogue, ask for it to be added (a PR to this page) instead of building a local copy. Every UI pull request names the rules it touches (`CLAUDE.md`).

Pictures are the existing screenshots under `docs/screenshots/` (all three themes: `-hell`, `-petrol`, `-dunkel`). Measures are in px at 100 % zoom; every colour, radius and space is a token of `design/tokens.toml`, never a value.

## 0. Foundations

| What | Value | Where |
|---|---|---|
| Themes | Hell, Petrol (default), Dunkel; every screen is checked in all three | `design/tokens.toml` |
| Text | Inter 13 px; small text 12 px; chips and badges 11 to 12 px | `--font-sans` |
| Code and names | JetBrains Mono, no ligatures | `--font-mono` |
| Space | 4, 6, 8, 10, 12, 16, 24, 32 | `--space-*` |
| Radius | badge 4, button 6, card 8, panel 10, dialog 14 | `--radius-*` |
| Colour roles | `ink`, `ink-2`, `muted`, `faint` (text); `surface`, `bg`, `line`, `line-soft`; `accent`, `good`, `warn`, `bad` (each with `-bg`); `critical`; `kind-*`; `layer-*`; `syn-*` | tokens |
| Shadows and scrims | `--shadow-dialog`, `--shadow-popup`, `--shadow-drawer`, `--backdrop-*` | tokens |

Don't: write a hex colour, `rgb()`, a pixel value off the space scale or a shadow of your own in a style file (tests `shadows.test.ts`, `spacing.test.ts`). Do: take the token; if a role is missing, add the token in `design/tokens.toml` for all three themes.

## 1. Buttons

Component: `Button`, `PrimaryButton`, `DangerButton`, `DangerFilledButton`, `LinkButton`, `BareButton` (`shared/ui/Button.tsx`). Look in one place: `shared/ui/Controls.module.css`.

| Variant | Use for | Look |
|---|---|---|
| `Button` | the usual action | surface, border 1 `--line`, hover border `--accent` |
| `PrimaryButton` | the main action of a screen or dialog, **one per place** | filled `--accent`, text `--accent-fg` |
| `DangerButton` | an action that destroys something | outline and text `--bad` |
| `DangerFilledButton` | the confirmation of a destroying action | filled `--bad` |
| `LinkButton` | a name that leads somewhere ("Show more", a symbol name) | accent text, underline on hover, no frame |
| `BareButton` | a widget with a look of its own (tab, option card, column head, segment) | draws nothing; never for a text button that looks like a button |

Measures: height 32, `small` 26 (toolbar, table row), `icon` is a 26 square with a `title`; padding 0 12 (small 0 8); radius `--radius-button`; text 13 (small 12); gap between icon and text 6. Off: half strength, `cursor: not-allowed`, the reason as tooltip.

Do: `class` only places a button (margin, width, flex). Text is written out ("Update baseline"), never ends in "…" or "..." (also not while working: "Saving"). Don't: a raw `<button>`, a `.primary` class in a feature file, a height of 30, 34 or 36.

Picture: `docs/screenshots/project-page/1-overview-petrol.png`.

## 2. Dropdowns and choices

| Need | Component |
|---|---|
| a value out of a list | `Select` (`shared/ui/Select.tsx`), filled with `sortedOptions()` |
| a group of more than one choice, with a label | `ChoiceSelect` (label in front, vertically centred, alphabetical; `ordered` for depths and "all first") |
| the one named exception: level switch of the dependency page (layers, namespaces, modules, type focus) | `ToggleGroup`, shown in every view, impossible options greyed out with the reason |
| on/off options of a diagram toolbar | one `SwitchMenu` "Display (n)" |
| a menu of actions | `ActionMenu` |

Measures: `Select` has the height of a button (32; `small` 26), padding 0 8, border `--line`, radius `--radius-button`. Don't: a row of buttons for more than one choice outside the named exception; a `<select>` without `Select`; values in the order of the data (marker `dropdown-order:` with a reason is the only exception).

## 3. Switches and checkboxes

An option that is **on or off** (a setting, a filter, a form option) is a `ToggleSwitch` (`role="switch"`, track 36 by 20, the text beside it is its name and takes the press). A `CheckboxLabel` is only for **choosing items of a list or tree** (scope folders, languages, snapshots, layers of a rule) and for a confirmation that is sent with a button (approve, replace a file). Don't: a checkbox for a setting.

## 4. Input fields

There is **no shared component yet** (see deviation D1). Until there is one, a text field has exactly this look, taken from the field of `shared/ui/SearchField.module.css`:

| Part | Value |
|---|---|
| height | 32 (30, 34 and 36 are deviations) |
| border, radius | 1 `--line`, `--radius-button` |
| padding | 0 10 |
| font | 13 `--font-sans`; `--font-mono` when the value is a name, a path or code |
| background, text | `--surface`, `--ink` |

A search field above a list is `SearchField` (`shared/ui/SearchField.tsx`): a row of its own at the left, `width: 100%`, **at most 480**, `type="search"`, the same text as placeholder and `aria-label`. The search field of the top bar is a different element (ADR 0229, `features/search`). Do: a label above or in front of a field, vertically centred. Don't: a field with its own height, radius or max-width.

## 5. Tables and lists

Component: `shared/table` (`createSorting`, `createTableColumns`, `SortedHead` / `SortHeads`, `ResizableHead`, `ActionHead`), `columns.attrs()` spread on the `<table>`.

- Every table sorts by a press on the head and every column has a drag handle (the handle changes only the column on its left; the table scrolls sideways). A matrix that is no list carries the marker `table-plain:` with the reason.
- First width = longest content (`width: max-content`); a cell is at most 28 rem wide and then wraps or ends in an ellipsis.
- Heads and values are left aligned, numbers too; only a column of action buttons may sit on the right. Such a column is headed **Actions** (de "Aktionen") by `ActionHead`.
- A symbol is two columns: name (the link) and place (grey). **Path** = qualified symbol path, **File** = source file, **Folder** = folder on disk (design.md section 12).
- Only a press on the symbol name (`ExplorerLink`) opens the explorer; a press on the row selects it. Every list of symbols offers the jump; a removed symbol has the button off with the reason.
- Sort order and widths are remembered (`createSorting(..., addressKey)`).

Picture: `docs/screenshots/columns/explorer-petrol.png`, `usages-petrol.png`, `projects-petrol.png`. Don't: a table without sorting and handles, a right-aligned number, a row-wide click that leaves the screen, a `<table>` with a fixed width in px.

## 6. Chips, pills and badges

| Element | Component | Use for |
|---|---|---|
| `Pill` | `shared/ui/Pill.tsx`, tones `neutral`, `accent`, `good`, `warn`, `bad`; `compact` for miniatures | a state or label in a table or a head ("current", "Verified") |
| `KindBadge` | `features/explorer/KindBadge.tsx`, 16 by 16, radius `--radius-badge`, bold 10 px letter on `--kind-*` | the kind of a symbol, **always** in front of the name; the letter repeats the kind so colour is not the only carrier |
| filter chip | none yet (D3) | a switchable filter at the top of a list |

A pill in a cell shrinks with the cell, ends in an ellipsis and has its whole text as tooltip. The `kind-*` colours mean **symbol kind and nothing else**; do not use them for another meaning (D4). Do: tone by meaning (`good` = ok, `warn` = attention, `bad` = error or violation, `accent` = selected). Don't: a new `.chip`, `.badge` or `.pill` class in a feature file (63 exist today).

Picture: `docs/screenshots/chips/change-narrow-petrol.png`.

## 7. Tabs and sections

`TabBar` (`shared/ui/TabBar.tsx`) for tabs: arrow keys move, only the selected tab is in the Tab order, a tab can carry a count and be off with a reason. `FoldSection` (`features/scan`) and `FoldSummary` (`shared/ui`) for folding areas: a triangle that points right when folded and down when open (ADR 0173). Don't: your own tab buttons, a `details` without `FoldSummary`.

## 8. Side panels and facts

`SidePanel` (`shared/layout`) with a `Splitter`: full height, divider on the left, `surface`, default 300, min 280, max 480. Head `SidePanelHead` (kind small and grey over the name; only a symbol, layer or namespace name in the fixed-width font). Body `Facts` (label small grey, value fixed-width font), code with `Code`, actions as `Button` at the bottom of their block. Details of the selection only: no filters, no global settings; with no selection one line of help text.

## 9. Dialogs

`Modal` (`shared/ui/Modal.tsx`) with `useLayer` (Esc), `useDialogFocus`, head with title (`aria-labelledby`), main action `PrimaryButton` at the bottom right with "Close" or "Cancel" beside it. A destroying action asks first (`DangerButton`, then `DangerFilledButton`). Size follows the content: `composes: sized from "shared/ui/Dialog.module.css"` (360 to 960, 85 % height), only `width` is preferred. Don't: a fixed height, a native `window.confirm`, a dialog without Esc.

## 10. Notices, errors, empty and slow states

`NoticeBox` (title, text, `alert` for screen readers, error `code` with "Copy details"), `LoadFailure`, `SlowLoad`, `ErrorDetails`. A function that is not available stays visible, greyed out, with the reason as tooltip (during a scan every impossible function is locked the same way). Don't: hide the control.

## 11. Code and diagrams

Code is always `shared/code/Code` (syntax colours `--syn-*`, fixed-width font) and always complete, never cut after N lines. A plain `<pre>` needs the marker `code-plain:`. Diagrams: heavier links are drawn last (`byWeight`, `features/graph/weight.ts`) and numbers on links come after all lines; a legend that names line types switches them (`LegendKey`).

## 12. Quick checklist for a UI pull request

1. Every button, dropdown, switch, tab, dialog and table comes from `shared/`.
2. No local look: the feature `class` only places.
3. Tokens only; checked in Hell, Petrol and Dunkel.
4. Tables sort, widen and are left aligned; the action column is headed "Actions".
5. Words path, file, folder as in design.md section 12; button texts without "…".
6. Disabled things say why; texts in de and en.

## Appendix: known deviations (state 2026-12-14)

Found while deriving this guide; **not changed** by this PR. Each is a candidate for an issue.

| No. | Deviation | Evidence |
|---|---|---|
| D1 | No shared text input. about 40 files use a raw `<input>` and style it themselves. | heights 30 (`TreePane`, `RuleLimitDialog`, `Retention`), 32, 34 (`NewProjectForm`), 36 (`CredentialForm`, `AiPanel`); radius `--radius-card` or `--radius-badge` instead of `--radius-button` (`CredentialForm`, `AiPanel`, `HitList`, `IndexerMemoryPanel`) |
| D2 | Search fields above lists have no common width. | `SearchField` 480; `ChangeFilter` 280; `FindingsFilter` 320; `CodesScreen` 320; `HitList` 200 with font 12 |
| D3 | 12 or more own `.chip` classes with different height, radius and padding. | `MemberTable` 24/999, `QuickSearch` 24/12, `CodesScreen` 32/6, `Marks` 9, others `--radius-badge` |
| D4 | The `kind-interface` token is used as a highlight colour, not for a kind. | `usages/GraphView.module.css`, `usages/HitList.module.css` |
| D5 | The kind-to-colour table has the same colour for different kinds (method and function = record; property = class; constant = interface; event = enum; constructor = struct). | `explorer/consts.ts` `KIND_TONE` |
| D6 | Several own `.badge` classes next to `Pill`. | `Level2Panel`, `RulesScreen`, `ScopePanel`, `BridgesScreen`, `Explain`, `Sequence`, `scan/Lists` |
| D7 | The ESLint rule `RAW_CONTROLS` refuses raw `<button>` and `<select>` but not `<input>`. | `web/eslint.literals.config.js` |
| D8 | `ToggleGroup` is still used in 10 features although more-than-one-choice groups are to become dropdowns (design.md section 4: "one by one"). | `stats/Filters`, `usages/Toolbar`, `lookup/SimilarTab`, `annotations/BoardScreen` and others |

Checked and fine: no raw `<button>` or `<select>` outside `shared/ui`; no hex colour in a feature style file; the checkboxes in 7 files are list or confirmation choices (allowed by design.md section 4).

Not measured: whether every one of the 142 `disabled=` places has a tooltip with the reason.

## Appendix: proposed check (not built)

A test like `web/src/shared/ui/inputs.test.ts` that fails for a raw `<input type="text|search|number|password">` outside `shared/ui` (list of today's 40 files as a shrinking legacy list, like `spacing.legacy.ts`), together with a `TextInput` component that holds the look of section 4. A second test could fail for a new `.chip`, `.badge` or `.pill` rule in a feature style file. Both only after agreement.
