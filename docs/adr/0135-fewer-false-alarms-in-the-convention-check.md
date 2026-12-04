# 0135 – Fewer false alarms of the convention check for texts and plain constructors

Status: accepted (product owner, 2026-11-30). Labelled `blueprint-change`: it widens the exceptions of R-06 (ADR 0058) and R-02 for the check of foreign projects. Follow-up of ADR 0058, ADR 0070 and ADR 0134.

## Context

Run on a Python and TypeScript project (a Home Assistant integration), `codeskimr check` reported mostly findings that nobody would fix:

- `CHK-101` for the text of an exception (`raise ValueError("...")`, `throw new Error("...")`, the message of `super().__init__("...")`), for log and warning texts, and for the empty string.
- `CHK-102` at constructors that only store their parameters (`self.store = store`), because all of them look alike at 100 %: that is wiring, not duplicated logic.
- `CHK-106` at the same constructors when a service takes many dependencies.

A rule that is wrong in the majority of its findings is switched off by the project (ADR 0134), and then it finds nothing. Fewer false alarms keep the rules on. Recall must not suffer: real literals and real copies are still reported.

## Decision

1. **Texts that only describe are no literals** for the packs of Python, TypeScript, TSX and JavaScript (`metrics.scm`, `@literal_exempt`):
   - the floats `0.0` and `1.0` in Python (like the integers 0 and 1);
   - the empty string (`""`, `''`, and the empty template string);
   - a string given directly to the exception that is raised (`raise E("...")`, `throw new E("...")`);
   - a string given directly to the parent constructor (`super().__init__("...")`, `super("...")`);
   - a string given directly to a logging or warning call: Python `debug`, `info`, `warning`, `warn`, `error`, `exception`, `critical`, `log` on any object (the first argument only), TypeScript and JavaScript `console.debug|info|log|warn|error|trace` (the first argument only).
   A message may be interpolated (`f"bad {value}"`, `` `bad ${value}` ``): it is still only a message. A text put together with an operator (`"bad " + name`), a returned or compared string, a string nested inside an interpolation and every number stay literals. The packs of other languages are not changed.
2. **A plain constructor** is a constructor whose every statement only stores a parameter in a field (`self.x = y`, `this.x = y`, also `= a.b`, and `= y or Default()` / `y ?? new Default()`), calls the parent constructor, documents (a docstring, `pass`) or is a comment; a constructor of TypeScript with parameter properties has an empty body. The pack tells it with the captures `@step` (every statement of a constructor body) and `@step_plain` (the plain ones); the body is plain if both counts are equal. A pack without `@step` says nothing (`plain_body` is `None`), so Rust, C#, Java and the others are unchanged. A branch, a loop or any other call makes the body not plain.
3. **For a plain constructor**, and only for it: `CHK-102` is not reported without a marker (ADR 0070 asks one for a mapping function with cognitive complexity 0; a plain constructor is that by definition and has no mapping to explain), and `CHK-106` is not reported, because a list of dependencies is not a reason for a parameter object. `CHK-104` (length) and `CHK-105` stay.
4. **No new setting.** The changes are in the packs and the use case; `conventions.disabled_rules` (ADR 0134) stays the switch of a project. The exceptions are listed in `docs/conventions.md`.
5. **Not changed:** the limits and R-06 for CodeSkimr's own Rust code (clippy and Dylint in CI), and `BLUEPRINT.md` itself: the text of R-06 says what production code must not contain, and ADR 0058 already defines the exceptions of the check per pack.

## Not done (follow-ups)

Kept out on purpose so that real magic numbers stay visible: literals in templates or f-strings (only describing texts and, since the addendum of 2026-11-30, templates of substitutions alone are exempt), a list of calls whose first argument is exempt (`ensure*`), an own parameter limit for `__init__`, an exception for composition roots, and test patterns in the project file. Each needs its own setting and is a candidate for a later ADR.

## Consequences

- On this repository `codeskimr check .` drops from 345 to 210 `CHK-101` findings (the web code; empty strings, `new Error` texts and `console` calls); `CHK-102`, `CHK-104`, `CHK-105` and `CHK-106` are unchanged, since the repository has no plain constructors in Python or TypeScript.
- `BodyCounts` gets the field `plain_body` (`Option<bool>`); the pack manifest of `docs/language-packs.md` names the two captures.
- A pack can opt in by writing the two captures; nothing else has to change.
- New codes: none.

## Addendum 2026-11-30: template of substitutions alone

In TypeScript, TSX and JavaScript a template string that holds only substitutions (`` `${a}${b}` ``, no text between them) is no literal: it carries no value of its own, it only joins values. A template with any text (`` `id-${a}` ``) and a substitution with nested braces stay literals. The rule lives in the `metrics.scm` of the TypeScript pack, which the TSX and JavaScript packs take over (`[queries] from = "typescript"`). The same holds for Python (#1015): an f-string of substitutions alone (`f"{a}{b}"`, also `rf`) is no literal, an f-string with text (`f"{a}-x"`) or with a string inside a substitution stays one.

## Addendum (2026-12-01): C# and Java

Run on a C# project, the check showed the same kinds of false alarms, and the numbers 0 and 1 with a type suffix:

- **Numbers with a suffix** (already merged with #995, listed here for completeness). The exception for 0 and 1 of ADR 0058 holds for the same numbers with a type suffix and as a float: C# `0m`, `1m`, `0.0`, `1.0f`, `0L`, `1u`; Java `0.0`, `1.0f`, `0d` (and `0L`, `1L` as before). `2m` or `2.5` stay literals. Python (`0.0`, `1.0`, decision 1) and TypeScript (no suffixes) needed nothing.
- **Plain constructors in C#.** The C# pack opts in with `@step` and `@step_plain` (decision 2): a body is plain if every statement stores a parameter in a field (`x = y`, `this.x = y`, `= a.b`, `= y ?? new T()` with no arguments, `= y ?? throw ...`) or checks one (`...ThrowIf...(y)`, such as `ArgumentNullException.ThrowIfNull`). Only names and member accesses of names count: `x = Compute().Result`, `new T(Heavy())` and `ThrowIfNull(y.Trim())` are normal statements. The call of the parent or own constructor stands in the initializer, not in the body, so the many exception classes with an empty body and `: base(message)` are plain. An expression-bodied constructor is never plain. Java stays unchanged.
- Everything else of decisions 3 to 5 holds; there is no new setting.

## Addendum (2026-12-04): the empty string in every pack, siehe #970

Anton decided on the card for #970: the empty string is no literal, and a template of substitutions alone is none either. Python, TypeScript, TSX and JavaScript had both since this ADR and the addendum of 2026-11-30. What was missing: Java, C#, C and C++ still counted `""`. Their packs now exempt it as well (Java `""`, C# `""` and `@""`, C and C++ `""`); an interpolated C# string (`$""`) and a C++ raw string stay literals. No new setting. Not done on purpose: other fixed texts of a template (`-`, `%`, a space) still count, as ADR 0149 decided; the fixtures `literals.*` in the packs show the cases.

## Addendum (2026-12-04, second decision): no letter, no literal, siehe #1380

Anton decided on a second card: a template whose fixed text has no letter is no literal. This replaces the sentence "other fixed texts of a template still count" of the addendum above. Python f-strings and TypeScript, TSX and JavaScript templates now stay exempt when their fixed parts consist only of characters that are no letters (space, `-`, `%`, `:`, digits and the like); a letter anywhere in the fixed part keeps it a literal. Text in a substitution still counts on its own. This matches the rule for tagged `html` templates of ADR 0149. The fixtures `literals.py` and `literals.ts` cover the cases.
