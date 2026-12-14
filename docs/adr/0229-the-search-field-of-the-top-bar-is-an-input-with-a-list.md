# 0229 – The search field of the top bar is an input with a list

Status: accepted (the product owner chose variant A of mock 100 on 2026-12-14). Label `blueprint-change` (it changes blueprint 15.2 and the key table of 15.x).

## Context

The search field of the top bar looked like an input but was a button: a click or `Ctrl K` opened the quick search as a dialog. Nothing could be typed into the field, which confused the product owner. He named two ways out: a real input with the hits listed right under it, plus a button "Advanced search" that opens the dialog; or a button that does not look like a field. Mock 100 (input) and mock 101 (button) showed both, and he chose the input.

## Decision

1. **A real input.** The field in the top bar is an input (role `combobox`). Typing searches the open project and lists, right under the field, types, members and commands, at most 8 entries, grouped as in the dialog. A prefix (`t:`, `m:`, `>`, `@`) works as in the dialog; `f:` and `e:` list files and explanations there too. Without such a prefix, files and explanations are not listed.
2. **Keys.** `Ctrl K` (`Cmd K`) puts the cursor into the field. `Up` and `Down` choose, `Enter` opens the chosen entry (the explorer, or the command) and empties the field, `Enter` without an entry opens the advanced search, `Esc` empties the field and leaves it.
3. **Advanced search.** The button "Advanced search" under the list and the key `Ctrl Shift K` open the quick search dialog (blueprint B.4, unchanged) with the text of the field. Files, explanations, filters, preview and the keys of the dialog live only there.
4. **Texts.** The placeholder reads "Typ, Member oder Befehl" / "Type, member or command", without an ellipsis (UI principle: no "..." in button and field texts).
5. **Unchanged:** the dialog, the commands behind the search, the order of the groups, the picking search of the comparison and the call path (it opens the dialog as before).

## Consequences

- Blueprint 15.2 (top bar) and the key table (`Ctrl K`, new `Ctrl Shift K`) are changed in the same pull request.
- The manual (section "Quick search") describes the field and the button. The picture of the section is renewed with the next refresh of the pictures.
- Tests: list while typing, button opens the dialog with the same text, `Ctrl K` focus and `Ctrl Shift K` dialog, `Enter` opens the hit.
- No new dependency, no new error code.
