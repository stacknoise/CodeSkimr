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

The decorator and factory method rules were measured (all `certain` places on gson, one project of one language, are right) and deliver `certain` places (`measured = true` in their `[detect]` table).

The eleven later lessons were run on the same four projects on 2026-12-02 with their rules set to `measured = true` for the run only; every `certain` place (a place is one row of the answer: a symbol in a role) was checked against the code. A place counts as right if the symbol plays the role in the pattern as the lesson explains it.

| Pattern | `certain` places | Judged right | Cause of the wrong places |
|---|---|---|---|
| Adapter | 27 (gson, 1 project) | 4 of 27 | In gson `Adapter` is the name of its own concept (`TypeAdapter`, type adapter factories); only `TreeTypeAdapter` and `ProtoTypeAdapter` adapt one interface to another, `InterceptorAdapter` is a decorator |
| Builder | 2 (gson) | 1 of 2 | `ProtoTypeAdapter.Builder` is a builder; `JsonReader.JsonStringBuilder` collects characters and is none |
| Command | 4 (click) | 2 of 4 | In click a `Command` is the command line command of the library; `Command` and the invoking `Context` fit the pattern, the subclasses fit by structure only |
| Composite | 4 (click, one family of classes) | 4 of 4 | none; but the four places are one instance (`Command`, `Group`, `CommandCollection`) in one project, and the name hints `Group`, `Folder` and `Directory` are generic, so the result says too little |
| Abstract factory, prototype, facade, proxy, state, iterator, template method | none | none to judge | no place has the structure together with a name hint in these four projects |

A rule needs at least 90 % on its `certain` places; below that, or without any `certain` place, it delivers `probable` places only and marks them "experimental" (`measured = false`, field `experimental` in the answer, a chip in the table and a mark at the count in the catalogue). That holds for observer, strategy, singleton and all eleven later patterns; a rule changes to `measured = true` together with its measurement. A measurement counts only with at least 10 checked `certain` places from at least 2 projects (decision of 2026-12-02, ADR 0152); composite stays experimental although it scored 4 of 4 on 4 places of 1 project. The seven patterns without a place need a project that has one (a set of known places, see recall).

## What the level `probable` shows

`probable` means that only the structure matches; it makes no claim of its own and is not measured against a threshold. It is noisy where a language gives many types the same shape: in the Python and Java projects the rule of the decorator and the strategy marks classes that extend a base and hold a value of that base type (for example the command classes of click or the adapter classes of gson), which is the structure of the pattern but not always its intent. That is why the page calls the detection an approximation.

## Recall

Measured on 2026-12-28 on two public teaching corpora whose examples are assigned to a pattern by hand (the folder or file carries the name of the pattern): iluwatar/java-design-patterns (Java, one folder per example) and faif/python-patterns (Python, one file per example). A pattern counts as found if the rule delivers at least one place (any role) in its own example; the roles were not compared one by one. Every delivered place is `probable`; no `certain` place occurs in either project. `codeskimr patterns`, level 2 off, main of 2026-12-28.

| Corpus | Patterns with a rule and an example | Own example found | Recall |
|---|---|---|---|
| java-design-patterns | 17 | 10 | 59 % |
| python-patterns | 13 | 2 (state, decorator) | 15 % |

