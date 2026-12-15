# 0231 – The pack reports the return type of a callable

Status: accepted (issue #1626; the product owner chose "a new symbol field with an ADR" on a decision card on 2026-12-15). Label `blueprint-change`: it adds a field to the symbol and to the names kept as written (`PendingReference`, `docs/references.md`) and one rule to level 1 resolution.

## Context

Level 1 does not know what a call returns. A call on the result of a call (`c.Flags().HasFlags()`) or on a local that is assigned from a call (`t := template.New("x"); t.Execute(w, data)`, C# `var x = svc.Make(); x.Run()`) has a receiver of unknown type, so the member falls back to the name alone and is at best `probable`, and a method of another type with the same name is counted too. Measured on Go (`docs/accuracy.md`, #1624): 57 of 1,581 references (3.6 %) are wrong for this reason; the same limit is open for C# (#134) and every language with inferred locals. Level 2 closes it where an indexer exists, but level 1 is what a project without one gets.

What is known without types: the return type as written in the declaration (`func (c *Cmd) Flags() *FlagSet`, `public Svc Make()`), and what a call site names (`Make`, the member of a call in a chain).

## Options

1. **Leave it** and rely on level 2.
2. **Only callables of the same file.** No new field; the resolver reads the return type from the file. Small, but a call of another file or package (the common case) stays unknown.
3. **The callable reports its return type** (chosen by the product owner). A new fact on the declaration side, a fact on the call side, and one rule in the resolver. Several packs benefit.

## Decision (option 3)

1. **Declaration side.** A pack may capture `@return_type` in `symbols.scm` on the node that names the type of a function, method or constructor result (Go `result:`, C# `returns:`, Java `type:` of a method). The pack reduces it to one simple type name (`*FlagSet` and `[]FlagSet` give `FlagSet` for a pointer and nothing for a slice; `Task<Foo>`, tuples, `error`, generics and several results give none). A callable without such a name has no return type. The field is `Symbol.return_type: Option<String>` (migration 0056, a nullable column on `symbols`). Rows written before the migration have none until their file is analysed again; no scan is forced.
2. **Call side.** A pack may capture `@receiver.call` in `references.scm` for a receiver that is a call (`f().m()`, `a.f().m()`: the name `f`) and `@local.call` in the pattern of a local declared from a call (`x := f(...)`, `var x = a.f(...)`: the name `f`, only where the declaration names no type itself). The pending name gets a `Receiver::Call { name }`; a local with such an initializer hands it on to the uses of the local, as `Typed` does today.
3. **Resolver rule.** `Receiver::Call { name }` is resolved in the pass after imports and inheritance: the callables named `name` that the call can reach (same candidate search as the call itself, and the argument count of ADR 0191) are looked up; if **all** candidates have the same return type `T` and `T` is a type of the project, the receiver is `Typed(T)`. If the candidates disagree, or one has none, or the type is outside the project, the receiver stays `Unknown` as today. A return type that is a type outside the project gives an outside receiver (nothing of the project is searched), like a declared outside type.
4. **Never more certain than before.** The result of the call is a guess about the candidate set; a member found through `Typed(T)` from a call result is at most `probable` unless its own candidate set has one member (then as for a declared type). It never raises a confidence that the name alone had.
5. **Languages.** Go first (`languages/go`), as measured in #1624. C# (#134) and Java follow as separate packages with their own measurement. Kotlin, TypeScript and the rest stay without a return type until their pack reports one; nothing changes for them.
6. **Level 2 is unchanged.** A symbol of origin `Syntax` keeps its return type; a symbol that level 2 creates has none.
7. **Measured, not assumed.** `tools/accuracy/measure.py` on the same Go symbols before and after: recall must not fall, precision must rise from 96.4 %. The numbers go into `docs/accuracy.md`.

## Consequences

- Fewer wrong uses and fewer `probable` for calls on call results and inferred locals; better `find_unused` and impact analysis.
- One nullable column and one field on `Symbol`; the snapshot comparison does not treat a change of the return type as a change of the symbol (the field is not part of the fingerprint), so no change entries appear after the first scan.
- The limit in `docs/references.md` ("The type of a method result is not known") becomes "known for the packs that report it".
- Risk: a wrong return type (alias, shadowed name, two packages with a callable of the same name) could drop a right candidate. The rule needs all candidates to agree and only narrows the receiver; the measurement is a condition of the merge.
