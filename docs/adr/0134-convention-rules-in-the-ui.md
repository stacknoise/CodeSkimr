# 0134 – Showing and changing the convention rules in the UI

Status: accepted (variant A of mock 55 was chosen by the product owner on 2026-11-30: a table of the rules under the findings, a dialog for the limit). Labelled `security-sensitive`: it writes into a file of the project folder. Follow-up of ADR 0092, ADR 0112 and ADR 0116.

## Context

The screen Conventions (ADR 0116) shows the findings of the check but not the rules behind them. The limits (`conventions.max_function_lines`, `max_cognitive_complexity`, `max_parameters`, `duplicate_similarity_percent`) can only be changed in `.codeskimr.toml` by hand, and a rule cannot be switched off at all. The product owner asked whether the rules can be seen, changed, created and removed in the UI.

The rules `CHK-101` to `CHK-106` are code (`crates/application/src/conventions/`), not data, so a person cannot create or delete one; the product owner's own rules are the architecture rules of ADR 0104 to 0107, which have their editor (ADR 0112). `CHK-103` comes from the layers (ADR 0054), and `CHK-107` from the architecture rules.

## Options

1. **A table of the rules under the findings and a dialog for the limit** (mock 55, variant A). A switch per row writes at once; the pen opens a dialog with the explanation, the limit and the default, and a preview of the findings.
2. A tab "Rules and limits" with a card per rule and one "Save" for all (variant B; not chosen).
3. A list and a detail pane with the explanation, limit and exceptions of the rule (variant C; not chosen).

## Decision

Option 1.

1. **A new key `conventions.disabled_rules`.** A list of rule codes; their findings are not reported (`codeskimr check`, `check_conventions` and the screen all use the use case, so all three agree) and they are listed in `not_checked`, so a clean report never reads as "all rules met" when a project file (possibly a foreign one) has switched rules off. Only `CHK-101`, `CHK-102`, `CHK-104`, `CHK-105` and `CHK-106` can be switched off; any other entry is `CFG-101`. The default is the empty list. `CHK-103` follows the layers and is shown with a switch that is greyed out and says so.
2. **Three commands.**
   - `conventions.rules` (permission `read`, input `project`) answers the six rules with `enabled`, `unit`, `value`, `default`, `max` and `fixed`, and the `file_version` of the project file (ADR 0112 addendum). The value is the one in effect (defaults, user file, UI settings, project file).
   - `conventions.set` (permission `manage`, input `project`, `changes`, optional `file_version`) takes per rule `id`, `enabled`, an optional `value` and `reset`. A `value` writes the limit; `reset` takes the key out so the default counts again; neither leaves the limit as it is, so a switch never changes a limit. At most 16 changes per call. An unknown rule, `CHK-103`, a limit for a rule without one, or a value outside 1 to `max` is `CFG-101`; a file that changed since it was read is `CFG-106`.
   - `conventions.preview` (permission `read_source`, input `project`, `id`, `value`; the value is checked like the one of `set`, `CFG-101`) checks the files once with the looser of the two limits and answers `now` and `then`: how many findings the rule gives with the limit in effect and with `value`. A rule that is switched off is counted anyway, so one can see what it would find before switching it on. It shares the lock of `conventions.check` (`PRJ-304`).
3. **Where it is written.** Into the `[conventions]` table of the project file of a folder project, like the rules of ADR 0112: only that table is written anew at the end, every other line and comment stays, comments inside `[conventions]` are rewritten; the same atomic replace, the same check that the result is a valid project file, the same `PRJ-101` for a Git project. Other keys of the table (`duplicate_min_lines`, `test_folders`, …) are kept. When the table ends up empty it is removed. The file is the project's, so the rules travel with Git to everyone who uses the project.
4. **The console.** What the console can do stays: the file is edited by hand or the key is given with `--set conventions.max_parameters=4` or `--set 'conventions.disabled_rules=["CHK-106"]'`, and `codeskimr check` applies it. There is no new subcommand that writes the file, as for the rules of ADR 0112; the three commands are REST only, not MCP tools: an agent edits the file as it edits any other file.
5. **The screen.** Below the findings, a table "Rules and limits" (sortable, with width handles, ADR 0097 and docs/ui.md) with the switch, the rule, what it checks, the limit and the pen. A limit that is not the default is marked and names the default in its tooltip. The dialog explains the rule, has a stepper with the default beside it, says how many findings the files give with the typed limit ("with 12 the check finds 9 instead of 2 (7 more)"), and has "Back to the default", "Cancel" and "Save". Functions that cannot be used are greyed out with the reason as tooltip: the switch of `CHK-103`, the pen of a rule without a limit, everything for a Git project.
6. **Exceptions stay as they are.** The marker `codeskimr: allow CHK-102` (ADR 0070) and `conventions.test_folders` are not edited here; the screen names them under the table.
7. **Not changed.** The limits and defaults of the repository's own CI (clippy, Dylint, jscpd) and the rule that CodeSkimr's own code keeps them (CLAUDE.md rule 5): the table changes what a project's file asks of that project, not the thresholds of this repository, whose file is `config/default.toml`.

## Consequences

- No behaviour changes for projects that do not use the table: `disabled_rules` defaults to empty.
- A rule that is switched off can hide real problems, so the table marks it (greyed row) and every report names it under `not_checked`.
- A preview is a full analysis of the folder, as long as a check; the dialog waits 600 ms after the last key and the run is exclusive per project.
- Whoever has the permission `manage` can change the rules of a project, which is the same person who could edit the file.
- New codes: none (`CFG-101`, `CFG-102`, `CFG-104`, `CFG-106`, `PRJ-101`, `PRJ-304` exist).
