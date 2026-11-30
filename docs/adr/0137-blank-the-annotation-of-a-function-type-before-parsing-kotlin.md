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
- **What reaches stored values.** The parser reads the prepared text; signatures, doc comments, the text of literals (a constant keeps its whole declaration), the texts of the syntax problems (`codeskimr syntax-errors`) and the tokens of the content hash are cut from the original text with the same offsets. The signature of a function with such a parameter keeps its annotation (`fun provide(content: @Composable () -> Unit)`), and a string or a comment that holds text of this shape keeps it. A change of only the annotation therefore shows in the signature. The content hash stays blind to the annotation, which is no leaf of the tree. The same holds for the `?` that ADR 0094 blanks in C# (issue #1001, 2026-11-30; until then the stored text lacked the annotation).
- **Not applied.** Annotations on declarations, annotations with arguments and any other `@` stay as they are.

## Consequences

- Files with annotated function types keep their symbols and usages after the next scan of the changed file or a full scan.
- Other grammar gaps still end in `PRS-103`; the file list is shown by `codeskimr syntax-errors`.
- A grammar that knows the syntax makes the key unnecessary.

