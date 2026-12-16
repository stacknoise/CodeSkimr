# 0242 – Filter and sort the convention findings on the server

Status: accepted (package of the coordinator, 2026-12-16; issue #1537; follow-up of ADR 0116, ADR 0117 and ADR 0205)

## Context

The screen "Conventions" received every finding of a check in one answer and filtered and sorted them in the browser (#1532; the cap `mcp.max_limit` stayed for agents). On a first check of a very large project that is tens of thousands of findings in one answer, each with its symbol, its message and the copy it names. ADR 0205 says that a list that is cut is sorted and filtered on the server before the cut; this list was the one screen that avoided the cut by sending everything.

## Options

1. **Windows from a kept result.** `conventions.check` runs the analysis once and keeps the findings in the memory of the program; the screen asks for one window at a time with the filter and the sort in the request.
2. **A new check per window.** No state on the server, but every press on a column head would analyse the whole folder again.
3. **Keep sending everything.** Nothing to build; the answer grows with the project.

## Decision

Option 1.

1. **`conventions.check` answers the figures, not the findings.** `files_checked`, `total`, `known`, `baseline_entries`, `by_severity`, `unchecked`, `unmatched` and `not_checked` stay; `findings` is an empty list. The findings, with their `symbol_ref`, are kept per project until the next check of that project (and are dropped when the baseline is written).
2. **`conventions.findings`** (permission `read_source`, read-only) takes `project` and the optional `text`, `rule`, `severity`, `show_known`, `sort` (`rule`, `symbol`, `owner`, `path`, `line`, `measure`), `descending`, `offset` and `limit` (100 by default, 1000 at most). It filters all kept findings, sorts them, and cuts the window afterwards. It answers `findings`, `shown` (how many pass the filter), `listed` (how many the check lists; the known ones only with `show_known`), `rules` and `severities` (what the listed findings hold, for the two dropdowns), `offset` and `next_offset` (`null` on the last window). A project without a kept check is checked first, so a restart of the program never leaves the screen without an answer.
3. **One order.** Texts sort like the other lists of ADR 0205 (`SortKey`, the name of the symbol itself before its whole name); two findings that are equal keep the order of the check.
4. **The dialog "View entries"** needs to know which entries of the baseline no finding matches any more. `conventions.baseline_entries` now answers `done` and `symbol_ref` per entry, read from the kept known findings, so the screen does not need the findings for that either.
5. **The screen** asks for the first window after every check and after every change of the filter, the sort or the switch of the known findings (the text of the search after a pause of 250 ms), drops the answers to older questions, and shows "N of M findings are listed" with a button "Show more" that appends the next window.

## Consequences

- The answer of a check no longer grows with the number of findings; a window is at most 1000 findings.
- The program keeps the findings of the last check of each project in memory until the program ends. The findings are small next to the scan itself, and one check per project is kept at a time.
- The Markdown and SARIF exports still check the folder afresh (ADR 0159); they do not use the kept result.
- A filter or a sort that the screen did not offer before (the server accepts them) is available to other callers of the command.
