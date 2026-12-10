# 0215 – Close the gaps between the blueprint and the code: build or drop

Status: proposed (the product owner decides each point on a decision card; points not yet decided stay as the blueprint says, marked "not built yet"). Labelled `blueprint-change`.

## Context

The code review of 2026-12-10 (main 489f7e0, finding Z-1 and section 4) lists places where the blueprint names a tool or a feature that the code does not have, and no ADR says why. Blueprint 18.3 makes ADRs binding, so each of these needs a decision: build it, or strike it from the blueprint.

Three differences are already settled by earlier ADRs and are only corrected in the blueprint text with this change, without a decision here: the graph is drawn with SVG up to 200 nodes (ADR 0080), the crates `container`, `egress` and `grammar_abap` are in 4.2 (ADRs 0138 and 0113), and long lists use the own windowing of the explorer (`useWindow.ts`) instead of `@tanstack/solid-virtual`. `rayon` is replaced by `std::thread::scope` workers (`pipeline/stages.rs`, limited by `max_workers`); no measurement showed a gain from a pool, so the blueprint follows the code.

The points below are open. For each one the state in the code is stated, then the two ways.

## Points

| # | Blueprint | State in the code | Build | Drop |
|---|---|---|---|---|
| 1 | 4.4 fuzzy search with `nucleo` | The quick search builds SQL `LIKE` patterns (`storage/src/queries.rs`), no ranking by fuzzy score | New dependency, a ranking over the search index, budget check of the search (10 ms, 16.1) | Blueprint says: prefix and substring search over the index; the ranking stays as it is |
| 2 | 4.4 and 10.3 OpenAPI with `utoipa`, generated TypeScript client | No `utoipa`; ADR 0024 point 10 postponed it; the client in `web/src/shared/api` is hand-written, only the error codes are generated | New dependency, a schema per command, a generator step in CI that fails on drift | Blueprint says: the REST surface is described by the command registry; the client stays hand-written and a test compares both |
| 3 | 10.4 MCP resources `codeskimr://<project>/architecture`, `.../conventions`, `.../errors` | Not present; all 24 tools of the table exist | Three read-only resources over existing queries, with the same rights as the tools | Blueprint says: the architecture and conventions are reachable through the tool `get_architecture`; no resources |
| 4 | 17.1 property tests with `proptest` | No `proptest` in any `Cargo.toml`; parser robustness is covered by golden and corpus tests | New dev-dependency, properties "random edits never crash, spans stay valid" for each full-tier pack | Blueprint drops the "Property" row; robustness stays with corpus and golden tests |
| 5 | 17.1 coverage of at least 80 % lines for `domain` and `application` | No coverage tool in CI; the figure is not measured | A coverage job (`cargo-llvm-cov`) in the nightly workflow with the 80 % limit as a warning first, then as a failing check | Blueprint drops the target and names the test levels only |
| 6 | 16.2 `cargo-bloat` in CI | Not in CI (`cargo-machete`, `-deny` and `-audit` are); size is judged by the release binary, 56 MiB stripped against the budget of 60 MiB | Add `cargo-bloat` to the nightly job and report the top crates | Blueprint names the size budget of the release binary as the check instead |

## Decision

Open. The product owner chooses "build" or "drop" per point. Recommendation, with the reason for each:

1. **Drop** `nucleo`: the search meets its budget with `LIKE`; a second ranking engine adds a dependency for little gain.
2. **Drop** `utoipa` and state the hand-written client with a comparing test: the surface follows the command registry, which is already the single source.
3. **Build** the three MCP resources: small, read-only, and the blueprint promises them to agents.
4. **Build** `proptest` for the parsers: it is the only test level of 17.1 that is missing, and parsers read untrusted files.
5. **Build** the coverage job as a warning first: the figure was never measured, so a failing limit would be a guess.
6. **Drop** `cargo-bloat`: the size budget of the release binary already fails the release when exceeded.

The accepted choices are written into blueprint 4.4, 10.3, 10.4, 16.2 and 17.1 and the building ones become issues, one per point. Until then 4.4 marks the points as open.

## Consequences

- Blueprint and code agree again once the points are decided; a reader no longer finds a tool in 4.4 that the code does not use.
- Every "build" costs one work package and, for 1, 2 and 4, a new dependency with the label `new-dependency`.
- Every "drop" removes a promise to agents or users; point 3 is the only one visible to them.
- No code, no new error code and no new key change with this ADR.
