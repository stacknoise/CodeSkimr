# 0146 – Narrow the possible rule violations and show probable layer edges apart

Status: proposed. Follow-up of ADR 0140 and ADR 0136, see #1057.

## Context

ADR 0140 lists, next to the violations, the "possible" ones: references the resolver is not sure about that would break a layer, `forbid` or `public_api` rule. On a real project of a user the list had about 1000 pairs, too many to read. A checked case was a false alarm: the call went through an interface (a protocol) that the calling layer declares itself, and the name also fits the method of a class of another layer that implements it. Level 1 stores one `probable` reference per candidate target, so such a call counts once for the allowed candidate and once for the forbidden one.

Issue #1057 asks for a second thing: the layer edges that exist only as `probable` references (for example TypeScript imports through path aliases) are missing from `get_architecture` and the layer screen, so an empty `dependencies` reads as "no dependencies".

## Options

1. Leave the list as it is. A list nobody can read is no hint.
2. **Judge the candidates of one place together.** A place with several candidates is a possible violation only if every candidate breaks the rule. If one candidate is allowed, the place is counted as `narrowed`, apart from `possible`. This uses what the resolver already knows (the declared type of the receiver leads to the candidate of the own layer) and needs no new data.
3. Resolve the declared type in the resolver and drop the other candidates. Better, but it is a change of level 1 for every language; level 2 does that exactly.

## Decision

Option 2 now. The coverage gets the number `narrowed`; `possible` shrinks accordingly. Nothing that was a violation or a certain edge changes, `possible` still never fails the CI and is never held.

Probable layer edges are shown apart in `get_architecture` (field next to `unresolved_uses`) and on the layer screen, never counted as dependencies and never part of a rule: **proposed, not part of this change**. The layer graph is stored at scan time (table `layer_graph`), so it needs a column or table for the probable count and a migration; it gets its own work package after this ADR is accepted.

## Consequences

- `check_rules` and `codeskimr rules` show `narrowed` in the coverage; texts in `locales/` (de, en), `docs/rules.md`, `docs/mcp.md`.
- A place whose candidates are all forbidden stays possible. A call through an interface with an implementation only in another layer is still reported (the interface may be declared there).
- The second pass reads the rows in the order of the store (file, line, column); the candidates of one place are adjacent, so memory stays at one place.
