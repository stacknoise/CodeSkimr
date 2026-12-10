# 0203 – A counter of the source ends the consent and the container choice

Status: accepted (Anton, 2026-12-10, decision card: existing confirmations stay valid). Follow-up of ADR 0033 (decision 9, the confirmation) and ADR 0138 (the engine choice and the release of a root daemon, residual risk 2 of the section "Settings of the wiring"). Issue #1426.

## Context

The confirmation of level 2 (ADR 0033), the engine choice and the release of a root daemon (ADR 0138) are bound to the values of the source of the project: kind, location and branch. If the owner points a project at another repository and later back to the first one, the old confirmation, the old engine choice and the old release are valid again, although the project held code of someone else in between and the owner never confirmed anything about the way back. The values are the same, the history is not. The reviews of #1425 named this as a residual risk; ADR 0138 accepted it for the first wiring.

## Decision

1. **A counter in the project.** The table `projects` gets the column `source_generation INTEGER NOT NULL DEFAULT 0`. `set_source` raises it by one whenever kind, location or branch really change. A call with the same values changes nothing and keeps the counter (a project that is saved again is not a new source).
2. **The records carry the counter.** `level2_consent` and `level2_container` get the column `source_generation`, written in the same transaction as the confirmation, the engine choice or the release. A confirmation, an engine choice and a release count only if kind, location, branch **and** counter equal those of the project now. A project that is set to another source and back keeps no consent, no engine choice and no release; the owner confirms again at the terminal as for a new project.
3. **Where the check lives.** Where the stores read the records (the same query that compares kind, location and branch today), so no caller can forget it. The check stays fail-closed: a row without a counter, or an unreadable one, counts as not confirmed.
4. **Migration 0047.** Adds the columns with the default 0, which is also the counter of every existing project (decided by Anton on 2026-12-10: what is confirmed today stays confirmed; the protection starts with the first change of a source after the update).
5. **Not changed.** The binding to a commit stays out (ADR 0033, issue #230). The counter ends the consent only when the source of the project changes, not when the branch gets new commits.
6. **Text and tests.** The warning text of the confirmation (`cli-level2-warning`) says that a change of the source ends the confirmation, also if the owner changes back. Tests: A to B to A ends consent, engine choice and release; saving the same source keeps them; the migration keeps existing rows valid (all counters are 0); the counter rises in the same transaction as the change.

## Consequences

- The residual risk (2) of ADR 0138 and the sentence on the same behaviour in ADR 0033 are closed for sources that change from now on.
- A migration, two new columns and a small change in two stores; no new dependency, no new error code.
- Whoever repoints a project has to confirm again, also for the way back. This is the intended cost.
