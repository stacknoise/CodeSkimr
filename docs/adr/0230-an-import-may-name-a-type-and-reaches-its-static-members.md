# 0230 – An import may name a type and reaches its static members

Status: accepted (issue #74; the product owner chose "yes, for all languages" on a decision card on 2026-12-15). Label `blueprint-change`: it changes what an import reference can point to (`docs/references.md`) and adds one rule to level 1 resolution.

## Context

`using static Demo.Calc.Math;` in C# lets a file call `Twice(3)` for `Math.Twice`. Level 1 let an import point to a namespace or module only. The import of a type found nothing, so the file learned nothing from it and the bare call stayed the last resort (`probable` among every `Twice` of the project). `docs/references.md` listed `using static` as a known limit (the rest of #74, ADR 0191).

## Options

1. **Leave it.**
2. **Only C# `using static`.** The pack would mark the import specially; every other language unchanged.
3. **Imports may name types in every language** (chosen). The kinds an import can reach are namespaces, modules and types. Whatever a pack captures as an import and writes as a qualified name that is a type now resolves to that type.

## Decision (option 3)

1. **What an import reaches.** An import occurrence is resolved by the exact qualified name and may now point to a namespace, a module or a type (class, interface, trait, record, struct, enum, union, type alias). The confidence stays `certain`; the reference kind is `import`.
2. **What the file learns.** The qualified name of the target is added to the imports of the file, as before for a namespace.
3. **The rule.** A name without receiver is found in the enclosing scopes first and then in the imports of the file: the members of an imported namespace or module as before, and of an imported **type** only its **static** members (`symbol.is_static`). Instance members of an imported type are never reached by the bare name. If nothing is found, the name alone is the last resort as before.
4. **Languages.** No code of the resolver names a language. Whether an import is written as a qualified name that reaches a type depends on what the pack captures: C# `using static A.B` does; the other packs capture the last segment or the module (`import a.B` in Java captures `B`, TypeScript the imported name), which no qualified name matches, so their results do not change. A pack that wants the effect captures the qualified name of the type.

## Consequences

- `using static` gives a bare call a certain target; before, it was `probable` among all homonyms.
- A new kind of import edge appears where a pack captures the qualified name of a type (C# `using static`): from the file to the type, which is right for the dependency view.
- Risk: a static member of an imported type that is not reached through the import in a language where the bare name means something else. The static filter and the order (scopes first) keep this small; a wrong hit would be `certain`, which is why the rule needs the type in the imports and the member to be static.

## Measurement (2026-12-15)

The sample `languages/csharp/tests/using_static.cs` has two classes with a static `Twice`; the call reaches only the imported one, `certain` (before: both, `probable`). All golden files of all packs and the resolver tests are unchanged (`cargo test -p codeskimr_application -p codeskimr_parsing`), so no other pack or sample shows a different result. A run on the public corpora (`tools/accuracy/measure.py`) was not made; the changed behaviour needs a qualified type name in an import, which the corpora of the other languages do not write.
