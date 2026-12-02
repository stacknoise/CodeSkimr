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

## Decision (proposed: A)

1. The router keeps the query (`navigate` takes path and query; `popstate` reads both) and stores `history.state = { screen: <state>, generation }`. Filters and sort go to the query with short keys per screen, defaults are left out so addresses stay short.
2. **Scan generation.** Every saved state carries the id of the newest snapshot of the active project (and the project id). When the generation differs on restoring, the *view* state (selection, expanded rows, scroll) is dropped and the *question* state (filter, sort, tab) is kept, because a filter is still meaningful. When the project differs, everything is dropped. A scan event while a screen is open also resets its view state at once.
3. Server-side filtering (ADR 0117) keeps working: the restored filter is part of the first read, so no flash of unfiltered rows.
4. Scroll is restored after the rows are rendered (after the read), not on mount.
5. Package order: (1) router, hook, generation rule, tests; (2) "Change" (first user, with the jump to the explorer and back); (3) the other tables screens through `shared/table`; (4) explorer selection. Column widths stay as they are.

## Consequences

- BLUEPRINT 15 gets a rule "going back restores the screen" with the generation rule; `docs/ui.md` names the hook.
- Addresses with a query become part of the UI (bookmarks); keys are short and listed in `consts`.
- Not part of this decision: opening a screen from the rail starts with the defaults as today.
