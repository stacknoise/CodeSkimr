# 0242 – Calls in a chain are resolved through the return types

Status: accepted (issue #1806, split from #74; the product owner chose "split" on 2026-12-15). Label `blueprint-change`: it adds a variant to the receiver that the pack reports and one rule to level 1 resolution. It builds on ADR 0231.

## Context

ADR 0231 gives a receiver that is the result of one call a type: `c.Flags().Has()` looks up the callables named `Flags` and takes their common return type. In a chain `c.Flags().Parent().Flags()` the callable `Parent` is also looked up by its name alone, over the whole project, although the type of `c.Flags()` already tells which `Parent` is meant. With a name that several types bear, the lookup fails (the return types differ) and the receiver stays unknown.

## Decision

1. **The pack reports nothing new.** The receiver of a member name that is a call is already captured as `@receiver.call` (ADR 0231). The extractor now follows it: the callee of that call has a receiver of its own, which the query saw for the name of the callee. If that is a call again, the chain goes on. Port: `Receiver::Chain(names)`, the callables from the inside out, at least two; one call stays `Receiver::Call`.
2. **Resolver.** The first call is looked up by name as in ADR 0231. Each later call is looked up among the members (with the base types) of the types that the call before it returned; the callables found must agree on one return type, as in ADR 0231, and that type must be a type of the project that the occurrence sees. A type outside the project ends the chain: what its members return is not known, the receiver stays unknown.
3. **Never more certain than before.** The confidence rules of ADR 0231 hold unchanged; a chain only narrows the candidates.
4. **Storage.** The pending names keep the chain in the name column, joined by the unit separator, with the label `chain` (no migration: the column is text). Older rows have no chain and read as before.
5. **Languages.** Every pack that reports `@receiver.call` and `@return_type` gains it without a change of its queries: Go today. C# and Java follow with their return types (#134).
6. **Not in this step.** The head of a chain is not used (`x.Make().Run()` looks `Make` up by name, as a single call does), and a field or property in a chain (`a.b.c()`) needs the declared type of a member, which is not a return type.

## Consequences

- Fewer wrong or `probable` targets for calls at the end of a chain; better usages and impact analysis.
- A golden file of a pack that has chains shows `chain a b` as the receiver; no other output changes.
