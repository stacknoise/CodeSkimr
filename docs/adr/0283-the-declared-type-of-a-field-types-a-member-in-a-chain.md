# 0283 – The declared type of a field types a member in a chain

Status: accepted (issue #2190; follows ADR 0231 and 0242; the product owner chose "accept" on a decision card on 2026-12-24). Label `blueprint-change`: a field of a pack reports a type in the field that ADR 0231 added for callables.

## Context

ADR 0242 left one case out on purpose: "a field or property in a chain (`a.b.c()`) needs the declared type of a member, which is not a return type". In Rust `self.inner.count` and `row.meta.id` are common. The name at the end (`count`) has the receiver `unknown`, so every field of that name in the project is reported as `probable`, and a field of a standard type (`self.name.len()`) is taken for a project member of that name.

## Decision

1. **A field reports its type like a callable its result.** A pack may capture `@return_type` on the type of a field or property (Rust `field_declaration`, `type:`). The extractor keeps it in the existing symbol field `return_type` for the kinds function, method, constructor, field and property (`RESULT_KINDS`). A type that is no single name (`Vec<Foo>`, a tuple) gives none, as for a callable.
2. **A member in front of a member is a call in the chain.** The pack captures the field in front as `@receiver.call` (Rust: `(field_expression field: …) @receiver.call` in front of a field name). The extractor and the port are unchanged (`Receiver::Call`, `Receiver::Chain`).
3. **Resolver.** Where the chain looks callables up by name (ADR 0231, 0242), it now looks among the kinds method, function, constructor, field and property (`RESULTS`). All candidates must agree on one return type, as before; a field or property that reports no type is left out, so that packs without field types see no change; a type that no symbol of the project bears is a type outside it, whose members are no project symbols (`self.name.len()` leaves `len` alone).
4. **Never more certain than before.** The confidence rules of ADR 0231 hold; a chain only narrows the candidates.
5. **Storage.** No migration: the column `return_type` exists. Rows of fields from older scans have none and read as before; the next scan of a Rust project fills it.
6. **Not in this step.** The head of a chain (`self`, a variable) is not used: `self.inner` is looked up by the name `inner` alone, over the project, as a single call is. Other packs report no field types yet.

## Consequences

- Fewer wrong or `probable` targets for fields and methods behind a field. Measured on the Rust corpus (150 symbols, level 1, without `use` lines): precision 74.9 to 75.9 and 58.2 to 59.3, exact 62.0 to 63.3 and 60.0 to 62.0, recall unchanged (docs/accuracy.md).
- A symbol of a field now carries a `return_type`; the snapshot comparison does not treat it as a change of the symbol (ADR 0231).
