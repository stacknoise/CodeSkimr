# 0172 – The legend of a diagram switches its line types

Status: accepted (the product owner asked for it on 2026-12-03; the details are the proposal of the work package). Label `blueprint-change`: it adds a behaviour to the dependency map (blueprint B.3) and to the graph of the usages (blueprint B.6) and a rule to `docs/design.md`.

## Context

The dependency map draws up to six kinds of line (uses, used by, against layering, other dependency, only probable, in a cycle), the graph of the usages three (calls, uses, presumed). On a large map the thin lines cover the ones a person looks for. The legend already names every kind with its colour, but it only explains.

## Decision

1. **Every entry of a diagram legend that names a line type is a switch.** A press on the colour sample or on the text hides the lines of this type; a second press shows them again. The entry is a button (`aria-pressed`), reachable by keyboard.
2. **A hidden type is greyed out.** The entry loses its colour (grey, struck through, 60 % opaque) and keeps its place, so that it can be switched on again. The tooltip says what a press does ("Click to hide these lines" / "Click to show these lines again"); an entry with its own explanation keeps it.
3. **The choice is kept per diagram for the browser window**: in `sessionStorage` under `codeskimr.legend.hidden.<diagram>`, one text with the hidden types. It survives a move to another screen and a reload, not the closing of the window, and it is not shared between tabs. It is not a setting: it is not saved with the preferences and has no counterpart in the console.
4. **Where it applies.** The dependency map on all its levels (layers, namespaces, types, modules; one choice for all of them) and the graph of the usages (screen 6). The kinds are the ones the legend names; the violet lines of tests in the usages graph have no legend entry and are always drawn.
5. **What a hidden type does to the picture.** Its lines are not drawn. A box that was only related to the selection by hidden lines is no longer lit as related. The totals ("N layers, M dependencies") and the counts in the legend still count all lines, so that a hidden type is not mistaken for a missing one. The existing switches "all connections weak" and "violations only" keep working; a line is drawn only if none of them hides it.
6. **One component.** `shared/legend/LegendKey` is the entry, `shared/legend/createHiddenLines` the stored choice. A diagram that gets a legend with line types uses them (rule 11 of `docs/design.md`).

## Consequences

- New texts `legend-hide` and `legend-show` (`locales/*/legend.ftl`); `web/src/shared/i18n/keys.ts` is regenerated.
- `web/src/features/graph` (`Legend`, `GraphCanvas`, `geometry.relatedTo`, `lines.ts`) and `web/src/features/usages` (`Legend`, `GraphView`, `lines.ts`) use the shared parts; tests in `shared/legend/hiddenLines.test.ts` and `GraphScreen.test.tsx`.
- No server, command or database change.
