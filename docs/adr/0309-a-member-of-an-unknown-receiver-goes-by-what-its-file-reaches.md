# 0309 – A member of an unknown receiver goes by what its file reaches

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen für TS, Python, Java"; label `blueprint-change`)

## Context

When the receiver of `a.size` has no known type, level 1 keeps the name alone and every project symbol of that name is a candidate, `probable` (ADR 0033: level 1 never drops a match). In TypeScript and Python that is the usual case for properties and fields, and it is where the precision is lost. Issue #145, TypeScript, 150 symbols, seed 1: 62 of the symbols are properties; CodeSkimr reports 1391 uses of them, the reference tool 367, and 3 of ours are `certain`. Counting only `certain` uses the precision is 100 % at a recall of 35.7 %; counting all of them it is 28.7 % at 79.2 %.

A file can only mean what it reaches: its own symbols and the ones it imports. Most of the wrong candidates are members of types in files that the file never imports.

## Options

1. Keep every candidate (today).
2. Of the candidates keep the ones in the same file or below an imported symbol, if there are any; if none is reached, keep all (decision, as a pack setting).
3. Keep only the reached ones, also if none is reached. Loses every use whose type arrives by inference only.
4. Type more receivers (`this.field.x`, call results) in the pack queries, and leave the rule alone.

## Decision

Option 2, together with a measured but small part of option 4.

- `language.toml` gets an optional key `member_lookup` (`name`, the default, or `reach`). For a file of such a language and a member of a receiver of unknown type, the candidates are narrowed to the symbols that lie in the file itself or below a symbol that the file imports (any ancestor, so the member of an imported class counts). If none of the candidates is reached, nothing is dropped. Nothing else changes: the exclusion of tests and examples (ADR 0301) comes first, and the confidence stays `probable`.
- Set for `typescript`, `python` and `java`. Not set for `tsx` and `javascript` (no corpus to measure them on), for `rust` (the recall falls, see below) and for any other pack; C# is indifferent (seeds 1 to 4 unchanged).
- Option 4 was measured for TypeScript with the pattern `this.field` as a `Named` receiver (seed 1: precision 28.7 → 29.4 %, seed 2: 29.5 → 31.3 %, recall 79.2 → 79.2 % and 82.2 → 81.9 %). The gain is too small for a pack change of its own and is not part of this decision.

## Measured

`tools/accuracy/measure.py`, 150 symbols, same binary, `main` against this change, precision → precision / recall → recall in percent, seeds 1 to 4:

| Language | Precision | Recall |
|---|---|---|
| TypeScript | 28.7 → 44.6 / 29.5 → 41.4 / 29.6 → 40.6 / 30.8 → 41.9 | 79.2 → 79.2 / 82.2 → 82.0 / 69.6 → 69.6 / 85.6 → 85.5 |
| Python | 66.4 → 70.6 / 36.8 → 46.3 / 43.0 → 55.1 / 37.3 → 46.4 | 82.3 → 82.3 / 61.3 → 61.3 / 74.1 → 73.6 / 73.8 → 73.8 |
| Java | 47.7 → 53.4 / 59.0 → 66.4 / 66.4 → 70.3 / 74.3 → 79.6 | 84.0 → 83.8 / 91.2 → 90.8 / 93.6 → 93.4 / 89.6 → 89.3 |
| Rust (rule on, key not set) | 65.4 → 76.3 / 63.2 → 70.0 / 65.7 → 74.6 / 67.4 → 80.0 | 86.4 → 85.1 / 83.5 → 82.5 / 79.5 → 78.4 / 77.6 → 76.5 |
| C# (Roslyn workspace) | 71.7 / 38.8 / 23.5 / 62.9, unchanged | 99.7 / 98.7 / 99.5 / 98.4, unchanged |

The recall that is lost is the use of a member whose type the file never names: `x.symbol` where `x` is the result of a function. Rust has most of them (about one point), so its pack stays off; Anton decides whether the precision gain of 7 to 13 points is worth that. A better typing of such receivers (ADR 0231 for Rust results) would win the recall back.

## Consequences

- TypeScript, Python and Java show fewer wrong `probable` uses of members, so `find_usages`, impact and unused-symbol results of those projects get cleaner; the recall figures are within half a point.
- A new optional pack key (documented in `docs/language-packs.md`), plumbed like `global_names`.
- No migration. The references are written again by the next scan; a project of those languages needs a full scan to see the effect.
- Turning the key on for Rust (or for TSX and JavaScript after a measurement) is a one line change of the pack.
