# 0293 – C# lambda and foreach variables take the element type of their collection

Status: accepted (issue #2233; accepted by the product owner on 2026-12-24; extends ADR 0286, which left this case open; the product owner asked on 2026-12-24 to take it on). Label `blueprint-change`: new captures in the C# pack and a new rule in the scope handling of the parser.

## Context

A member access on the parameter of a lambda (`items.Select(entry => entry.Id)`) or on the variable of `foreach (var entry in items)` stays ambiguous after level 2: the variable has no written type, so level 1 has no receiver type and keeps every member named `Id`.

## Decision

1. **Element type of a declaration.** The C# pack reports `@declared_element` for a parameter, local, field or property whose declared type holds several elements: an array type with a plain element name (`Entry[]`) or one of the well-known collection types with exactly one type argument that is a plain name (`List<Entry>`, `IEnumerable<Entry>`, `HashSet`, `Queue` and the like; the list is in the pack). Another generic type (`Repository<Entry>`, `Task<Entry>`) is no collection and is not read.
2. **Source of a variable.** The pack reports `@element_of`, the name of a collection variable, for the variable of `foreach (var x in items)` and for the implicit parameter of a lambda that is the argument of a call `items.Method(x => ..)`, where `Method` is one of a fixed list of methods that pass the element on (`Select`, `Where`, `Any`, `First`, `ForEach`, and the like; the list is in `languages/csharp/references.scm`).
3. **Resolution.** The parser gives such a variable the element type of the declaration that `items` has at that place, as its declared type. An explicit type or a type from an initialiser wins.
4. **Not read.** Chains (`items.Where(..).Select(x => ..)`), collections of more than one type argument (dictionaries), tuples, results of calls and members as the source, and an element name written with a namespace. These places stay probable as before; a type parameter as element type (`List<T>` in a generic class) stands for an unknown type: the members stay as ambiguous as before, in the resolver for every declared type that the project does not bear and that may be a type parameter of the code around.
5. **Never more certain than before.** Nothing is dropped without a type that excludes it; the confidence rules of ADR 0231 hold. No migration: files scanned before keep their receivers until the next full scan.

## Consequences

- Fewer probable targets for members accessed in lambdas and `foreach` bodies.
- A collection of another element type that happens to share the method name is not confused: the type comes from the declaration, not from the method.
- Not in this step: chained collection calls, dictionaries, and the parameter type for an argument of a call.
