# 0149 – More describing texts are no literals (templates, translation keys, field names)

Status: accepted (product owner, 2026-12-01, decision card "Alle drei annehmen"). Labelled `blueprint-change`: it widens the exceptions of R-06 (ADR 0058) for the check of foreign projects. Follow-up of ADR 0135, which left templates and `ensure*` out on purpose ("Not done").

## Context

Runs of rc.9 on foreign Python and TypeScript projects show which texts and numbers `CHK-101` still reports although nobody would turn them into constants. In order of how many findings they cause:

- the texts and numbers inside tagged `html` and `svg` templates (the largest class by far);
- translation keys passed to a translation call (`text("key")`, `translate("key")`);
- field names passed to calls such as `ensure_*("name")` in Python;
- string keys of dict and object literals;
- the string in a type test (`typeof x === "string"`) and the type name in `cast("T", x)`.

A hand check of the templates of one project found as fixed visible text only punctuation, symbols and an example block. So most template texts are not magic values; but a blanket exemption of templates would also hide real numbers (sizes, limits) and real sentences. That is why ADR 0135 kept them back.

## Decision (proposal)

1. **Templates are not exempt as a whole.** In a tagged template (`html`, `svg`) these parts are no literals: text between tags that holds no letter (punctuation, symbols, spaces), attribute values that name markup (`class`, `id`, `role`, `aria-*`, `data-*`, `viewBox`, `d`), and the number 0. Still literals: text with letters, and numbers other than 0 and 1 in an attribute (`width="320"`). One query per pack (`metrics.scm`), no setting.
2. **Calls with a describing first argument.** A new list `conventions.exempt_calls` (project file; the dialog "Parameter" edits numbers only, so the list is not editable in the UI until that dialog can edit lists) names calls whose first string argument is no literal. An entry is the name of the called function or method, the last part of a qualified call: `t` matches `t(...)` and `i18n.t(...)`, a trailing `*` matches a prefix (`ensure*` matches `ensure_x` and `self.ensure_x`); no regular expression. Only the **first positional** string argument is exempt; keyword arguments and further arguments still count. The default is short and visible in `config/default.toml` (translation calls and `ensure*`); a project extends it. This replaces a guess by name with a decision of the project.
3. **Without any setting:** string keys of a dict or object literal are no literals (the value stays one); the string in `typeof x === "..."` and the type name in `cast("T", x)` / `typing.cast` are no literals.
4. **Not exempt, as before:** union values, ARIA values outside templates, DOM and event names (`addEventListener("click", ...)`). They need a decision of their own.
5. The limits for CodeSkimr's own Rust code and `BLUEPRINT.md` stay as they are.

## Consequences

- Most of the remaining `CHK-101` rows of the observed projects disappear; real magic numbers and sentences stay visible.
- The numbers of `CHK-101` in `.codeskimr-conventions-baseline.toml` (ADR 0142) shrink; `codeskimr check --update-baseline` writes the file again without the paid debts.
- `conventions.exempt_calls` is a new setting. It needs the decision of the product owner: a default list can also hide a real literal that happens to be the first argument of such a call.
- This ADR changes no code. After acceptance the work splits into three packages (pack queries for templates, the list, the setting-free exceptions) with synthetic golden samples (ADR 0017: nothing of a private project enters this repository).
- New codes: none.
