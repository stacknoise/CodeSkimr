# 0262 – The language packs tell what a default value in a signature is

Status: accepted (decision of Anton of 2026-12-20, card of issue #1941, option "Sprachpakete regeln lassen"; the label `blueprint-change` applies because the pack format gets a new table). Follow-up of ADR 0259.

## Context

The overview of a module for the AI explanation (ADR 0259) shows the signature of each child without its values. `plain_signature` in `codeskimr_screens::explain_overview` takes the values away with one rule for all languages: a value starts at `=` or at a number after `:` and ends at the next comma or closing bracket. The review of #1940 found leftovers that no general rule can settle:

- A Ruby keyword parameter with a constant as default (`b: FOO`) cannot be told from a Python parameter with a type (`b: int`). The first is a value, the second is not.
- Go's `x := 4711` leaves `x :` behind; `:=` is an assignment, not a part of any signature.
- The size of a C array (`int a[4711]`) stays; it is a measure, not a value, and stays by design.

What is a default value depends on the language, so the rule belongs to the language pack, as the packs already carry `[arguments]` (ADR 0191), `[visibility]` and `[kinds_by_parent]`.

## Decision

1. **A new optional table `[signature]` in `language.toml`.** Keys: `default_marks` (texts that start a default value in a parameter list, default `["="]`), `colon_default` (a value follows `:` in a parameter list as a default, default `false`; `true` for Ruby, where `b: FOO` is a keyword parameter with a default, while the number-after-colon rule of today stays for the languages that have `false`) and `stop_marks` (texts that end the signature, default `[]`; `[":="]` for Go, so that nothing of an assignment is left).
2. **`plain_signature` gets the table.** It takes the `SignatureRules` of the language of the child (from the pack, or the default for a language without the table) instead of the constants of the screen. The heuristic that is left (quotes and lambdas drop the signature as a whole, brackets of a default are skipped) stays for every language, since it only drops more.
3. **`Child` carries the language.** The adapter that builds the children from the index gives the language of the file, and `module_text` looks the rules up in the registry of the packs. A child of an unknown language gets the defaults.
4. **The array size stays.** It is a measure of the type and not a value; no pack key is made for it.
5. **Packs.** Ruby sets `colon_default = true`, Go sets `stop_marks = [":="]`. Python, Kotlin, Swift, Dart, PHP, C#, Java, TypeScript, JavaScript, Rust and the others use the defaults; a pack that needs another mark adds it in its own table later.

## Consequences

- The overview text of a module changes only for Ruby and Go children, so the cache of the explanation (ADR 0190) is renewed for those modules once.
- The pack format has a documented table (`docs/language-packs.md`); an unknown key in `[signature]` is `PRS-301` like in the other tables.
- A new language with an unusual default syntax is a pack change, not a change of the screen.
