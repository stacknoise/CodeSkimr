# 0120 – Count a usage of the statistics by the symbol it comes from, and a budget for the overview

Status: proposed (issues #638 and #639, follow-ups of #636 and ADR 0081, extends ADR 0091; the value of the budget is the proposal to Anton, to be confirmed with the merge)

## Context

Two limits that the review of the statistics screen (ADR 0081, "Limits") left open.

**Usages from test code (#639).** The statistics left out references of the kind `test`, and only references in files that the language pack knows as test files get that kind. So a call from `#[cfg(test)] mod tests` inside a production file counted as an ordinary usage: a function that only its own unit tests call counted as used and could rise in "Most used". And with "Include tests" on, the helpers of the tests were listed as "no usage found", even if many tests call them, because calls from tests were never counted at all.

**Budget (#638).** ADR 0091 already stores the numbers the screen asks for (the read model the issue asks for as the second step), but blueprint 16.1 had no budget for the questions of the overview, and the benchmark `statistics/overview` was only compared with the base commit.

## Decision

1. **A usage counts by its source.** A usage is a reference whose source is not its target. It comes from test code if the reference has the kind `test` or if its source symbol is test code (`mark_tests`: a test file, a test folder or a module named like one, for example `mod tests` inside a production file). `symbol_statistics` keeps two tallies per symbol: `certain` and `total` count the usages from production code, `test_certain` and `test_total` the usages from test code. The domain type is `UsageSplit`; `SymbolFacts.usage` is the production tally, `SymbolFacts.test_usage` the other one, `SymbolFacts::used(with_tests)` the one the screen shows.
2. **"Include tests" decides which usages count.** Off: only production code counts; a function that only tests call is "without usage" (and not among the most used). On: the usages from tests count, too, and test code itself is listed; the helpers of tests that tests call are used. The same holds for the sums of the overview, the counts of the unused symbols and `find_unused` of the MCP server and the command line.
3. **The test mark comes first.** `load_facts` marks the test code for the test folders of the settings before it counts, so the numbers depend on `conventions.test_folders` as before (the numbers remember the folders they were counted for).
4. **Schema 28.** New columns and one index (see `docs/storage.md`); the migration deletes the numbers of all snapshots, which are counted again at the first question, as for a snapshot without them (ADR 0091). The ranking of the most used symbols with tests included reads the new index; the rankings without tests keep theirs.
5. **A budget.** `budgets.statistics_overview_ms = 20` (blueprint 16.1): the questions of one `stats.overview` (four cards, the counts of the unused symbols, the sums) on a project of 20,000 symbols and 100,000 references, from the stored numbers, measured by `statistics/overview` and compared with the base commit like every benchmark. Counting the numbers once (after the scan, in a thread of its own) is not budgeted; it is reported, as level 2.

## Measurement

Release build, 4 cores, noisy, 2026-11-28: the questions of one overview 2.9 ms (budget 20 ms); counting the numbers once for 20,000 symbols and 100,000 references 163 ms. More in the section "Statistics benchmark" of `docs/benchmarks.md`.

## Consequences

- The default view changes: symbols that only tests use show up as "no usage found" (they are production code that no production code uses). That is what the issue asks for; "no usage found" still never says "dead".
- The count keeps one small record per reference while it runs (source, target, certain, kind), about 24 bytes per reference, in the thread after the scan: 72 MB for 3 million references, instead of the tallies per symbol only.
- A new budget key in the configuration; user configuration can override it like the other budgets.
