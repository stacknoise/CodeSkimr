# 0160 – Plain mapping functions need no marker

Status: accepted (product owner, 2026-12-02, decision card of issue #1017: "Wie Konstruktoren (@step_plain)"). Labelled `blueprint-change`: it changes what `CHK-102` reports. Follow-up of ADR 0070 and ADR 0135.

## Context

Run on CodeSkimr's own code (#970), `CHK-102` reports functions that only copy fields of one shape into another, such as `fn read(cols: &Cols) -> Result<Self> { Ok(Self { id: cols.take()?, ... }) }`. They look alike by construction and there is no logic to copy. Today such a function needs the marker `codeskimr: allow CHK-102 <reason>` (ADR 0070), a comment per function. ADR 0135 already excuses *plain constructors* without a marker, through the captures `@step` and `@step_plain` of the language pack. The product owner chose to use the same mechanism for other functions (option A of the card; option B, every function without a branch, would hide real duplicates, and option C kept the markers).

## Decision

1. **What is a plain mapping.** A function that is no constructor, has a body of at least one step, whose every step is plain, and whose cognitive complexity is 0. The pack tells the steps like it does for constructors: `@step` marks every statement of a function body and `@step_plain` the plain ones; the body is plain if the counts are equal. `BodyCounts` gets `steps` (the number of `@step` captures), so a function of a pack that only marks constructors (no steps) is never a mapping.
2. **What is plain, in the Rust pack (the first pack).** The body is one struct expression, alone or wrapped in `Ok(...)` or `Some(...)`; the expression and each field count as steps. A field is plain if its value is a name, `self`, an enum variant or a path, a literal that is a number or a boolean, a field of a name, the call of a method on a name or field (`row.get(0)?`, `owner.name.clone()`) or the call of an associated function (`Self::new(a, b.c)`, `Name::parse(raw)?`) or of a capitalised function (`Some(x)`), where the arguments are only names, fields, numbers, `&` and `*`. A `let` whose value is such an associated function (`let cols = Cols::new(row);`) is a plain step. A field that computes (`a + 1`), a branch, a closure, a call with a call inside, or any other statement makes the function a normal one.
3. **What the checks do.** A plain mapping is left out of `CHK-102` only. `CHK-104`, `CHK-105` (it has 0 anyway), `CHK-106` and `CHK-101` still apply; unlike a constructor, a mapping with many parameters is still reported. The marker `codeskimr: allow CHK-102` stays for what the rule cannot tell (ADR 0070); a function that is a mapping needs none.
4. **Languages.** Rust first; TypeScript, TSX, C#, Python and Java followed (issue #1134), each with its fixture and golden test (a pack without the new patterns is unchanged). The shape in those packs: one returned value (an object literal in TypeScript and TSX, `new T(...)` or `new T { ... }` in C#, `new T(...)` in Java, a call or a dictionary in Python), alone in the body or as the expression body of an arrow function or method; each argument or member is a step and is plain if it is a name, a field chain of up to three names, a fixed value, a subscript with a fixed index (Python) or a method call on a name with names as arguments (names only, in every pack: a text or a number as argument of the call makes the member not plain; a fixed value as a member itself is plain). There is no setting; a project that wants the rule off uses `conventions.disabled_rules`.
5. **Not done.** No analysis across functions: a mapping that only calls other mappings is not detected; the baseline (ADR 0142) holds what the rule cannot tell.

## Consequences

- `BodyCounts.steps` (domain), `Callable.plain_mapping` (application), the patterns at the end of `languages/rust/metrics.scm` and the fixture `languages/rust/tests/mapping.rs`. No new port, no database change (`steps` is not stored).
- On CodeSkimr's own code 7 of the 74 `CHK-102` entries of the baseline are plain mappings and drop out; the rest are registrations, matches and other functions that do more than copy.
- Documented in `docs/conventions.md` and `docs/language-packs.md`.
