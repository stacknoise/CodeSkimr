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

The decorator, factory method and composite rules were measured and deliver `certain` places (`measured = true` in their `[detect]` table). Decorator and factory method: all `certain` places on gson are right. Composite: the four `certain` places of the 2026-12-02 run of the eleven later lessons (click: `Command` and `Group` as the component and the composite, `CommandCollection` as a composite of groups) are all right; this is a small sample of one project of one language, so the rule is to be watched when more projects are measured.

The eleven later lessons were run on the same four projects on 2026-12-02 with their rules set to `measured = true` for the run only; every `certain` place was checked against the code:

| Pattern | `certain` places | Judged right | Cause of the wrong places |
|---|---|---|---|
| Adapter | 27 (gson) | about 15 % | In gson `Adapter` is the name of its own concept (`TypeAdapter`, type adapter factories); only `TreeTypeAdapter` and `ProtoTypeAdapter` adapt one interface to another, `InterceptorAdapter` is a decorator |
| Builder | 2 (gson) | 50 % | `ProtoTypeAdapter.Builder` is a builder; `JsonReader.JsonStringBuilder` collects characters and is none |
| Command | 4 (click) | about 50 % | In click a `Command` is the command line command of the library; `Command` and the invoking `Context` fit the pattern, the subclasses and the name fit by chance |
| Composite | 4 (click) | 100 % | none |
| Abstract factory, prototype, facade, proxy, state, iterator, template method | none | none to judge | no place has the structure together with a name hint in these four projects |

A rule needs at least 90 % on its `certain` places; below that, or without any `certain` place, it delivers `probable` places only and marks them "experimental" (`measured = false`, field `experimental` in the answer, a chip in the table and a mark at the count in the catalogue). That holds for observer, strategy, singleton, adapter, builder, command, abstract factory, prototype, facade, proxy, state, iterator and template method. A rule changes to `measured = true` together with its measurement; the seven patterns without a place need a project that has one (a set of known places, see recall) before they can be measured.

## What the level `probable` shows

`probable` means that only the structure matches; it makes no claim of its own and is not measured against a threshold. It is noisy where a language gives many types the same shape: in the Python and Java projects the rule of the decorator and the strategy marks classes that extend a base and hold a value of that base type (for example the command classes of click or the adapter classes of gson), which is the structure of the pattern but not always its intent. That is why the page calls the detection an approximation.

## Recall

Not measured yet. The set of known places per pattern (ADR 0152, "Accuracy is measured") has to be written by hand by the author of the rule and checked by the reviewer; this package brings the measurement of the precision and the list above. The set for the recall is an open follow-up.

## Time

`patterns/find_100k_loc`: about 65 ms against a budget of 1,000 ms (`docs/benchmarks.md`).
