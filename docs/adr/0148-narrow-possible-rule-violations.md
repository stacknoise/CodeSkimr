# 0148 – Narrow the possible rule violations

Status: accepted (by the product owner, 2026-12-01). Follow-up of ADR 0140. The probable layer edges of #1057 are a separate matter (#1061, ADR 0146).

## Context

ADR 0140 lists, next to the violations, the "possible" ones: references the resolver is not sure about that would break a layer, `forbid` or `public_api` rule. On a real project the list had about 1000 pairs, too many to read. A checked case was a false alarm: the call went through an interface (a protocol) that the calling layer declares itself, and the name also fits the method of a class of another layer that implements it. Level 1 stores one `probable` reference per candidate target, so such a call counts once for the allowed candidate and once for the forbidden one.

## Options

1. Leave the list as it is. A list nobody can read is no hint.
2. **Judge the candidates of one place together.** A place with several candidates is a possible violation only if every candidate breaks the rule. If one candidate is allowed, the place is counted as `narrowed`, apart from `possible`. It needs no new data.
3. Resolve the declared type in the resolver and drop the other candidates. Better, but it is a change of level 1 for every language; level 2 does that exactly.

## Decision

Option 2. The coverage gets the number `narrowed`; `possible` shrinks accordingly. Certain violations, the exit code and the held state do not change; `possible` never fails the CI and is never held.

## Consequences

- **Lost recall, on purpose.** If the real call goes to the forbidden class and the name only also fits an allowed one, the place is not listed as possible. The list is a hint where to look, never a failure, so the product owner accepts this; `narrowed` makes the number visible, and level 2 makes such references sure.
- `check_rules` and `codeskimr rules` show `narrowed` in the coverage; texts in `locales/` (de, en), `docs/rules.md`, `docs/mcp.md`.
- A place whose candidates are all forbidden stays possible.
- The code relies on the candidates of one place being adjacent. The query for the uncertain references sorts by file, range and referring symbol, and a storage test pins that order.
