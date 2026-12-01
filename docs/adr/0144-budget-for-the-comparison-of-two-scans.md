# 0144 – A budget for the comparison of two scans

Status: proposed (issue #1042; the product owner decides on a card, see "Options")

## Context

Issue #954 asked for a benchmark of the comparison of two scans (`scans.compare`, `scans.impact`, ADR 0097) and for a budget in `tools/bench/budgets.toml`. The benchmark came with PR #1041 (`scan_compare/plain_20k` and `scan_compare/impact_20k`, 20,000 symbols and 100,000 references, one symbol in ten changed, one in a hundred removed and as many added). It is compared with the base commit like every benchmark, so a slowdown is caught, but there is no absolute limit: a series of small slowdowns, each inside the tolerance of the comparison, can add up unnoticed.

A budget is a new line in blueprint 16.1 and a key in `[budgets]` of `config/default.toml`, so it is a decision (CLAUDE.md, rule 9), and the value is the product owner's.

Measured on 2026-12-01 (release build, 4 cores, noisy; `docs/benchmarks.md`): the plain comparison about 75 ms, the comparison with usages about 130 ms. The user waits for this answer once when he opens the screen "Change" or runs `codeskimr change`; it is not a keystroke, so the budgets of the interactive questions (10 to 20 ms) do not apply.

## Options

1. **No absolute budget (today).** Only the comparison with the base commit. No new key, but a slow drift is possible.
2. **One budget for the comparison with usages.** `budgets.scan_compare_ms = 250` for `scan_compare/impact_20k`, the more expensive of the two. The value is about twice the measurement, so noise on a shared runner does not fail the check, and a real regression (a read per symbol that costs milliseconds) does. The plain comparison is covered by it, because it is a part of the same call. **Recommended.**
3. **Two budgets.** `scan_compare_plain_ms = 150` and `scan_compare_impact_ms = 250`. A finer limit, but two keys for one question that the user asks once.

## Decision (proposed)

Option 2:

1. Blueprint 16.1 gets the line "Comparison of two scans with the usages of the changed symbols (benchmark `scan_compare/impact_20k`, 20,000 symbols, 100,000 references; ADR 0144) | < 250 ms".
2. `config/default.toml` `[budgets]` gets `scan_compare_ms = 250`, the key is registered like `statistics_overview_ms` (`config/consts.rs`, `model.rs`, `validate.rs`, test of the defaults).
3. `tools/bench/budgets.toml` maps `"scan_compare/impact_20k" = "scan_compare_ms"`.
4. The value stays until a measurement on the reference machine of `tools/bench/machine.toml` says otherwise; a budget is never loosened to get a check green.

## Consequences

- One more budget that every pull request is measured against; the bench job already runs `scan_compare`, so CI time does not change.
- A user configuration can override the key like the other budgets.
- If the product owner chooses option 1 or 3, this ADR is changed and then accepted; no code depends on it before that.
