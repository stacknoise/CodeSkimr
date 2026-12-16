# 0250 – Possible cycles between modules

Status: accepted (by the product owner, 2026-12-16, with the card "Beides nacheinander"). Issue #1844. Follow-up of ADR 0108 (cycles between modules) and ADR 0148 (possible rule violations).

## Context

The cycles between modules count certain references only (issue #464): a name that matches several symbols says nothing about a dependency. In Rust and Python almost every reference over a file boundary is `probable`: a path call such as `super::strategy::round_to_ten(..)`, a `use` of a single function or a `from a import b` is found by its name alone. In the demo project two Rust modules call each other and two Python services import each other, and `codeskimr modules` and `rules` report no cycle.

## Options

1. Count probable references for the cycles. Most rings of a large project would be false alarms, and `cycles = "deny"` would fail on a guess.
2. **Report the rings that only probable references close as "possible cycles", apart from the certain ones**, as ADR 0148 does for the rules. A probable place counts as a dependency of two modules only if all its candidates lie in one other module.
3. Resolve the paths and imports of Rust and Python surely, so the references are certain. The better cure, but a change of level 1 for two languages that needs a measurement on the corpora. It follows as its own issue and does not replace this ADR: other cases stay probable.

## Decision

Options 2 and 3, one after the other. This ADR is option 2.

- `NamespaceGraph` stays the certain graph. A second graph (`possible_namespace_graph`) adds the probable places that are a dependency whichever candidate is meant: every candidate lies in one module and it is not the module of the caller. A place with candidates in several modules, or with one in the module of the caller, adds nothing.
- `possible_cycles(certain, possible)` lists the rings of the second graph that are no ring of the first, each with `unsure`: the dependencies of the ring that no certain reference shows.
- `get_dependencies` with `level` `module` and `codeskimr modules` show `possible_cycles`. The UI (command `graph.modules`, tab Modules) follows in its own package: the lines of `crates/app/src/ui_commands` are at their ceiling (ADR 0213), so the logic of the page goes to `crates/screens` first.
- A possible cycle never fails the CI and is never held: the rule `cycles` and the `drift` figure `module_cycles` count the certain cycles only.

## Consequences

- **Lost recall, on purpose.** A ring that hides behind a name with candidates in two modules is not listed.
- The graph is read once per snapshot and kept like the certain one; it costs a second pass over the probable references on the first request.
- Texts in `locales/` (de, en), `docs/cli.md`, `docs/mcp.md`.
