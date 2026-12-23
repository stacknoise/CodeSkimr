# 0279 – Lists of the MCP tools are read in pages

Status: accepted on 2026-12-23 by Anton (decision card in the project thread; label `blueprint-change`)

## Context

An agent that asks `find_usages`, `search_symbols` or `impact_of_change` for more than `mcp.max_limit` (100) entries got the first 100 and the notice `MCP-501` with `total`, but no way to read the rest: only `find_unused`, `find_tests`, `check_conventions`, `impact_of_diff`, the annotations, the alerts and the instruction lists had `offset` and `next_offset`. A user of CodeSkimr reported that long answers are cut off. Nothing was cut silently, but the cut part could not be fetched.

## Decision

- Every tool with a `limit` takes `offset` (default 0) and answers `next_offset` (absent on the last page), as `find_unused` does: `search_symbols`, `find_usages`, `impact_of_change`, `get_dependencies` (also the module level and the places of one module dependency), `find_similar_code`, `find_constants`, `check_rules`, `find_reachable`, `find_patterns`, `get_hotspots`, `find_syntax_errors`, `find_change_coupling` and `preview_rename`.
- The order of every list is fixed by the tool, so the pages of one scan neither repeat nor skip an entry. `get_hotspots` numbers `rank` from the place in the whole list.
- The ports keep their `limit`; a tool asks for `offset + limit + 1` entries and skips the first `offset`. No port changes, except that the rename use case takes an `offset`.
- The notice `MCP-501` and the hint say how to read the rest: pass `next_offset` as `offset`.
- Not in this ADR: `verify_change` (its lists are changed by the comparison of whole branches) and the console commands, which keep their limits until they get `--offset`.

## Consequences

- New optional arguments and one new optional field: no breaking change, no migration.
- A page at a deep `offset` costs the work of all entries before it; the lists are held in memory anyway.
- `find_change_coupling` reads at most 1000 pairs (`LIMIT_MAX`); beyond that no page exists.
