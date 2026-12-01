# 0143 – The accuracy table of the blueprint follows the acceptance report

Status: accepted (a correction of numbers, issue #607; no decision changes)

## Context

Blueprint 17.2 holds a table with the state of the level 2 measurement per language. It still showed the hand-made measurement of 2026-11-14: Python with 63.3 % precision (import lines counted as uses, #250) and Java with 90.9 % and 87.9 %. Since then `docs/acceptance/level2.md` (2026-11-15, through the real way: `codeskimr level2 confirm` and `codeskimr scan`) and the method of 2026-11-20 measured Python at 67.2 % and 99.1 % and Java at 100 % and 100 %, and the numbers of Rust and TypeScript moved a little. The sentence under the table said that Java did not reach the target and that the numbers were no acceptance, which the report contradicts. Rule 9 of `CLAUDE.md` asks for an ADR for every change of the blueprint, also a correction.

## Decision

1. The table of blueprint 17.2 takes the numbers of seed 1 (150 symbols) of `docs/acceptance/level2.md` for Rust, TypeScript, Python and Java. The row of C# does not change: the report measured the same numbers.
2. The text around the table names its source (the report, the real way, the method of 2026-11-20) instead of the hand-made measurement, and says that the 99 % target is reached on the samples of Rust, TypeScript and Java.
3. The blueprint keeps only the state of seed 1 and points to the report for seed 2 and the causes. A new measurement changes the report first, and the table follows it with a change like this one.

## Consequences

- No code, threshold or target changes. The targets of 17.2 (recall and precision of 99 % per language with an indexer) stay as they are.
- Python and C# still do not reach the target; the decision on how to treat them stays with the product owner (as the blueprint says).
