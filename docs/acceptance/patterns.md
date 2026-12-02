# Design pattern detection: measurement (ADR 0152, package 2)

Measured on 2026-12-02 with `codeskimr patterns` on the newest snapshot of public projects only: CodeSkimr (Rust), pallets/click (Python), stacknoise/detailed-energy-card (TypeScript, the entry `corpus/typescript`) and google/gson (Java, the entry `corpus/java`, whole repository including its tests). Pack level 1, no level 2 tools. Only percentages and kinds of causes are given here, no private counts.

## What the ADR asks for

A pattern may be shown as `certain` only if the precision of its `certain` level on a set of known places is at least 90 %. Below that it is delivered as `probable` only and marked "experimental". The recall is reported and sets no limit.

## Precision of the level `certain`

Every `certain` place the command lists was checked by hand against the code.

| Project | `certain` places | Judged right |
|---|---|---|
| Rust (CodeSkimr) | none | none to judge |
| Python (click) | none | none to judge |
| TypeScript (detailed-energy-card) | none | none to judge |
| Java (gson) | 32 places of 2 patterns | 100 % (the factory method and decorator places are the `TypeAdapterFactory` and `InstanceCreator` families and the wrapper `TypeAdapterRuntimeTypeWrapper`) |

The decorator and factory method rules were measured (all `certain` places on gson, one project of one language, are right) and deliver `certain` places (`measured = true` in their `[detect]` table). The observer, strategy and singleton rules found no `certain` place in these four projects, and the rules of the eleven later lessons (abstract factory, builder, prototype, adapter, facade, proxy, composite, command, state, iterator, template method) were not run on them at all, so their precision is not measured: as ADR 0152 asks, they deliver `probable` places only and mark them "experimental" (`measured = false`, field `experimental` in the answer, a chip in the table and a mark at the count in the catalogue) until issue #1131 brings the measurement. A rule changes to `measured = true` together with its measurement.

## What the level `probable` shows

`probable` means that only the structure matches; it makes no claim of its own and is not measured against a threshold. It is noisy where a language gives many types the same shape: in the Python and Java projects the rule of the decorator and the strategy marks classes that extend a base and hold a value of that base type (for example the command classes of click or the adapter classes of gson), which is the structure of the pattern but not always its intent. That is why the page calls the detection an approximation.

## Recall

Not measured yet. The set of known places per pattern (ADR 0152, "Accuracy is measured") has to be written by hand by the author of the rule and checked by the reviewer; this package brings the measurement of the precision and the list above. The set for the recall is an open follow-up.

## Time

`patterns/find_100k_loc`: about 65 ms against a budget of 1,000 ms (`docs/benchmarks.md`).
