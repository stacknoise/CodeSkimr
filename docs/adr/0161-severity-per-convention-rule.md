# 0161 – A severity for each convention rule

Status: accepted (decision of Anton of 2026-12-02: a severity per rule, "Ja, Schwere je Regel"). Feedback on 1.1.0-rc.8; follows ADR 0159, which left "severity per finding" open.

## Context

Every finding of `check` counts as an error: the SARIF level is `error`, and any finding (or baseline entry that no longer matches) gives exit code 1. A team that introduces a new rule, or tightens a limit, cannot do it step by step: the build breaks at once, or the rule stays off. The baseline (ADR 0142) holds old findings back, but it cannot say "this rule is only a warning for now".

## Options

1. **A severity for each rule** (`error`, `warning`, `info`), one per rule code. Output, SARIF level and exit code follow it. Written as a table `[conventions.severity]` with one entry per rule, or as two lists (see Decision: two lists, because the project file, `--set` and the layers already handle lists like `disabled_rules`, and a table of rule codes would need a new writer).
2. Everything stays an error. Rejected: no way to introduce a rule gently.
3. Only the SARIF level differs, by a fixed mapping. Rejected: the exit code and the text would still treat every finding the same, so the build would break all the same.

## Decision

Option 1.

**Configuration.** Two lists in the table `conventions` of the project file and the layers, like `disabled_rules`: `warning_rules` and `info_rules`, each with rule codes (`CHK-101` to `CHK-106`). A code in no list is an error (no change for anyone who does nothing). `CHK-103` can be set like the others. An unknown code, or a code in both lists, is refused with `CFG-101`. `config/default.toml` has both lists empty. Lists instead of a table keep the writing of the file, `--set` and the layers as they are for the other rules.

**Where it applies.** The severity belongs to the rule, not to the single finding: it is read from the configuration when the findings are turned into a report, so a baseline entry keeps its fingerprint (ADR 0142) and does not depend on it.

- *Text and JSON:* each finding names its severity (`error`, `warning`, `info`); the JSON gets the field `severity` (additive, existing fields stay).
- *SARIF:* `level` is `error`, `warning` or `note`; `SARIF_LEVEL` goes away.
- *Markdown:* the findings are grouped by severity, errors first.
- *Exit code:* 1 only if at least one finding of severity `error` remains (new findings; a path that matches no file fails the check as before). Warnings and notes are printed and make no failure. A new option `--strict` counts warnings as errors for a run (a CI can start strict); `--strict` does not change the report, only the exit code. The MCP tool `check_conventions` answers the `severity` of each finding and does not use an exit code.
- *UI:* the table "Rules and limits" gets a column "Severity" with a choice per rule (written like a limit, with `conventions.set`); the table of findings shows a small mark for warnings and notes; the strip names the number of errors, warnings and notes.

**What stays.** Which functions are findings does not change; a rule that is off still reports nothing. Nothing about severity enters the baseline file.

**Follow-up.** The column "Severity" in the table "Rules and limits" and the mark in the table of findings are a separate package (issue #1170, mock 71 variant A, chosen by the product owner on 2026-12-02): a choice per rule (written with `conventions.set`, field `severity`; the rows of one code share it), a pill with the word of the severity in red, orange or grey next to each finding, and errors, warnings and notes counted apart in the strip.

## Consequences

- A team can bring in a rule as `warning`, see it in reports and SARIF, and raise it to `error` later without a new baseline.
- One field more in the JSON of `check` and in the answer of `check_conventions` (additive), a new key in the project file, a new column on the screen; manual (de, en), `docs/cli.md`, `docs/conventions.md` and `docs/ui.md` are updated with the package.
- `conventions.rules` and `conventions.set` carry the severity of a row; the row for the second limit of a rule (`CHK-106.constructor`) has no severity of its own and follows `CHK-106`.
