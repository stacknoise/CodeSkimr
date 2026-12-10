# 0218 – Which tests reach a symbol, and which code no test reaches

Status: proposed (to be put to the product owner on a decision card; mock 92 of the concept for new analysis functions, chosen by the product owner on 2026-12-10 with "Tests zu Symbolen"). It builds on ADR 0033 (verified and probable references), ADR 0171 (chips "checked" and "assumed"), ADR 0205 (sort on the server before the cut) and the test detection of the convention check (CHK-101).

## Context

The scan already knows test code: a file counts as test file by the rules of the convention check (`conventions.test_folders`, language rules), symbols in it carry the fact `test`, and references from test files have the kind `test`. The reverse index can walk references. What is missing is the view on top: "which tests reach this symbol?" before a change, and "which code does no test reach?" when judging risk. The usage counts leave test references out on purpose, so no screen answers either question today.

This is reachability in the reference graph, not line coverage. A test that calls a function reaches it; the test may still assert nothing about it. CodeSkimr reads no run-time data and no Git history.

## Decision

1. **Words.** The feature says "reached", never "covered". Every screen, the manual and the tool description state that it is reachability in the call graph and not coverage.
2. **A test** is a callable symbol (function, method) in a test file. How tests are detected per language by attributes or names (`[Fact]`, `#[test]`, `test_`, `describe`) is not part of this ADR; the file rule of the convention check is the single definition, so both features judge the same way. A better detection is a later package and changes only the set of start symbols.
3. **Reach.** One multi-source walk from all tests along the references (outgoing, all kinds), as deep as `tests.max_depth` (default 8, constant `TESTS_MAX_DEPTH_DEFAULT`). Each reached symbol gets the shortest distance to a test and one nearest test. Two walks give the certainty: the first over certain references only (resolution is certain or level 2 verified it), the second over all. A symbol found by the first is **checked**, one found only by the second is **assumed**, as in ADR 0171. The switch "Only checked calls" shows the first walk only.
4. **States of a symbol:** `direct` (distance 1 or 2), `indirect` (distance 3 or more, constant `TESTS_DIRECT_MAX_DEPTH` = 2), `not reached`. Types count as reached if one of their members is; modules are listed by the share of their symbols that are reached.
5. **Questions.** (a) `tests.for_symbol(project, symbol, only_checked)`: the tests that reach the symbol, nearest first, each with distance, checked or assumed, file and the first step after the test (so a reader sees why). (b) `tests.untested(project, level, visibility, state, only_checked, sort, limit)`: the symbols no test reaches or only indirectly, with module, visibility, usages and state; sorted and cut on the server (ADR 0205), the totals (share reached, not reached, only indirect, tests and test files) come with it. Without a scan of the project both answer with an empty result and the reason, not an error.
6. **No storage.** Nothing is saved and there is no migration: the answer is computed from the references of the newest snapshot, kept in memory per snapshot like the other read models. A bench `tests/reach` (vscode-main size) has its own budget; if the walk is too slow there, a follow-up ADR counts it after the scan like the statistics (ADR 0091). The budgets in force stay.
7. **Surfaces.** One use case in the application layer; the UI page "Tests and code" (route `/tests`, left bar below "Rules"; tabs "Not reached by tests" and "Tests for one symbol", mock 92), the command `codeskimr tests <project> [--symbol NAME] [--untested] [--json]`, REST commands `tests.for_symbol` and `tests.untested`, and **one** MCP tool `find_tests` (with `symbol` it answers (a), without it (b)). Texts in German and English; new errors in `errors/error-codes.toml` first.
8. **Out of scope.** Coverage reports (lcov, Cobertura) as an extra column; the hint "changed and untested" from the snapshot comparison; per-language test attributes. Each would be its own decision.

## Consequences

- No schema change; an older build is not affected.
- Languages without exact references (basic tier) give mostly assumed reach; the screen shows the chips, the manual names the limit: dynamic calls, reflection, dependency injection and tests started by a framework through configuration create no reference, so "not reached" does not mean "untested for sure".
- Packages: (1) domain walk and application use case with tests, command `tests`; (2) REST commands and MCP tool; (3) UI page; (4) manual and CHANGELOG.
- Risk: the shortest distance can exceed the real meaning of "direct"; the constant is a setting of the screen text, not of the data, and can be changed without a new snapshot.
