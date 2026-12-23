# 0277 – Level 2 tells a library symbol by its namespace, reads members of trait implementations and knows members of unnamed types

Status: accepted on 2026-12-23 by the coordinator session, with the product owner's standing approval of 2026-11-15 (CLAUDE.md rule 7) for blueprint changes, on the product owner's request to find the cause of about 10,000 places that level 2 leaves ambiguous in the CodeSkimr project itself. Label `blueprint-change`: it refines ADR 0182 and its addendum of 2026-12-13.

## Context

Run on CodeSkimr itself, level 2 checked Rust and TypeScript (`checked`), and still about 10,500 places stayed `probable` (RES-301), 1,580 of them in Rust and 8,400 in TypeScript. Reading the index at those places showed four causes:

1. **Library symbols behind a namespace.** `std::process::id()`, `toml::from_str`, `Value::String(..)` are named by rust-analyzer as symbols of a library (`std process/id().`). ADR 0182 removes the level 1 guess there, except if the guess is a project symbol with the same last name and the same holder name; and "a namespace in front says nothing" (the addendum, written for C# namespaces of another project). In Rust every function and type of a library sits behind a module (`process/`, `value/`) or at the crate root, so any project symbol named `id`, `Value`, `write` or `read` kept its guess. This made up more than half of the places.
2. **Associated types of trait implementations** (`type Input = ();` in `impl Command for Echo`). The index names them `impl#[Echo][Command]Input#`. Level 1 has no symbol for them, so the import counted them as unmapped and left the guesses at the type.
3. **Methods that a macro wrote** (`forward!` in the storage adapter). The call `store.project(..)` names `impl#[SqliteStore][ProjectRepository]project()`, for which level 1 has no symbol either, so the import dropped it as unmapped and the guesses of level 1 stayed. The trait method `ProjectRepository::project` is the only possible target.
4. **Members of types without a name (TypeScript).** scip-typescript names the property of the type written in a parameter (`(props: { onClose: () => void })`) `Legend().(props)typeLiteral3:onClose.`, and a property of an object literal `running0:`. Level 1 has no symbol for them, so the import counted them as unmapped or ignored them and left the guesses at `props.onClose`, which point at every project property of that name. 93 % of the open places in TypeScript were of this kind.

## Decision

1. **A namespace tells a library from a project symbol.** The exception of ADR 0182 keeps a guess when the library symbol's namespaces (`process/`, not `crate`, `self` or `super`) are not given at all, or when one of them is a segment (case ignored) of the path that holds the project symbol. A project symbol that lies in none of the namespaces of the library symbol is not the same symbol, and its guess is removed. A symbol without any namespace keeps the guess as before; so does a project symbol in a namespace of the same name (the C# case of the addendum).
2. **Associated types of trait implementations** are read like their methods: `impl#[Type][Trait]Name#` stands for the type `Name` of the one trait of the project that fits the path.
3. **A member of a trait implementation that no project symbol stands for** (a macro wrote it) counts as a use of the member of the trait: the use is verified, and the guesses at the place are answered.
4. **Members of unnamed types.** A symbol of `scip-typescript` with a meta descriptor (`typeLiteral3:`, `name0:`) in its path names a member of a type or an object without a name. No project symbol stands for it, and it is no other symbol of the project either: the guesses at that place are removed, like those at a local symbol (ADR 0182). Where a project symbol is mapped to it, the mapping wins as before.
5. **The text of the dialog** "Ambiguous places" no longer says that level 2 "did not check" the places. It says that level 2 did not narrow them down, because the language was not checked or the indexer names no target in the project at that place.

## Consequences

- Completeness comes first: a guess is removed only if the index names a library symbol at that very place **and** none of the library's namespaces is part of the guess's path. A real use in the project does not disappear because of that rule. Tests: `a_namespace_that_the_project_symbol_lacks_tells_a_library_from_a_project_symbol`, `a_namespace_that_the_project_symbol_holds_keeps_the_guess`, `a_symbol_without_a_namespace_to_compare_keeps_the_guess`.
- Measured on CodeSkimr itself (Linux, level 2 for Rust and TypeScript): about 10,500 open places before, about 4,000 after (Rust 1,576 to 479, TypeScript 8,400 to 1,900); what remains is mostly JavaScript and Python without a level 2 indexer, properties of library types that the indexer names but level 1 keeps (`KeyboardEvent#key`), and file-level constants.
- Places that rust-analyzer names behind the crate root without a namespace (`gix_object::Kind`) and gaps of other languages are not covered; they stay as before.
- Release notes: after the first full scan the number of ambiguous places drops sharply for Rust and TypeScript projects; that is the fix, not a loss.
- No new dependency, no change of the stored schema, no new setting.
