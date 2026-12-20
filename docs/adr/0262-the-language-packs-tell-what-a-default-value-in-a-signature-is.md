# 0262 – The language packs tell what a default value in a signature is

Status: accepted (decision of Anton of 2026-12-20, card of issue #1941, option "Sprachpakete regeln lassen"; the label `blueprint-change` applies because the pack format gets a new table). Follow-up of ADR 0259.

## Context

The overview of a module for the AI explanation (ADR 0259) shows the signature of each child without its values. `plain_signature` in `codeskimr_screens::explain_overview` takes the values away with one rule for all languages: a value starts at `=` or at a number after `:` and ends at the next comma or closing bracket. The review of #1940 found leftovers that no general rule can settle:

- A Ruby keyword parameter with a constant as default (`b: FOO`) cannot be told from a Python parameter with a type (`b: int`). The first is a value, the second is not.
- Go's `x := 4711` leaves `x :` behind; `:=` is an assignment, not a part of any signature.
- The size of a C array (`int a[4711]`) stays; it is a measure, not a value, and stays by design.

What is a default value depends on the language, so the rule belongs to the language pack, as the packs already carry `[arguments]` (ADR 0191), `[visibility]` and `[kinds_by_parent]`.

## Decision

1. **A new optional table `[signature]` in `language.toml`** with two keys; both are read once when the pack is loaded.
   - `colon` says what stands after a `:` in a parameter list: `"number"` (default: a number after the colon is a value and is dropped, anything else is a type and stays; this is today's rule), `"value"` (everything up to the next comma or closing bracket is a default value: Ruby `b: FOO`; a keyword parameter without a value, `b:`, stays as it is) or `"type"` (nothing after the colon is dropped; for a language where a colon never starts a default and a number after it would be an array size or the like; no pack sets it yet, it is the value that a new pack takes instead of the default if the number rule hurts it).
   - `stop_marks` (default none): texts at which the signature ends and the rest is dropped, up to the end of the signature text; brackets and quotes are not looked at after it. Go sets `[":="]`: `x := 4711` becomes `x`. The stop marks are checked before the marks of a default value, so the `=` inside `:=` never starts a default; a test covers Go, which has no `[arguments]` table and so falls back to `=`.
2. **The marks that start a default value are not repeated.** The packs already say them in `[arguments].defaults` (ADR 0191, ` = `). The overview uses these texts, trimmed, and `=` for a pack without `[arguments]`. A pack that needs a mark only for the overview adds it to `defaults`, which also counts it for the argument range; that is the same fact.
3. **A port in `application`.** `SignatureRules` (the three values above) and the port `SignatureLanguages { fn rules(&self, language: &str) -> SignatureRules }` live in `codeskimr_application::ports`; the adapter `PackSignatureLanguages` in `codeskimr_parsing` reads the packs of the language folder once, like `PackPatternLanguages` (ADR 0185). `module_text` gets the port in its `Place`; `Child` carries the language id of its file. An unknown language gets the default rules. `plain_signature` takes the rules as an argument; the heuristic that is left (a quote or a lambda drops the signature as a whole, brackets of a default are skipped, an angle bracket inside a default drops the signature) stays for all languages, since it only drops more.
4. **Errors.** A value of the wrong type, an unknown key, an unknown `colon` text or an empty entry in `stop_marks` is `PRS-301` (invalid pack) with the key named, like every other table; no new code.
5. **The array size stays.** It is a measure of the type and not a value; no key is made for it.
6. **Packs.** Ruby: `colon = "value"`. Go: `stop_marks = [":="]`. Python, Kotlin, Swift, Dart, TypeScript and Rust write a type after the colon, and `"number"` still drops what the heuristic dropped before; C#, Java, PHP and C have no colon in a parameter list. They keep the default table; a test per pack with a signature of its own style (`tests` of the overview) shows that the output is the same as before.
7. **Cache.** The key of the explanation cache (ADR 0190) is the digest of the text that is sent, so it follows the new text by itself: the explanations of Ruby and Go modules whose text changes are made again once.

## Examples

| Language | Signature | Before | After |
| --- | --- | --- | --- |
| Ruby | `def run(a, b: FOO, c:)` | `def run(a, b: FOO, c:)` | `def run(a, b, c:)` |
| Go | `x := 4711` | `x :` | `x` |
| Python | `def run(a, b: int = 5)` | `def run(a, b: int)` | `def run(a, b: int)` |
| C | `int a[4711]` | `int a[4711]` | `int a[4711]` |

## Consequences

- The overview text of a module changes only for Ruby and Go children.
- The pack format has a documented table (`docs/language-packs.md`, written with the implementation); a new language with an unusual default syntax is a pack change, not a change of the screen.
- Tests: the rules per language in the adapter (reading the table, the errors), `plain_signature` with the rules of Ruby, Go and the default, and a test that the overview of a module of each other pack does not change.
- Decision of the product owner: the card of issue #1941 (2026-12-20), option "Sprachpakete regeln lassen"; the card is answered in the issue thread of the project and is not a file of the repository.
