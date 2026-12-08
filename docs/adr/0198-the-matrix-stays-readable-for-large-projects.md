# 0198 – The matrix stays readable for large projects (mocks 84 to 86)

Status: accepted (the product owner chose all three variants A, B and C of the mocks 84 to 86 and asked that the folders close from 20 modules on, and accepted this ADR on a decision card, all on 2026-12-07). It changes the rules 3, 5 and 6 of ADR 0192. Label `blueprint-change`: it changes the view of the dependencies page.

## Context

The matrix of ADR 0192 was hard to read even for a small project: the heads scrolled out of sight, so one no longer knew what one looked at; the column heads were cut; and a row showed the full qualified name where every list of the product shows the name and the path apart (UI principle of 2026-11-28). With hundreds of modules the grid is also too large to take in at once.

## Decision

1. **Fixed heads, name and path apart (mock 84, variant A).** The corner, the column heads, the layer band, the name and the path of a row stay in place while the grid scrolls (CSS `position: sticky`). A row has two head cells, the name (`frontend.src.views.room` gives `room`) and the path in grey (`frontend.src.views`); a column head is the name only. The name is cut at the last `::`, `.` or `/`, on the screen only; no command changes. The width of the heads comes from the longest name and path, the height of the column heads from the longest name, so no head is cut. The row, the column and both heads under the pointer are marked; a cell has a tooltip with both full names. Zoom steps of 50, 75, 100 and 150 percent, a switch "Only modules with relations", and an overview of the whole matrix (from 30 rows) with the part on the screen framed.
2. **Folders open and close (mock 85, variant B).** Two or more modules of one layer with the same path are a folder. From 20 modules on (`MATRIX_FOLD_FROM`, a constant of the screen, not a setting) the matrix starts with the folders closed: one row and one column per folder; the number is the sum of the uses between the modules of two folders, a violation or a cycle of any pair marks the cell, uses inside one folder are left out. A press on the name opens or closes a folder; "Group by folders" (off: the flat matrix of ADR 0192) is in the bar; "Open all folders" and "Close all folders" are icon buttons with a tooltip in the corner of the grid. The order keeps the modules of a folder together: layers as before, then the folders and single modules by the least depth they hold, then by path; inside a folder by depth. The side panel of a folder cell lists the pairs of modules behind it (the strongest 50); a press opens both folders and selects the pair. The hierarchy of the folders is the one that the file level will use (folder, module, file).
3. **Focus on one module (mock 86, variant C).** A press on the name of a module in a head, or the button "Focus on …" in the panel, shows only that module, the modules it uses and the modules that use it (at most 40, the strongest first), with the overview of the whole matrix and the module marked. The dropdown "Show" and the button "Show the whole matrix" go back. The focus is not part of the address.
4. **Controls.** The choices "View", "Show" and "Zoom" are `ChoiceSelect` dropdowns (UI principle of 2026-12-07); the independent switches stay check boxes.
5. **No new command, no change of the server.** Everything is computed in the frontend from `graph.modules` as before. The file level (graph.files) later gives the same rows with files instead of modules.
6. **Texts and manual.** All new texts in `locales/de` and `locales/en` (graph.ftl); the manual section "Matrix" describes the three parts.

## Consequences

- A project of any size starts as a short list of folders and opens as far as the reader wants; a module and its neighbours are one press away.
- The matrix draws every module of the answer as a cell of the table when it is not folded; for several hundred modules the unfolded matrix stays heavy (the folding is the answer to that).
- The order inside a layer is no longer a pure depth order when the folders are folded, so the diagonal rule of ADR 0192 holds between folders only as far as the depth of the folders allows; the violation marks do not depend on the order.
- A violation or a cycle between two modules of one closed folder is not a cell of the folded matrix (the cell would lie on the diagonal). The head of the closed folder says it in words ("! violation inside", "! cycle inside") and the figures under the heading and the list of violations in the panel count all modules, whatever is folded.
