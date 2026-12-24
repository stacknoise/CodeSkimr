# 0278 – Several snapshots can be compared with one

Status: accepted (Anton, 2026-12-23, decision card in the thread "Mehrere Snapshots mit einem vergleichen"). Anton asked for it on 2026-12-23 and agreed that the ticks of the snapshot list choose the snapshots, the oldest tick being the base. The delivery in stages by tab is the choice of the coordinator. The number 0278 was checked against main and the open PRs on 2026-12-23 (0279 and 0280 belong to other PRs).

## Context

The view "Change" (ADR 0097, ADR 0114) compares exactly two snapshots with its three tabs: Impact, Comparison and Metrics. Anton wants to choose several snapshots, for example the steps of a branch, treat them as one, and compare that one against another snapshot, with everything the view shows today.

Every snapshot holds the whole state of the project, so the newest chosen snapshot alone would already be the "end state". What the set adds are the in-between states: a symbol that appeared and was removed again, or one that changed several times.

## Decision

- The target side of the comparison takes one or more snapshots; the base stays one snapshot, the oldest of the ticked ones. A single snapshot behaves exactly as today.
- The chosen snapshots form a **combined state** that exists only while the answer is computed. It is never stored. No stored snapshot is changed or deleted; deleting stays a manual act of the user (ADR 0272).
- A file, symbol, usage or metric belongs to the combined state if it is in any chosen snapshot. If the chosen snapshots differ about it, the newest of them wins.
- A symbol that is in an older chosen snapshot but not in the newest one is marked "in between" in the Comparison tab (new in snapshot X, gone in snapshot Y). The list shows a pill "in between" on them; a filter for them is its own package (below, issue #2166). In the Impact and Metrics tabs it counts as present.
- Request: `scans.compare` and `scans.impact` take `more_targets` (a list of further snapshots); `target` stays the first, so one target is as before. REST, UI, CLI (`--target` may repeat; the first is the target, the others are `more_targets`; `--metrics` reads the first only) and MCP (`impact_of_diff` takes `more_targets`; `verify_change` always compares the two newest snapshots and stays as it is) all use the one use case. The base must be older than every target (`CMP-101` otherwise); a snapshot that is not kept is `CMP-201`.
- UI (Anton, 2026-12-23): no new selector. The list "Stored snapshots" in the tab "Scan" already lets a person tick any number of snapshots; today exactly two enable the button, the older one is the base. The button is now called "Compare selected" and is enabled from two ticks on: the **oldest ticked snapshot is the base, all newer ticked ones form the target**. The view "Change" says next to the base how many further snapshots form the target and keeps them in the address. A change of the base or the target in the selectors drops the further snapshots.

## Consequences

- The use case builds the combined state from the shared per-file rows, so it costs no copy of the data; a test compares a combined answer of one snapshot with the answer of today.
- Scope: all three tabs (Impact, Comparison, Metrics) must work with several snapshots; only the delivery is staged. Work packages: (1) the tab Comparison: application, REST, CLI, MCP, UI with the ticks and the pill "in between" (done); (1b) the filter "in between" in the list of the tab Comparison (done: request field `only_in_between`, `--in-between`, MCP `in_between`, a switch in the filter row; it needs several targets, else `API-101`); (2) the tab Impact (done: the usages are read in the base snapshot as before, only a moved symbol is looked up in the target snapshot it comes from); (3) the tab Metrics (done); (4) manual and tests. Until a tab works with several snapshots it stays visible, greyed out, with a tooltip that says why (UI principle of 2026-11-27).
- Limit: the layer changes and the critical symbols of the answer are read in the newest target snapshot only, not in the combined state.
- Touches the open work of PR 2115 (`since` in the MCP comparisons); the packages build on it after it is merged.

## Addendum 2026-12-24: the head of the view

Tested with rc.7, the head still showed only "Base" and "Target" as for two snapshots; the choice was not lost, only not shown. With several targets the head is now a timeline of all chosen snapshots (base, in between, target, with their number), the same for all three tabs (mock 145 c, chosen by the product owner on 2026-12-24). Second package (done): the answer names for each symbol in between the snapshot it comes from (`in_between_from`), the request has `only_from` (REST and UI only), the list has the column "State from" and a click on a point of the timeline filters the list to that snapshot. "In which step did it change" stays out: it needs one comparison per step.
