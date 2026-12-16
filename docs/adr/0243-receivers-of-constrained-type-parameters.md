# 0243 – A receiver of a constrained type parameter counts through its constraint

Status: accepted on 2026-12-16 by the product owner (issue #1805, split off from #74; the product owner chose "split" on 2026-12-15). No blueprint rule changes: it adds two captures to the pack query vocabulary (`docs/language-packs.md`) and one rule to the adapter that builds the receiver.

## Context

A call `item.Area()` on `T item` where `T` is constrained (`where T : IShape`, `<T extends Shape>`, `T: Shape`, `T extends Shape`) has the declared type `T`. No symbol of the project is called `T`, so the resolver reads an outside type and finds nothing: the use of `IShape.Area` is lost, and `find_usages` and the impact analysis miss it (a recall error, worse than the guess of the last resort).

What the tree knows: the constraint is written in the same file, in the declaration that introduces `T`.

## Options

1. **Leave it** and rely on level 2.
2. **The resolver learns the constraints.** A new field on the symbol (the constraints of its type parameters), a migration, the lookup in the resolver. It would also serve other uses of `T`, but it needs a schema change for one language-independent rule that the file already answers.
3. **The adapter substitutes the constraint** (chosen). The pack marks the parameter and the bound; the adapter keeps them per scope, as it does for locals, and when the declared type of a receiver is a type parameter it reports the bound as the type. No schema change, no change of the resolver.

## Decision (option 3)

1. **Pack side.** `references.scm` may capture `@type_param` (the name of the parameter) and `@type_bound` (the type that bounds it) in one pattern, once per bound: C# `where T : IFoo` (also `IFoo<X>`, `a.IFoo`), Java `<T extends Foo & Bar>`, Rust `T: Foo` and `where T: Foo`, TypeScript `T extends Foo`. The scope is the innermost `@scope` node around the parameter (method, function, class, interface; for Rust the `impl` and `trait` item, which are scopes from now on).
2. **Adapter rule.** When a receiver is a declared name whose declared type is `T`, and the innermost scope that declares a parameter `T` around the declaration of the name holds exactly one bound, the receiver is `Typed(bound)`. With several different bounds, or a bound that is no single type name (TypeScript union and intersection), the receiver is `Unknown` (the last resort keeps every candidate, ADR 0033). A parameter without a bound, or a name that is no parameter, behaves as before.
3. **Never more certain than before.** The resolver treats `Typed(bound)` as it treats a declared type: members of an interface or trait stay `probable` (the implementation is unknown) and a dispatch adds the members of the subtypes.
4. **Not read.** Rust `impl Trait` in the parameter list, `dyn Trait`, bounds on associated types, and the type parameters of a class whose constraint is written in another file (a partial class).
5. **Measured, not assumed.** `tools/accuracy/measure.py java` on the same symbols before and after; the numbers go into `docs/accuracy.md`.

## Consequences

- Fewer lost uses of the members of an interface or a trait that a generic method calls; no new column, no forced rescan beyond the usual change of the pack rules (the next scan is a full scan, as for any change of a `references.scm`).
- Risk: a wrong constraint for a shadowed name (a method parameter `T` that hides the `T` of its class) is avoided by the innermost scope; the bound of a partial class declared in another file is not read and leaves the receiver as before.
