# 0308 – A result type that is a type parameter is no return type

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen"; label `blueprint-change`)

## Context

ADR 0231 lets a pack report the return type of a callable (`@return_type`) and lets the resolver type the receiver of `a.make().run()` and of `var x = a.make()` by it. A return type that no symbol of the project bears is an outside type: the members of an outside receiver are no project symbols.

A generic callable breaks this. `V get()` in `class Cell<V>` or `T Read<T>()` has the result type `V` or `T`, which is a type parameter and no type at all. The scan reads it as a type outside the project, so `entry.getValue().deepCopy()` (a library `Map.Entry` next to a project method `V getValue()`) is typed as outside and the right candidate is dropped. C# has the problem today (its golden file holds `"return_type": "T"`); Java needs the fix before its pack can report return types (issue #1806).

## Options

1. Leave the type parameter in and accept the dropped candidates. A recall loss measured at one place in 150 symbols (Java, seed 2).
2. Drop a result type of one letter or all capitals. A guess by spelling; a class `T` or a type `ID` would be wrong.
3. The pack names the node kinds that list type parameters, and a result type that equals one of them (of the callable or of a declaration around it) is no return type (decision).

## Decision

Option 3.

- `language.toml` gets an optional key `type_parameter_lists`: the node kinds that list the type parameters of a declaration (`type_parameters` in Java, `type_parameter_list` in C#). The first named child of each item of such a list is the name of the parameter. No other pack sets it, so nothing changes for them.
- When the pack reduces `@return_type` to a simple name, the name is dropped if it equals a type parameter of the callable or of any declaration around it (a method of a generic class, a nested class of a generic class). The callable then has no return type, as for a tuple or a generic, and a call on its result stays a guess over every candidate, as before ADR 0231.
- Java reports `@return_type` for methods and gets `@receiver.call` for `a.make().run()` and `@declared_call` for `var x = a.make()`. Its typed-local pattern no longer reads `var` as a declared type.
- No migration: the return type of a symbol is read again when its file is analysed, and the first scan after the change is a full scan for projects with such callables.

## Measured

`tools/accuracy/measure.py java`, 150 symbols, `main` packs against the packs of this change with the same binary (the corpus of the repository, gson): seed 1 precision 47.7 → 48.4 %, seed 2 59.0 → 59.7 %, seed 3 66.4 → 66.8 %, seed 4 74.3 → 75.4 %; recall 84.0, 91.2, 93.6 and 89.6 % in both columns; exact 85/89/96/93 → 85/90/96/95 symbols. C# seeds 1 and 2: every figure unchanged.

## Consequences

- Java chains and `var` locals are typed by the result type of a project method; 380 references of the gson scan become certain.
- A new optional pack key (documented in `docs/language-packs.md`); C# and Java set it.
- A result type with a bound (`T extends Foo`) still gives no return type; the constraint is not looked up here (ADR 0243 does it for receivers).
