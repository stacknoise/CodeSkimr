# 0246 – The numbers and texts that the literal rule allows are set by the project

Status: proposed (product owner, request of 2026-12-16: "Können wir die Regel in „Regeln und Grenzwerte“ anpassbar machen?"). Labelled `blueprint-change`: it lets a project widen the exceptions of R-06 (ADR 0058, ADR 0149) by its own list.

## Context

`CHK-101` reports every number and text in a function except the exceptions that the language packs name: 0 and 1, `true` and `false`, the empty text, docstrings and the describing texts of ADR 0135 and ADR 0149. `return value / 2;` therefore gives a finding for the 2. The call lists of ADR 0149 only help for the first text argument of a call. A project that decides "2, -1 and 100 are fine here" or "the text `/` is no magic value" can only switch the whole rule off or put every such value into a baseline.

## Decision

1. Two new lists in the table `[conventions]`, both empty by default, so the rule is as strict as before:
   - `allowed_numbers`: numbers as the code writes them, without `_` and type suffix: `2`, `-1`, `0.5`. A number matches by its digits; an entry with a minus sign matches only the number that has a minus sign directly before it (`-2` allows `x - -2` and `f(-2)`, not `x - 2`). An entry that is no number is refused (`CFG-101`).
   - `allowed_strings`: the text between the quotes, with escapes as written (`/`, `utf-8`). It matches every text literal whose content is equal, whatever the quote marks are.
2. The lists add to the exceptions of the packs; they never take one away. They are read for every language pack that reports literals, because the match is done on the literal node after the pack query ran.
3. The screen "Rules and limits" gets a dialog for the rule `CHK-101` (the pen of its row, which was off before because the rule has no limit): one field per list, one entry per line, empty lines and repeats dropped. `conventions.rules` answers both lists, `conventions.set` writes them into the table `[conventions]` of the project file next to the limits (an empty list takes the key out). Each list holds at most 200 entries of at most 200 characters. The same keys can be edited as lists in the dialog "Parameter", and on the console by the project file, `config.toml` and `--set`.
4. Not done: a switch that makes every text count or not (the packs decide that per language), ranges of numbers, matching by name of the constant, a preview of the findings the lists would remove.

## Consequences

- A project can accept the numbers and texts that it considers self-explaining; the file shows exactly which. A list can also hide a real magic value, which is the decision of the project and is visible in its file.
- The result of `check` changes with the lists, so a project with lists has other findings than the default. The baseline of this repository is unaffected (the lists are empty).
- New codes: none; a wrong number is `CFG-101`.
