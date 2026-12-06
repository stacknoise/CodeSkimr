# 0191 – A call is told apart from overloads by the number of its arguments

Status: proposed (issue #74; waits for the decision of the product owner). Label `blueprint-change`: it adds a field to the names kept as written (`PendingReference`, `docs/references.md`) and one rule to level 1 resolution.

## Context

Level 1 does not tell overloads apart. A call `Add(1, 2)` of a method that exists as `Add(int)`, `Add(int, int)` and `Add(int, int, int)` reaches all three, so every use is `probable` (RES-301) and shown as a guess; `find_unused` and the impact analysis count the wrong overloads as used. The measurement of C# (`docs/accuracy.md`) names overloads as one of the classes of wrong hits, and issue #74 asks for it (the other parts of #74, the kind `test` and RES-301, are done).

What is known at a call site without types: the number of arguments. What is known at the declaration: the parameter list in the signature (`signature_parameters`, the same list that tells overloads apart across snapshots, ADR 0068).

## Options

1. **Leave it.** No change; overloads stay `probable`.
2. **Filter by the number of arguments, only where it is certain** (proposed). A candidate method or constructor is dropped from a call only if the call cannot be accepted by its parameter list. Everything unclear stays a candidate.
3. **Types of the arguments.** Needs the types of expressions, which level 1 does not have (ADR 0033: that is what level 2 is for).

## Decision (option 2)

1. **The fact.** The pack reports the number of arguments of a call (`@arguments`: the node that holds them; its named children are counted; a spread or a named argument is counted as one). A call without parentheses (a property read) has none. `PendingReference` gets `arguments: Option<u16>`; `None` means "not known" and filters nothing. The names kept for the next incremental scan store it (one nullable column, migration with the usual step).
2. **The rule.** For a call (`ReferenceKind::Call`) with `Some(n)`, a candidate of the kinds method, function or constructor is dropped if its signature has a parameter list and: `n` is more than the number of its parameters and none of them is variadic (`params`, `...`, `*args`, `**kwargs`, `Rest`), or `n` is less than the number of its parameters without default (`= value`, `?`, `Option`-like markers of the pack, `default`). A signature without a parameter list, or a parameter that the reader of `signature_parameters` cannot judge, keeps the candidate. If the rule would drop all candidates, none is dropped (the call may reach something it cannot see, as an extension method does).
3. **Where it counts.** After the candidates are found and before their confidence is judged, so that one remaining candidate is `certain` where it was `probable`. The overloads that remain are still `probable` and each keeps the call.
4. **Languages.** First C#, Java and Kotlin (overloads by arity are common); TypeScript, Python and Rust have few overloads, so their packs do not report the count for now (`None`). The pack decides by the capture; no code of the resolver names a language.
5. **Measured, not assumed.** The change is judged with `tools/accuracy/measure.py` on the same symbols before and after (C#, Java): recall must not fall, precision must rise. If recall falls, the rule is wrong and is changed here, by a new ADR.

## Consequences

- Fewer wrong uses of overloads, fewer `probable`, a better `find_unused` for overloaded methods.
- A new column in the table of the names as written: the next incremental scan after the update is a full one (the naming-rules record already forces that for a pack change).
- Extension methods, `using static` and chains (the rest of #74) are not part of this ADR.
- Risk: a parameter list the reader cannot parse is kept, so it can only lose precision, not recall. Optional parameters and `params` are handled by the rule above; a missed variadic marker of a pack would drop a right candidate, which is why the first measurement is a condition of the merge of the implementation.
