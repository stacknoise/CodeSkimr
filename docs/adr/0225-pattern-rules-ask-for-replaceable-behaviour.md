# 0225 – Pattern rules ask for replaceable behaviour

Status: proposed (the decision card for the product owner is open; the parts 1 to 4 are implemented, the parts 5 to 7 wait for the answer). Refines ADR 0152. Source: a review of the page "Patterns in the project" on a project of the product owner (private; nothing of it is kept here).

## Context

The review found that nearly all of 100 places were wrong and that factory, strategy over `typing.Protocol` and repository were not found. The causes sit in the rules of ADR 0152:

1. The shape `family` is "a base with two variants and a holder". Exception hierarchies, data models with a serialising base and framework base classes have exactly that shape, so they were strategies.
2. The shape `wrapper` is "a variant that holds its own base". A method with a parameter of the base type is enough, so template-method inheritance became a decorator.
3. An observer needs only a base with variants and a holder with a hinted member; a client with plain data types around it was one.
4. `typing.Protocol` and structural typing have no inheritance edge, so no family existed.
5. A factory was only "a member that variants override"; a registry or a branch that returns one of several types was not seen.
6. JavaScript is `not_judged`.
7. No place is ever `certain`, because no rule reaches the measurement bar of 2026-12-02 (10 places, 2 projects, 90 %).

## Decision

1. **Replaceable behaviour.** The rules strategy, observer, state, command and decorator get `needs_override`: a variant counts only if it overrides (same name, or an override reference) a method of the base, and a base without a method has no family. Exceptions and data types drop out.
2. **A plain class is no strategy by structure.** `plain_class_needs_hint` (strategy): a base of the kind class counts only with a type hint (`*Strategy`, `*Policy`); interfaces, traits and protocols do not need it.
3. **Keeping is not passing.** The facts get `kept`: the types of fields and of constructor parameters. A decorator keeps its base (`kept`), a method that only takes it as a parameter does not. A holder of a strategy keeps the base; a type that only returns it does not.
4. **Structural typing.** `[patterns] structural = true` in the packs of Python, TypeScript and TSX. A Python class that lists `Protocol` as a base is an `interface` (new modifier kind in the pack). A class that has all methods of an interface of the same language and does not name it gets the interface as a base before the rules run (`crates/application/src/pattern_structural.rs`). An interface without a method claims nothing. These places are `probable` like all others.
5. **Factory by return type.** `also = "producer"` for factory-method: a class with a `create*`, `make*` or `build*` member whose declared return type is a base with two variants is a creator; the registry or branch behind it is not read. Free `create_*` functions are not found yet (the facts are about types).
6. **Measurement.** `corpus/patterns/{python,typescript}` are synthetic projects with `expected.toml`; `tools/measure_patterns.py` prints precision and recall per pattern. They guard against regressions. They cannot set `measured = true`: the bar of 2026-12-02 asks for real projects, so places stay `probable` (and "experimental") until issue #1131 is measured on public projects.
7. **Not done here, for the product owner to decide:** a lesson and a rule for the Repository pattern (it is not one of the 16 lessons), judging JavaScript (it has no type annotations, so no holder or return type is known), and free factory functions.

## Measurement (synthetic corpora, 2026-12-11)

| Pattern | Before (precision / recall) | After |
|---|---|---|
| strategy, Python | 0 % / 0 % (8 wrong places, protocol missed) | 100 % / 100 % |
| strategy, TypeScript | 22 % / 100 % (18 wrong places) | 100 % / 100 % |
| factory method, both | 0 % recall | 100 % / 100 % |
| observer, TypeScript | 100 % / 100 % | 100 % / 100 % |
| decorator, both | (no positive case before) | 100 % / 100 % |

The numbers show that the known wrong classes are gone and the known right ones are found; they say nothing about other code, which is why the places stay experimental.

## Consequences

- Fewer places, fewer wrong ones. A strategy through setter injection is not found (the base is neither a field nor a constructor parameter); that is the price of ignoring the return and parameter uses.
- A structural match can hit a class that merely has the same method names. The rule needs at least a holder and two variants, and the place stays `probable`.
- New rule keys (`needs_override`, `plain_class_needs_hint`, `also`) and the shape `producer`; the pack key `[patterns] structural`.
