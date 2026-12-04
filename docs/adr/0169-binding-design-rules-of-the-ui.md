# 0169 – Binding design rules of the UI

Status: accepted (Anton, 2026-12-03: "Wir sollten generell Design Regeln fixieren"; decision cards: side panels show details of the selection only, dialogs size by content, spacing on the token scale with a lint as follow-up). Label `blueprint-change`.

## Context

Anton has given UI principles one at a time (tables, handles, alignment, dropdown order, symbol links, greyed functions, code colours, one look for controls, side panels). They are spread over `docs/ui.md` and memory notes, some are enforced by a test, some only by review, and some are missing (what belongs in a right panel, resizing between areas, spacing, dialog sizes). The same faults came back several times (an unstyled button, a table without handles).

## Decision

1. One page, `docs/design.md`, lists the binding rules with their source and their check. `docs/ui.md` keeps the detail per component and links to it. `CLAUDE.md` refers to it.
2. A rule is only finished when a shared component or a check carries it. New rules come with an ADR; a rule without a check is marked and gets a lint or test as a follow-up issue.
3. Pull requests that change the UI name in their description which rules of the page they touch (Definition of done, 18.4: "UI matches the mock" gains "and the design rules").
4. Follow-up packages (each its own PR): a test that finds a screen with side by side areas and no `Splitter` or `splitter-fixed:` marker; a `SidePanel` component (frame, head, `Facts`); a test for `<pre>` outside `shared/code`; a test for the spacing scale (not stylelint: the style files are read by a Vitest test, like the other guards); min and max size of `Modal`.

## Consequences

`BLUEPRINT.md` changes with it: section 15.2 (side panel: starts at 300 px, can be resized between 280 and 480 px) and section 18.4 (definition of done: "UI matches the mock and the design rules of `docs/design.md`").

Follow-up issues: #1222 (test for side areas), #1223 (`SidePanel`), #1224 (`<pre>` lint), #1225 (spacing lint), #1226 (`Modal` sizes).

Shared components named here are built by other packages (#1217 buttons and dropdowns, #1218 `Facts`); this ADR does not duplicate them. No new dependency, no change of a user-visible text.
