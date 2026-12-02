# 0159 – A limit for constructor parameters and Markdown and SARIF output of `check`

Status: proposed (to be accepted by the product owner; the PR is merged after that). Feedback on 1.1.0-rc.8, points "own limit for constructors", "check --markdown" and "SARIF".

## Context

1. **Constructors.** `CHK-106` counts the parameters of a function against `conventions.max_parameters` (default in `config/default.toml`). A class that gets its collaborators from a dependency injection container has a constructor with many parameters by design; a plain one (ADR 0135) is exempt, but a constructor that also does something is not. A project that wants a looser limit for constructors only has to raise the limit for every function or switch `CHK-106` off.
2. **Output.** `codeskimr check` prints text or one line of JSON (`docs/cli.md`). A pull request comment or a job summary needs readable text with headings; code scanning of GitHub and other tools read SARIF 2.1.0.
3. **Excluded folders.** A project can already leave folders and files out of the checks with `conventions.test_folders` and `conventions.test_patterns` (ADR 0150) and out of the whole scan with `scan.excluded_folders`. No code is needed; `docs/conventions.md` states the three ways in one place (part of the package that follows this ADR).

## Options

**Constructor limit**

1. A second key `conventions.max_constructor_parameters`. Without it, constructors use `max_parameters`. Simple, visible in the settings dialog like the other limits.
2. Raise the default for constructors automatically. Rejected: a hidden second number the user cannot see.
3. Leave it to `disabled_rules`. Rejected: switches off the rule for every function.

**Output formats**

1. `--format text|json|markdown|sarif` replacing `--json` (kept as an alias of `--format json`).
2. Separate flags `--markdown` and `--sarif`. Rejected: three flags that exclude each other, a combination has no meaning.
3. A new command `report`. Rejected: the findings are those of `check`, a second command would repeat its options and exit code.

## Proposed decision

**Constructor limit.** Option 1. The key is optional, positive like `max_parameters` (`CFG-101`), applies to functions of kind constructor and counts the same parameters. The dialog "Parameter" and the table "Rules and limits" get one more row (de and en texts); `--set conventions.max_constructor_parameters=8` works like the other keys. A plain constructor stays exempt.

**Formats.** Option 1. `markdown` prints a heading, a summary line, one table per rule (file, line, symbol, numbers) and the list of the rules that are not checked; texts come from the Fluent files in both languages. `sarif` prints SARIF 2.1.0: one run, the rule codes as `rules` with the short text, one `result` per finding with `ruleId`, `message`, `physicalLocation` (relative path, one-based line) and `level` (`error` for every code until severity per finding exists, see below). Known findings of the baseline are written as `suppressions` of kind `external`, so GitHub shows them as dismissed; `--include-known` is not needed for that. The exit code is the same for every format. The MCP tool `check_conventions` is not changed.

**Severity per finding.** Not part of this ADR. Every finding stays an error in SARIF until a separate decision gives rules a severity.

## Consequences

- Dependency injection constructors no longer force a raised limit for all functions. A project without the key sees no change.
- Two output builders in `codeskimr_cli` with golden tests (neutral findings), a schema check of the SARIF sample, a short note in `docs/cli.md` and `docs/conventions.md`.
- `--json` stays; scripts do not break.
- Open questions for the product owner: (a) separate key for constructors as proposed, or one limit; (b) is Markdown needed in the UI too (copy button on the screen Conventions), or only on the console; (c) should SARIF carry the baseline findings as suppressed results as proposed, or leave them out.
