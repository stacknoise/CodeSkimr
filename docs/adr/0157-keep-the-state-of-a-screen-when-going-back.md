# 0157 – A screen keeps its state when the user goes back

Status: accepted (product owner's request of 2026-12-02; he chose variant A on a decision card the same day). Label `blueprint-change` (a rule for every screen, BLUEPRINT 15).

## Context

The product owner navigates (for example from "Change" to the explorer) and goes back with the browser. Every screen then shows its initial state: filter, search text, sort, expanded rows, selected row and scroll position are gone. With many changes to check this is tedious. Today:

- `app/router.ts` pushes `history.pushState(null, ...)` and reads only `location.pathname`; neither the query nor `history.state` is used.
- A screen keeps its state in module signals and clears them on entering and leaving (`enterChange`, `resetChange`, `resetFilter`).
- Column widths already persist per table in the browser (`shared/table/columns.ts`).

A second requirement (product owner, same day): after a **new scan** a screen must never show an old state. A saved selection, expanded row or scroll position refers to rows that may no longer exist.

## Options

- **A. URL query plus saved view state (recommended).** What defines the *question* (tab, filter, search text, sort, chosen scans) lives in the query of the address: it survives back and forward, reload, and can be shared. What is only *view* (scroll, expanded rows, selected row) is saved in `history.state` of the entry (no copy in `sessionStorage`: the generation rule makes a reload safe, the question survives in the address). One shared hook `useScreenState(key, defaults)` and `shared/table` (sort, expanded rows, scroll container) do this once for all screens.
- **B. Keep screens alive.** The router no longer unmounts a screen but hides it. Simplest, but memory grows, every screen needs its own refresh on a scan event, and a reload or a link loses everything.
- **C. `sessionStorage` per route only.** No change to the address. Not shareable, and back and forward do not map to entries: two entries of the same route share one state.

## Decision (variant A)

1. The query of the address is read and written with `readQuery` and `writeQuery` (`shared/navigation/screenState.ts`), without a new entry of the history. A part that has its default is left out. The router keeps its `pushState`; `onBeforeNavigate` lets a screen write once more just before the app moves on.
2. The view is kept in `history.state` as `{ views: { <screen>: { project, generation, data } } }` (`writeView`, `peekView`). There is no hook object: a screen calls these functions from effects and from a debounced scroll listener. Boxes that scroll carry `data-scroll-key`.
3. **Generation.** `generation` is the id of the newest snapshot in the list of scans of the project. When the project or the generation differs on restoring (`viewIfCurrent`), the view (selected row, scroll) is dropped and the question (tab, filter, sort) stays, because a filter is still meaningful. The scans a question names (`base`, `target`) are checked against the scans that are read; one that no longer exists falls back to the default pair. For the scroll position of the main area, which all screens share (package 3a), the generation is the number of scans the page has seen (`scanRuns().length`): a cheap stand-in, because that area has no list of scans. After a reload it starts at 0, and a scan from another window is not noticed; for a scroll position alone this is harmless. Screens with their own selection use the snapshot id. Sorts in the address (`createSorting` with a key, one key per table) carry no generation. A screen that does not refresh itself on a scan event shows what it read when it opened, as before; a refresh on a scan event is part of package 3.
4. A write that the browser refuses (`SecurityError`, the limit of calls of Safari) is ignored: the screen works, it just does not remember.
5. Server-side filtering (ADR 0117) keeps working: the restored filter is part of the first read. Scroll is restored after the rows are rendered, with a few frames of waiting.
6. Package order: (1) router, functions, generation rule, tests and (2) "Change" (done in the first pull request); (3a) the sort of every `createSorting` table in the address and the scroll position of the main area for all screens (done in the second pull request); (3b) filters, search, sort and tabs of the other screens in the address (conventions and statistics first), with the refresh on a scan event as a possible later package; (4) the explorer selection; an end-to-end spec of the real history for each screen. Column widths stay as they are.

## Consequences

- BLUEPRINT 15 gets a rule "going back restores the screen" with the generation rule; `docs/ui.md` names the hook.
- Addresses with a query become part of the UI (bookmarks); keys are short and listed in `consts`.
- Not part of this decision: opening a screen from the rail starts with the defaults as today.
- Note on package 3b: the screens Conventions and Statistics used to keep tab, filter and sort in module signals while the user visited other screens. With the address as the single source, a click in the sidebar (no query) now starts with the defaults; only going back (or a link with a query) restores the state. This is intended: one rule for all screens, and an old filter never lingers after a new scan. If the sidebar should hand over the last address, that is a separate decision.
- Note on package 4 and the remaining screens (proposal, 2026-12-03, waits for the decision of the product owner): the explorer would not be written into the address. It already holds selection, open rows, cursor and scroll in memory while the page stays open and reads the tree again quietly after a scan (`loadOutline`, `refreshOutline`). The tests of the group "coming back to the explorer" in `ExplorerScreen.test.tsx` show it: the selection and the open rows stay, the scroll position is put back, another project starts from nothing, and a symbol that a scan removed is dropped. Only a reload or a shared link loses the selection. The screens Rules and Layers show cards and dialogs only, with no tab, filter or sort; in Layers the dialog "Suggestions" sorts a table, but it is a dialog, not page state. The packages 3a to 3c cover all other screens.
