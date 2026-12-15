# 0235 – `verify_change` checks a change after it was made

Status: accepted (the product owner chose "a tool of its own" for `verify_change` on a decision card on 2026-12-15; concept `agenten-optimum-konzept.md`, idea 2 and 3, wave B). Labels `blueprint-change` (a new tool in blueprint section 10.4) and `security-sensitive` (the tool may scan). It builds on ADR 0097 (comparison of two scans), ADR 0218 (tests that reach a symbol), ADR 0232 (`stale` and `refresh`) and ADR 0188 (the tools with a side effect).

## Context

An agent that changes code has to chain five calls afterwards: `rescan`, `impact_of_diff`, `check_rules`, `check_conventions` and `find_tests`. Each answer has its own shape, and the agent has to read the changed files out of the first to ask the others. In practice the chain is cut short, and the tests that belong to the change are guessed. All the parts exist; what is missing is the one call that puts them next to each other and says which points are open.

## Options

1. **A prompt only.** A MCP prompt names the calls in order (wave B, idea 9). Nothing is joined, the agent still reads five answers.
2. **A tool of its own** (chosen by the product owner). One call, one checklist. Built from the existing use cases; no new analysis.
3. **A flag on `impact_of_diff`.** Overloads a tool that compares two chosen snapshots with a question about the last change.

## Decision (option 2)

1. **One tool `verify_change(project?, limit?)`.** The permission is `read`. Prompts (idea 9) come in a later package and only name this tool.
2. **The scan.** Like `refresh: "if_stale"` (ADR 0232), and with its rules: the right `scan` is checked before the folder is read; a caller without it gets no scan and no extra reading of the folder, the answer says `refresh.outcome` `no_permission`, and the point `snapshot_current` stays `open`. A failing scan never fails the tool (`refresh.outcome` `failed` with its code). The tool is not read-only: it announces `readOnlyHint` false, and the blueprint list of the tools with a side effect names it. The scan is the only thing it writes.
3. **The change** is the difference between the newest scan and the one before it (`impact_of_diff` without `base` and `target`). So the answer is about the last change; two changes without a scan between them are one change. With a single snapshot there is no comparison: the answer has `compared` `null`, `unavailable` with `CMP-201` and only the point `snapshot_current`. No new error code.
4. **The checklist** has fixed points, each `done`, `open` or `unknown`, with the `count` of what is open:
   - `snapshot_current`: the folder is as the scan saw it (`stale`); `unknown` if that cannot be told.
   - `usages_adapted`: usages of removed or changed symbols whose holder no change touched (`not_touched` of ADR 0097), listed in `not_touched`.
   - `critical_reviewed`: critical symbols the change touches.
   - `rules_kept`: new violations of `check_rules` (not old burdens) with a place in a changed file, plus new layer edges that break the layering or close a cycle.
   - `conventions_kept`: findings of `check_conventions` in the symbols the change added, changed or moved. The findings of the whole changed files are counted apart (`in_changed_files`); a finding that the baseline knows is not counted.
   - `tests_reach_changes`: added, changed or moved callables (not marked as test code) that no test reaches (`tests.not_reached`); `tests.to_run` lists the tests that reach the others, the nearest first, each with the symbols it reaches, the distance and whether the way is checked. At most 25 symbols are asked (constant `VERIFY_MAX_TEST_SYMBOLS`), `tests.left_out` counts the rest.
5. **`unknown` is never `done`.** A part that cannot run gives `unknown` for its point: the project is no local folder or a changed file cannot be read (convention check), the rules cannot be judged, the reach was not counted. An empty list is shown as `done` only where the part ran.
6. **No new analysis.** The tool calls the code of `impact_of_diff`, `check_rules`, `check_conventions` and the reach of `find_tests`, and reads their answers through typed views, so a field that changes there breaks a test here and no key is spelled twice.
7. **What it does not see**, said in the field `note` of every answer: it runs no test and no compiler; usages are direct usages from the references of the scan (dynamic calls, reflection and configuration are not seen); `tests` is reachability in the call graph, not line coverage; a changed file that no symbol of the change belongs to is not in `changes.paths`; a changed test that the pack did not mark as test code can show as "not reached".
8. **Cut.** Every list holds `limit` entries (the configured default and maximum, as everywhere); a cut sets the notice `MCP-501` and `changes.complete` says whether the lists of the comparison were cut, so `paths` may miss files.
9. **Surfaces.** The MCP tool, the manual (`docs/manual/*/mcp.md`), `docs/mcp.md`, the blueprint list. The UI already shows the same facts on the screen "Change" (comparison, usages not touched) and "Tests and code"; a second page with the same checklist would only repeat them, so there is none. The command line gets no command in this package; a later package may add `codeskimr verify` if scripts ask for it.

## Consequences

- One call replaces the chain `rescan`, `impact_of_diff`, `check_rules`, `check_conventions`, `find_tests`; the agent reads one checklist.
- A caller with the right `scan` can start an incremental scan by calling a tool whose name does not say so. The description of the tool says it first, the answer reports what happened, the call is in the MCP log like every call, and the right `scan` is the same as for `rescan`. `remote_client` already holds it (ADR 0072).
- The answer is bigger than that of a single tool; `limit` bounds it, and a measurement of the size per call comes with the log evaluation of wave C.
- Wave C may add `detail` to shorten it; nothing here blocks that.
- Risk: the checklist could look like proof. `unknown`, the field `note`, the limits of point 7 and the manual say what it is not.
