# 0137 – Blank the annotation of a function type before parsing Kotlin

Status: accepted (decision of Anton of 2026-11-30, card answered with "Annehmen")

## Context

Kotlin writes an annotated function type as `content: @Composable () -> Unit`, which is common in Jetpack Compose code. The Kotlin grammar (`tree-sitter-kotlin-sg`) reads `@Composable ()` as an annotation with arguments and fails at the arrow (`PRS-103`, "unexpected `->`"). Symbols and usages after the error can be missing, which also weakens the layer rules.

## Options

1. Wait for a grammar that knows the syntax.
2. Fork or patch the grammar: a new dependency source for one construct.
3. Prepare the source before parsing, as ADR 0094 does for C#: the annotation name in front of a function type becomes spaces of the same width.

## Decision

Option 3, for the Kotlin pack only, switched on by `blank = { function_type_annotation = true }` in `language.toml` (default `false`).

**The setting.** Both source preparations live in one table, `blank`, of `language.toml`, because four separate booleans in the manifest are refused by the lint `struct_excessive_bools`. The key `blank_null_conditional_assignment` of ADR 0094 is now `blank = { null_conditional_assignment = true }`; the behaviour of ADR 0094 is unchanged.

- **What is changed.** `@Name` (or `@a.b.Name`) followed by at least one space, a balanced parameter list and `->`. Without the space (`@Name(1)`) the parentheses are arguments of a real annotation and stay.
- **Width.** One space per character of `@Name` (ASCII only), so no offset, line or column moves. The type itself and its parameters stay; only the annotation is lost for the parser, which is no symbol.
- **What reaches stored values.** Symbols, signatures and doc comments are read from the prepared text. The signature of a function with such a parameter shows the type without its annotation (`fun provide(content: () -> Unit)`); the same happens to a string or a comment that holds text of this shape (it shows spaces for `@Name`). The annotation is no symbol and no reference, so nothing else is lost. A symbol with such a signature has a different content hash than before.
- **Not applied.** Annotations on declarations, annotations with arguments and any other `@` stay as they are.

## Consequences

- Files with annotated function types keep their symbols and usages after the next scan of the changed file or a full scan.
- Other grammar gaps still end in `PRS-103`; the file list is shown by `codeskimr syntax-errors`.
- A grammar that knows the syntax makes the key unnecessary.

- Follow-up: signature, doc comment and literal text are to be read from the original text with the same offsets (issue #1001).
