# 0170 – Too little material is a hint, not an error, of level 2

Status: accepted (decision of Anton of 2026-12-03, card "Hinweis statt Fehler"). Cause found in a test of 1.1.0-rc.13 with a C# project that holds a few Python helper scripts.

## Context

`scip-python` ran for the few Python files of a C# project and the import failed with `RES-302` ("too few places of the SCIP index could be matched"). The scripts hold almost no uses of project symbols (most of their uses point into libraries), so the share that mapped was zero or tiny. Lowering `level2.min_mapped` did not help, because "no use mapped" fails whatever the share says (ADR 0033, decision 7 of the import). The red error told the owner that something is wrong, when nothing is: a handful of scripts is no material for an exact check. Leaving the language out of the scope made the error go away.

## Options

1. As before: `RES-302`, red error. The owner leaves the language out of the scope.
2. A hint instead of an error when an index holds very few uses of project symbols (chosen).
3. Skip such a language without a word. Rejected: the reason would be invisible.

## Decision

1. **New setting `level2.min_project_uses`**, default 20, 0 turns the check off. It counts the uses of project symbols that the index holds (mapped or not; library uses do not count).
2. **An index that covers files but holds fewer uses is no failure.** The import ends with the new code `RES-305` (`scip_too_little_material`, severity warning). Level 2 gives no verdict for the language, the references of level 1 stay as they are, and the report names the reason `too_little_material` (a skipped language, not a failed one).
3. **Order of the checks:** an index that covers no file still fails with `RES-302` (the paths do not fit, which is a real problem); then the minimum of decision 1; then the share and "no use mapped" as before.
4. **Where it shows:** the summary of the console (a line "skipped (too few uses …)"), `scan --json` (`reason.code` `too_little_material`) and the report of the project page (a neutral note, no red box). German and English texts.

## Consequences

- New error code `RES-305` in `errors/error-codes.toml`, the blueprint (Appendix A) and the generated files.
- `ImportRequest` gets `min_project_uses`; `SkipReason` and the skipped reason of the console get `too_little_material`.
- A project with real code in a language but a very small share of it (under 20 uses) gets the hint instead of a verdict. The owner can lower the setting or set 0 to get the old behaviour.
- The Parameter dialog shows the new setting with an explanation in German and English, and the UI may save it (`UI_EDIT_LEVEL2_KEYS`, ADR 0167); it counts from the next run of level 2.
- There is no upper cap in the validation on purpose: the type (`u32`) bounds the value, and a value that is too high only turns every language into the hint `RES-305`, with level 1 kept; it cannot cost memory or time and cannot hide a failure, so a cap would protect nothing (unlike `level2.max_created_symbols`).
