# 0159 – A limit for constructor parameters and Markdown and SARIF output of `check`

Status: accepted (decision of Anton of 2026-12-02: constructor limit and formats as proposed, SARIF also in the UI). Feedback on 1.1.0-rc.8, points "own limit for constructors", "check --markdown" and "SARIF".

## Context

1. **Constructors.** `CHK-106` counts the parameters of a function against `conventions.max_parameters` (default in `config/default.toml`). A class that gets its collaborators from a dependency injection container has a constructor with many parameters by design; a plain one (ADR 0135) is exempt, but a constructor that also does something is not. A project that wants a looser limit for constructors only has to raise the limit for every function or switch `CHK-106` off.
2. **Output.** `codeskimr check` prints text or one line of JSON (`docs/cli.md`). A pull request comment or a job summary needs readable text with headings; code scanning of GitHub and other tools read SARIF 2.1.0. The screen Conventions already has the button "Copy as Markdown", built in the web (`features/conventions/copy.ts`), and `change --markdown` prints Markdown for a pull request comment. ADR 0092 says that what the UI can do, the console can do.
3. **Excluded folders.** A project can already leave folders and files out of the checks with `conventions.test_folders` and `conventions.test_patterns` (ADR 0150) and out of the whole scan with `scan.excluded_folders`. No code is needed; `docs/conventions.md` states the three ways in one place (part of the package that follows this ADR).

## Options

**Constructor limit**

1. A second key `conventions.max_constructor_parameters`. Without it, constructors use `max_parameters`. Simple, visible in the settings dialog like the other limits.
2. Raise the default for constructors automatically. Rejected: a hidden second number the user cannot see.
3. Leave it to `disabled_rules`. Rejected: switches off the rule for every function.

**Output formats**

1. `--format text|json|markdown|sarif`; `--json` stays as an alias of `--format json` and `--markdown` (as for `change`) as an alias of `--format markdown`.
2. Separate flags `--markdown` and `--sarif` only. Rejected: the flags exclude each other, a combination has no meaning; `change` uses `--markdown` because it has no other formats to choose from.
3. A new command `report`. Rejected: the findings are those of `check`, a second command would repeat its options and exit code.

## Decision

**Constructor limit.** Option 1. `config/default.toml` gets `max_constructor_parameters = 0`, and `0` means "the same as `max_parameters`" (an entry is needed because the dialog "Parameter" lists only keys of `default.toml`, ADR 0118). For this key `0` is allowed (`CFG-101` refuses it for the other limits and refuses a negative number here); any other value is positive and the limit of every function of kind constructor, counting the same parameters. The dialog explains the `0` in its text (de and en) and the table "Rules and limits" gets one more row; `--set conventions.max_constructor_parameters=8` works like the other keys. A plain constructor stays exempt (ADR 0135, ADR 0147).

**Formats.** Option 1. `markdown` prints the text that the screen Conventions copies today. **One builder:** the Markdown is built once, in `codeskimr_cli` (addendum 2026-12-02: `codeskimr_application` has no i18n dependency, `codeskimr_cli` has the Fluent texts and `codeskimr_app` depends on it; the SARIF builder lives there too; the SARIF results list the new findings first and then the known ones, each group in the order of the text output), from the result of the check and the Fluent files (both languages); the console prints it and the button "Copy as Markdown" asks the server for it (UI command `conventions.markdown`), so `copy.ts` and its texts go away and the two cannot drift apart. A golden test keeps the text of the current button as it is. `sarif` prints SARIF 2.1.0: one run; `tool.driver` has `name` `codeskimr` and the `version` of the program; the rule codes are `rules` with `id` and the short text; one `result` per finding with `ruleId`, `message`, `physicalLocation` (`artifactLocation.uri` relative to the project folder with `uriBaseId` `%SRCROOT%`, `region.startLine` one-based) and `level` (`error` for every code until severity per finding exists, see below). Known findings of the baseline are written as `suppressions` of kind `external`, so GitHub shows them as dismissed; `--include-known` is not needed for that. Results come in the order of the text output (path, line, rule), so two runs over the same files give the same bytes. The exit code is the same for every format. **SARIF in the UI.** The screen Conventions gets the button "Save as SARIF" next to "Copy as Markdown" (ADR 0092); it asks the server for the same SARIF text (UI command `conventions.sarif`) and offers it as a file download. The MCP tool `check_conventions` is not changed.

**Severity per finding.** Not part of this ADR. Every finding stays an error in SARIF until a separate decision gives rules a severity.

## Consequences

- Dependency injection constructors no longer force a raised limit for all functions. A project without the key sees no change.
- One Markdown builder in `codeskimr_cli` (the web copy of it is removed) and one SARIF builder, both with golden tests (neutral findings), a schema check of the SARIF sample, a short note in `docs/cli.md` and `docs/conventions.md`.
- `--json` stays; scripts do not break.
- The product owner decided both open questions: a separate key for constructors, and SARIF in the UI as well.

**Addendum (table row).** The table "Rules and limits" keys its rows by the code of the rule, so the constructor limit is a row of its own: `conventions.rules` answers a row id (`CHK-106.constructor`) next to the new field `code` (`CHK-106`); the switch of both rows is the same rule. The try of the limit (`conventions.preview`) leaves the limit for functions at its maximum so that only constructors are counted. Issue #1140.
