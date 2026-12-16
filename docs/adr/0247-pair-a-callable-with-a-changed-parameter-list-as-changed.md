# 0247 – A callable with a changed parameter list is a changed signature, not a removal and an addition

Status: proposed. Changes ADR 0097 decision 3 and ADR 0225 decision 1 (no new label; the product owner asked for the behaviour on 2026-12-16).

## Context

Since ADR 0068 and ADR 0191 the parameter types are part of the key of a callable. If a method gets other parameters (`BuildSalesReport` with seven parameters becomes `BuildSalesReport(ReportOptions options)`), the key differs, so the comparison lists the old method as *removed* and the new one as *added*. The product owner sees two unrelated entries for one edit and no "signature changed".

## Decision

1. After the pairing by key and by shape (ADR 0225), the callables that are still only in the base or only in the target are paired by kind and qualified name. Two symbols are a pair when exactly one callable of that kind and name is left removed and exactly one is left added. Anything else (two removed, two added, several overloads) stays removed and added: the comparison still does not guess.
2. The pair is a *changed* symbol with the reason `Signature` (visibility and content reasons as for any pair); if the file differs it is a move with that reason. So the impact view, the usages and the critical marks treat it like any other signature change: the usages of the old symbol are on the checklist, the critical mark reports "changed". The pair is not marked "by name and shape": the qualified name is equal.
3. Annotations, alerts and AI explanations: the annotation target is found again by `pick` (kind and name; a single symbol is the target whatever its parameters say), so a mark follows the pair without change. No new storage.

## Consequences

- A changed parameter list shows as "Signature changed" in the screens, the Markdown and the MCP answers.
- If an overload is removed and another one with other parameters is added in the same edit, they are paired as well (one on each side); this is the case the product owner asked for and is the likely reading.
- Tests: one removed and one added with the same name pair as changed; two candidates are not paired; a pair of another file is a move with the reason; the critical mark and the impact subject follow.
