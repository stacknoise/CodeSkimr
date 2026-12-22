# 0274 – C# types of one name stay apart by their type parameters

Status: proposed (label `blueprint-change`)

## Context

C# allows `Outcome` (a static class) and `Outcome<T>` (a record) in one namespace. Level 1 matches names, so every use of `Outcome` is a place with two candidates and is stored as probable (RES-301). In a small project this alone made 21 places ambiguous. Level 2 does not close the gap: `scip-dotnet` 0.2.16 writes no occurrence for a generic name (`Outcome<int>`, `Outcome.Failure<int>(…)`), and gives the static class and the record the same symbol. Places without an occurrence stay level 1.

The source tells the two types apart: a name written with type arguments (`Outcome<int>`, `typeof(Outcome<>)`) can only be a type with that many type parameters; a bare name (`Outcome.Ok(1)`, `nameof(Outcome)`) can only be a type without type parameters.

## Options

1. Leave it to level 2. Does not help for the generic gap above.
2. Count type parameters in the pack and let the resolver rule out the types whose count differs (decision).
3. Treat `Outcome` and `Outcome<T>` as different qualified names. Changes every qualified name, link and stored baseline; too wide.

## Decision

Option 2.

- The pack has an optional `[generics]` table (`declaration_list`, `declaration_item`, `use_node`, `use_list`, `use_separator`). Only C# fills it.
- A type symbol (class, interface, trait, record, struct, enum, union) stores `type_parameters`: the number of parameters, 0 without a list. Aliases and delegates store none.
- A reference stores `type_arguments`: the number written at the name (0 for a bare name, n for `Name<…>`; an unbound `Pair<,>` counts separators plus one).
- The resolver drops a type candidate whose count is known and differs from the written one. Candidates that are not types, or whose count is unknown, are never dropped. If the rule would drop every candidate, it drops none.
- Migration 0063 adds `symbol_rows.type_parameters` and `pending_references.type_arguments` and extends the view `symbols`.

## Consequences

- Only types are told apart. Methods of one name with different type parameters, receiver lookups (`Receiver::Named/Typed`) and overloads by parameter type (same count of arguments) stay as before.
- Rows written before the migration have no count until their file is analysed again; a full scan fills them.
- Limits: level 1 reports no reference for an attribute name, so a generic attribute (`[Marker<int>]`) is never matched to the type without type parameters (test in `resolve_csharp_generics.rs`); a type alias or a delegate carries no count and is never ruled out; names that reach a type through a receiver are not checked.
- Release notes of the next release candidate: the first scan after the update should be a full scan, so that the counts of all files are written.
- Level 2 results still win where an occurrence exists.
- Measured on a neutral sample: 16 ambiguous places become 2 (the overloads of one method). On the public C# corpus (GuardClauses) nothing changes; on Newtonsoft.Json 23 754 become 23 393.