- Java found: abstract factory, adapter, builder, facade, iterator, observer, proxy, singleton, state, strategy. Not found: command (the example works with lambdas; the four places go to the front controller example, whose structure is right), composite, decorator, factory method, prototype, repository, template method.
- Python not found in the own example: abstract factory, adapter, builder, command, composite, facade, iterator, observer (its places lie in the publish-subscribe example instead), prototype, proxy (only `lazy_property` of the lazy evaluation example is reported), strategy. The builder example is reported as a factory method and the composite example as a decorator.
- Places in examples of other patterns are many for strategy (56), factory method (75), repository (27) and decorator (18) in the Java corpus; they are the structure of the pattern without its intent (the `probable` level).
- The rules for state, command and adapter (#1688) deliver no place on click and detailed-energy-card, and on gson only `probable` adapter places that follow the name `Adapter` of the library.
- Not done: a hand-written list per role for CodeSkimr itself, click, detailed-energy-card and gson (ADR 0152). The container does not scan CodeSkimr, and click and detailed-energy-card give no place for the three rules above (gson gives only the name-based `probable` adapter places). The recall of the `proxy` rule on TypeScript and Rust (a proxy that only holds its own interface falls under decorator) is not measured because no public example is at hand.

## Time

`patterns/find_100k_loc`: about 65 ms against a budget of 1,000 ms (`docs/benchmarks.md`).

## Second round: replaceable behaviour (ADR 0227, 2026-12-11)

A review of a private Python and TypeScript project found nearly all places wrong. The rules were changed (see the ADR) and measured on synthetic corpora only (`corpus/patterns`, `tools/measure_patterns.py`); no private name, code or count is kept in the repository. On the corpora the strategy precision rose from 0 % (Python) and 22 % (TypeScript) to 100 %, the factory recall from 0 % to 100 %. These corpora do not count for `measured = true` (10 places, 2 projects, 90 %, decision of 2026-12-02): all places stay `probable` and experimental until a measurement on public projects.

The decorator and factory method rules were measured on gson (2026-12-02) with the old rules. Their rules changed (ADR 0227), so that measurement no longer holds: both are set back to `measured = false` (probable, experimental) until they are measured again. The same round added the lesson repository (name hint required), judged JavaScript (only shapes that need no type annotation: template method, factory method, abstract factory, iterator, singleton, builder) and found free functions that return a family (`create_store`).

## The type in front of a Java field as what a class keeps (issue #2446, 2026-12-28)

In Java the symbol of a field starts at its name, so the type written in front of it (`private final Troll decorated;`) is a type use that is assigned to the class around the field, not to the field. `kept` (the types of the fields and constructor parameters of a type) therefore held only the constructor parameters, and the decorator rule found a Java class only if it had a written constructor (not with Lombok or field injection). The facts of the patterns now also take a type that stands directly in front of the name of a field as `declared` (`TypeFacts.declared`), and only the rules of the `wrapper` shape (decorator, composite) count it as kept, and only in Java (`DECLARED_FIELD_LANGUAGES`). C# has the same symbol shape, but a constructor is written there and its parameter already counts; the field only added a chain of responsibility (`AbstractHandler` and its `_nextHandler`) as decorator, so C# is left out. A type inside another (`List<Troll> trolls`) does not count. The name of the field must follow after exactly one character, so a field with several spaces, a tab or a line break before its name, an array and the second declarator of `Troll a, b;` are not recognised; that only misses places and never invents one. Nothing is stored differently: references, usages, impact, coupling, layers and comparisons do not change, and no full scan is needed.

The rules of the `family` shape (strategy, observer, state, command, repository) still need `kept` for their holders: counting the field there made strategy places grow from 62 to 138 in java-design-patterns, mostly wrong (abstract factory, bridge, flyweight), so it stays out.

Measured on the public corpora, main against this change, every pattern separately: java-design-patterns 236 to 238 places (decorator `Troll` and `ClubbedTroll`, both right; two places are too few to show 90 %, they only show that the case is found), design-patterns-csharp, gson, python-patterns and click unchanged. The accuracy of usages (`tools/accuracy/measure.py`, 1000 symbols, seed 4) is identical before and after for Java (gson) and C# (GuardClauses).

## A base that keeps its own children, and what stays as it is (issue #2446, 2026-12-28)

**Composite in Java.** Java writes the composite with the list of the children in the base (`List<LetterComposite> children` in `LetterComposite`, with `Word` and `Sentence` below it). The rule of the composite looked for a variant that keeps its base, so this form was missed. The rule has a second shape now (`container`, `also` in `patterns/composite.toml`): a base with a name hint that keeps its own type as a field (a method that takes or returns its own type does not count) and has at least one direct variant gives the places base and variant. The name hint stays required, so a class that holds a list of itself without the name claims nothing. Limits: a single field of the own type (`Node next`, a chain) counts like a list, because the facts do not tell the two apart; the symbol of a Java method includes its return type, so a method that takes or returns its own type is attributed to the method and does not count (checked with a small example), while a field type is attributed to the class itself, which is what the rule reads. Measured against main on the public corpora, every pattern separately: java-design-patterns +4 places (`LetterComposite`, `Letter`, `Word`, `Sentence`, all right), click +1 (`CommandCollection`, right), the others unchanged; five new places, five right. All are `probable`.

**What is on purpose.** The rules give up recall for precision (ADR 0227), so these examples of the corpora are not found and should not be:
- template method, factory method and repository ask for a name (`*Template`, `*Report`, `create*`, `*Repository`); an example that calls them `StealingMethod`, `manufactureWeapon` or something else is not found.
- command and strategy built from lambdas, `Runnable` or functions have no class to find.
- In Python, duck typing gives no base class and no annotation, so no family. Patterns that Python usually solves without classes of their own (strategy, command, observer, iterator, prototype, facade) are not detected.
- A corpus that gives two examples the same namespace and class names (design-patterns-csharp for composite and decorator) makes the references `probable`, which the rules ignore; the measurement of such a folder is not reliable.
- Prototype in Java is a known gap. In the one example of the corpora the base keeps the `copy` method itself and the variants override nothing, so the rule (a hinted base whose variants override its copy method) finds no place. A rule for it needs a new shape (a hinted base with its own copy or clone method and at least two variants), and the public corpora hold only this one example, so it cannot be measured against the 90 % yardstick. It is not built; it is taken up when a second example shows up.

## A C# property as what a class keeps (issue #1688, 2026-12-28)

C# writes the state of an object often as a property (`public State Current { get; set; }`, also a positional parameter of a record), not as a field. The facts of the patterns counted as `kept` only fields and constructor parameters, so the rules that need `kept` (the `family` rules without a named base and the decorator rule with `demands = ["override"]`) missed a holder or wrapper that keeps its base as a property. In C# a property now counts like a field (`SymbolKind::Property` in `Source::keeps`, only in the languages of `KEPT_PROPERTY_LANGUAGES`). A method whose return type is the base is still no keeper. Limit: a property that only computes and returns an instance (`Troll Fresh => new Troll()`) counts as kept as well, because the facts do not tell it from an automatic property.

**Why C# only.** Several packs report properties (TypeScript, Kotlin, PHP, Swift, Dart and the parameters of a Java record). Counted everywhere, the change added six places in java-design-patterns, four right (the invoice strategy with its holder and two variants) and two wrong (the node of a binary tree, a record that holds two nodes, is reported as decorator), so the share fell below 90 %. A language is added to the list only after its own measurement; TypeScript and Python showed no change in the public corpora here (detailed-energy-card, python-patterns, click), which proves nothing for them.

Measured on public C# projects, before and after, every pattern separately: Polly 99 to 104 places, MediatR 74 to 75, design-patterns-csharp unchanged at 50, nothing lost. The six new places were checked in the source and are right: `ReloadableComponent` wraps a `PipelineComponent` property and delegates to it (decorator), `MediatRServiceConfiguration` holds the family of `INotificationPublisher` as a property (strategy holder), and `AdvancedCircuitController` with `IHealthMetrics`, `RollingHealthMetrics` and `SingleHealthMetrics` (strategy: base, two variants, holder). All are `probable`; there is no `certain` place in C# without the indexer of level 2, so `measured` stays as it is. That a state family is also reported as an observer base is covered by a test (`a_state_family_that_an_observed_holder_keeps_is_no_observer`) and does not show in any of the three C# projects. Nothing is stored differently and no full scan is needed.
