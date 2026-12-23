# 0275 – Views refresh after a scan and show what changed

Status: accepted (product owner's idea of 2026-12-22; he chose the refresh behaviour and variant A of the look on decision cards the same day). Label `blueprint-change` (a rule for every screen, BLUEPRINT 15).

## Context

A screen reads its data once when it opens. A scan that ends while the user works (in the same app, over MCP, or from the console) leaves the open screen as it was until the user opens it again. The pieces to do better exist:

- The event stream (BLUEPRINT 10.3) tells `snapshot_created` for scans of this process, including MCP over HTTP (`/mcp`, same process) and stage 2 (`level2_finished` ends with a snapshot).
- Scans of another process (console, MCP over stdio) are seen through the job register (ADR 0120): the server reads it every 2 s while another process scans, otherwise every 10 s, and tells `job_changed`. That path carries no snapshot id.
- ADR 0157 keeps the state of a screen when the user goes back and drops the *view* (selected row, scroll position) when the generation (newest snapshot id) changed; it names a refresh on a scan event as a possible later package.

## Decision

1. **One signal.** The page derives "the data of project P changed" from both sources: `snapshot_created`, and `job_changed` that ends a job followed by one read of the project list (the newest snapshot id is the proof). Events within a short window are merged, so stage 1 and stage 2 give one refresh.
2. **Refresh in place.** The screen that is open reads its data again with the same question (tab, filter, search, sort). A shared helper does this once for all screens; screens do not poll. A screen that is not open reads the new state when it opens, as today.
3. **Nothing is overwritten.** Selection stays if its symbol still exists in the new state (the explorer does this today); scroll position is kept by anchoring on the first visible row. While a dialog is open or an input is unsaved, the screen behind is not changed; it is refreshed when the dialog closes. Column widths are not fitted again by a refresh.
4. **Relation to ADR 0157.** Its generation rule stays for going back or reloading. For a live refresh the rule is relaxed as in 3: selection and scroll survive when the thing they point to survives.
5. **Show what changed (variant A "soft glow").** In a table, tree, code view or diagram of the screen the user is on, new items are marked green, changed ones yellow, removed ones red:
   - a coloured surface fades out in about 1.6 s; a bar at the edge of the item (3 px) stays until the user clicks the item, the next scan comes, or the user leaves the screen;
   - removed items stay in place, dimmed, until the next action of the user, so that nothing below them moves; a removed line of code is a thin red line between its neighbours;
   - a collapsed tree node shows a coloured dot; nothing opens by itself; changes outside the visible part are shown by thin colour marks at the edge of the scrolling area; the area never scrolls by itself;
   - **no chips, no counters and no banners**: colour alone says that something changed (product owner, 2026-12-22). Changes in a diagram are drawn on the node, edge, cell or bar itself;
   - above 200 changed rows or a third of the list, single rows do not glow; the scan stamp in the header ("Scan 42") glows once instead, and the list offers the filter "only changes";
   - the marks live in the screen and vanish with it; no screen keeps marks for later. The scan stamp in the header is global and shows that every screen has the new state.
6. **Layout never changes.** The effect uses only paint (background, shadow, outline, opacity), never size, margin, padding or font. Marks are drawn over the item, not beside it. An end-to-end test measures the box of every element of each screen with and without the effect; they must be identical.
7. **Reduced motion.** With `prefers-reduced-motion` there is no animation; the bar and the colour mark stay (bar 3 px, colour never alone) until the user clicks, the next scan comes, or the screen is left.
8. **A hidden window waits.** The effect starts when the page is visible again; the bar stays in any case.
9. The effect is on by default and can be switched off in the settings, tab "Appearance" (a browser choice kept in `localStorage` like the theme, key `codeskimr.highlight-changes`; de and en texts). Switched off, the views still read again, they only draw no marks. The colours come from `design/tokens.toml`; the duration of the glow (1.6 s) and the width of the bar (3 px) are set once in `web/src/shared/live/live.module.css`, the only file that draws a mark; `docs/design.md` gets the rules of 5 and 6.
10. **Which screens follow.** Screens that show state follow and mark: the explorer (tree and code). "Change" follows without marks (its content is the difference itself) and moves a pair the user did not pick on to the newest one. The comparison of symbols follows too: a symbol side is looked up again by its qualified name (`explorer.locate`), because a scan gives the symbols of an edited file new ids (ADR 0086); the answer on screen stays until the new one is there, and the lines and key figures that differ glow. A side the scan removed leaves the comparison as it was shown. Places (path and lines) stay as they are. An on-demand check (conventions) is not run again by a scan, because it is expensive; it says that its result is older than the last scan. The path already searches again when a scan starts or ends. The rankings of the statistics follow and mark rows that are new or whose figures changed; the dependency map and the matrix follow too: boxes, links and cells that are new or changed glow (a link, being a line, glows without a bar and keeps its own colour), and the view the user has chosen stays; bridges and drift read again without a mark. The other screens follow in later packages.
11. **Order of packages.** (1) ADR and the signal with merging; (2) the shared refresh helper and the diff by stable keys (qualified name), with the layout test; (3) explorer, the switch and "Change"; (4) statistics and the other state screens; (5) diagrams (graph, matrix, bars; on items without keys the whole card glows briefly); (6) the remaining screens. Nothing of this enters the release candidate of 2026-12-23.

## Consequences

- BLUEPRINT 15 gets the rules "refresh in place" and "the effect never changes the layout"; `docs/ui.md` names the helper.
- Cost: every screen needs a refresh path and a stable key per row; the layout test is new.
- Not decided here: marking what changed since the user's last visit of a screen (the user saw this as misleading, since it would suggest that other screens did not update).
