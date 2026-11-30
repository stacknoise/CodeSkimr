# 0140 – The rules say what they did not check

Status: proposed

## Context

The layer rules and the architecture rules read the certain references of the newest scan, without tests and without names that match several symbols (ADR 0054, ADR 0104, issue #464). A reference the resolver is not sure about (`probable`) is left out. That avoids false alarms, but "0 violations" then also means "nothing was checked" for every reference that stayed `probable`. A real project showed it: a core module used nine types of the business logic, the rules said 0 (the resolver part of that report was fixed in #989; this ADR is the other part).

The answer of `rules`, `check_rules` and the screen Rules does not say how much it looked at, so a person cannot tell "kept" from "not checked".

## Options

1. Count probable references as violations. False alarms (a name that matches several symbols) would fail the CI. Rejected.
2. Leave it as it is and only document it. The number stays invisible.
3. Keep the rules on certain references, and add the coverage to the answer: how many references were judged, how many were left out as uncertain, and which of the uncertain ones would break a rule ("possible violations", with their places). They never fail the CI and are never held.

## Decision

Option 3.

- **Coverage.** The answer carries `coverage`: `checked` (certain references judged), `uncertain` (probable references left out, not of kind `test`), and `possible` (distinct pairs of symbols among them that would break a layer, `forbid` or `public_api` rule).
- **Possible violations.** Each rule outcome lists them in `possible` (same shape as a violation, with places, capped like the violations), apart from `violations`. They do not change the exit code of `codeskimr rules`, are not part of the held state, and are not a cycle rule input.
- **Where it shows.** CLI (`codeskimr rules`: one line "checked N references, M uncertain left out, K possible violations"), `--json`, MCP `check_rules` and, in a second step, the screen Rules.
- **Docs.** `docs/rules.md` and the manual state that only certain references count and what the coverage line means.

## Consequences

- "0 violations" is no longer silent about the uncertain part. `possible > 0` is a hint to look, or to run level 2 for the language.
- The second pass over the probable references costs time on a large project. It runs only for the command and the tool (`report_covered`); the screen Rules and the hold of the state keep the one pass over the certain references (`report`) until the screen shows the coverage, and then that is measured first. The pass reads the same columns with the same query, and does nothing when no rule is set.
- The union with files that failed to parse (`PRS-103`) and modules without a layer is a separate step of the same answer (see the follow-up of this ADR).
