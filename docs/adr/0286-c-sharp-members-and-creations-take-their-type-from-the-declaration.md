# 0286 – C# members and creations take their type from the declaration

Status: accepted (issue #2114 area; follows ADR 0231, 0276 and 0283; the product owner asked to resolve what can be resolved of the C# places that stay open after level 2, 2026-12-24; accepted by him on the same day). Label `blueprint-change`: new captures in the C# pack and a change of the type reported by its symbols.

## Context

A member access on a member (`basket.Entry.Id`) and the label of a named argument of a `new(..)` without a type (`new(Name: v)`) stayed ambiguous after level 2: scip-dotnet writes no occurrences for the labels of record constructors, and level 1 did not use the declared types that the code states. ADR 0276 left the second case open on purpose.

## Decision

1. **Declared types.** The C# pack reports `@return_type` for methods, properties, fields and positional record parameters (the extractor and the table are unchanged, ADR 0283).
2. **Chains.** A member access whose receiver is a member access or a call has the receiver `call <name>` (the existing `@receiver.call`, ADR 0231). The resolver looks the member up in the type that the callable reports; where nothing is known the lookup is the one of an unknown receiver, as before.
3. **Target-typed `new`.** The label of a named argument of a `new(..)` without a type has the receiver type of the declared type where the creation stands: the return type of a method whose body is the creation (expression body or `return`), the type of a property with an expression body, or the declared type of a variable or field that it initialises. In a collection expression the element type of an array, or the only type argument of a generic type, counts. The type counts only if it is a plain name or a generic name (its own name for the creation itself).
4. **Not read.** The argument of a call (the parameter type is not looked up), lambda parameters, types written with a namespace, and a creation in a nested statement. Those places stay probable as before.
5. **Never more certain than before.** Nothing is dropped without a type that excludes it; the confidence rules of ADR 0231 hold. No migration: the receivers use the existing labels, files scanned before keep their receivers until the next full scan.

## Consequences

- Fewer probable targets for record properties behind a creation without type and for members behind properties and methods.
- A symbol of a method, property or field now carries a `return_type` (snapshot comparison: no change of the symbol, ADR 0231).
- Not in this step: the type of lambda parameters and `foreach` variables from the element type of a collection, the parameter type for an argument of a call, and fields that markup generates from `x:Name`.
