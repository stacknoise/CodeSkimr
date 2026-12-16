# 0227 – Pattern rules ask for replaceable behaviour

Status: accepted (the product owner accepted it on a decision card on 2026-12-11 and chose to do the open parts in the same package). Refines ADR 0152. Source: a review of the page "Patterns in the project" on a project of the product owner (private; nothing of it is kept here).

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
5. **Factory by return type.** `also = "producer"` for factory-method: a class with a `create*`, `make*` or `build*` member whose declared return type is a base with two variants is a creator; the registry or branch behind it is not read. Free functions with a declared return type count too (part 7).
6. **Measurement.** `corpus/patterns/{python,typescript}` are synthetic projects with `expected.toml`; `tools/measure_patterns.py` prints precision and recall per pattern. They guard against regressions. They cannot set `measured = true`: the bar of 2026-12-02 asks for real projects, so places stay `probable` (and "experimental") until issue #1131 is measured on public projects.
7. **Repository, JavaScript and factory functions** (the product owner chose to do them in the same package):
   - `repository` is the 17th lesson (`patterns/repository.toml`, texts de and en). The rule is the shape `family` with the name hints `*Repository`, `*Repo`, `*Store`, `*Dao` and `hint_required`: a base with variants and a holder is too common without the name.
   - The JavaScript pack says `[patterns] judged = true`. JavaScript has no type annotations, so a holder or a return type cannot be seen: only the shapes that inheritance, overrides and static members show are found (template method, factory method, abstract factory, iterator, singleton, builder). The manual says so.
   - A free function that declares a return type is a candidate factory: the facts give it as a type of the kind function with itself as its only member, and the `producer` shape treats it like a creator class (`create_store` returning a protocol with two implementers).
8. **Set back to not measured.** The rules of decorator and factory method were measured on gson with the old rules (2026-12-02). They changed, so both are `measured = false` again until a new measurement.

## Measurement (synthetic corpora, 2026-12-11)

| Pattern | Before (precision / recall) | After |
|---|---|---|
| strategy, Python | 0 % / 0 % (8 wrong places, protocol missed) | 100 % / 100 % |
| strategy, TypeScript | 22 % / 100 % (18 wrong places) | 100 % / 100 % |
| factory method, both | 0 % recall | 100 % / 100 % |
| observer, TypeScript | 100 % / 100 % | 100 % / 100 % |
| decorator, both | (no positive case before) | 100 % / 100 % |
| repository, both | not a lesson before | 100 % / 100 % |
| template method, JavaScript | not judged | 100 % / 100 % |

The numbers show that the known wrong classes are gone and the known right ones are found; they say nothing about other code, which is why the places stay experimental.

## Consequences

- Fewer places, fewer wrong ones. A strategy through setter injection is not found (the base is neither a field nor a constructor parameter); that is the price of ignoring the return and parameter uses.
- A structural match can hit a class that merely has the same method names. The rule needs at least a holder and two variants, and the place stays `probable`.
- New rule keys (`needs_override`, `plain_class_needs_hint`, `also`) and the shape `producer`; the pack key `[patterns] structural`.

## Amendment (2026-12-13): a named base needs no holder, an adapter needs no interface

A hand test on a small invented project found the state, command and adapter patterns missing although each was written in the usual way. Three causes, all in the rules of this ADR and ADR 0152:

1. **State and command asked for a holder with a telling member.** A state is often kept by a type whose members are named after the domain (`Pay`, `Ship`), and a command is run by code that keeps no `Command` at all. New demand `named_base` (rules state and command): a base whose type name matches a type hint, with at least two variants that override a method of it, is a place; holders that keep the base are listed when there are any, and they need no hinted member. A base without the name still needs a holder with a hinted member, and the rules keep `hint_required`, so a structure without the name claims nothing.
2. **The adapter needed an interface of the project.** The rule listed a `*Adapter` type only as a variant of a base. A class named `*Adapter` that keeps a foreign type and implements no type of the project (the usual object adapter over a legacy class) is now a place of its own, in the role wrapper, alone in its group. A type with a base keeps the old behaviour.
3. Places stay `probable` and experimental (`measured = false`).

Not changed: a C# property of the base type is not yet `kept`, so a holder that keeps its state in a property is not listed, only the base and its variants.

## Amendment (2026-12-16): strategy, state, repository and singleton in Rust, Python, Java and Kotlin

A hand test on the demo project "Nordhafen Lager" (stage 2: Rust, Python, Java, Kotlin) built in six places that the page did not find (issue 1847). Causes and changes:

1. **Strategy without a holder.** `RoutingStrategy` (Rust) and `RoundingPolicy` (Python) are chosen by a factory function or by the caller and kept by no type. The rule strategy gets the demand `named_base` like state and command: a base with a type hint (`*Strategy`, `*Policy`) and two variants that override a method of it is a place without a holder. A base without the name still needs a holder that keeps it.
2. **State as a sealed hierarchy.** `sealed class OrderStatus` (Kotlin) has variants that carry data and no method to override. The rule state drops the demand `override` and gets the hint `*Status`; `named_base` and `hint_required` stay, so only a base with the name and two variants is a place, and a holder that keeps the base is listed when there is one.
3. **Repository over an import.** The Java pack captured only the last name of an import (`InvoiceRepository`), but the resolver reads an import as a qualified name. No import resolved, so `class JdbcInvoiceRepository implements InvoiceRepository` from another package was `probable` and the rules (which read certain references only) never saw it. The packs of Java and Kotlin now capture the whole qualified name, and a type that a file imports by its qualified name is reached by its bare name. The pattern rules did not change for this.
4. **Singleton without a hidden constructor.** A Python class cannot hide its constructor, and a Kotlin `object` has none to hide. The rule singleton also accepts (a) a static accessor next to a field or constant that keeps the instance (name hint `*instance`), and (b) a static type with a type hint (`*Registry`, `*Singleton`). For that the packs mark the Python `@classmethod` and the Kotlin `object` as static (`static_keywords`), and the facts of a type get `is_static`.

Places stay `probable` and experimental (`measured = false`); the bar of 2026-12-02 (10 places, 2 projects, 90 %) is unchanged and not met by this change.

Consequences: a Kotlin `object` and a Python class method are static now, which the explorer shows as such. The resolver reads more Java and Kotlin references as certain; the first scan after the update is a full scan of such projects (the pack changed).
