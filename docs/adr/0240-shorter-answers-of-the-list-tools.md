# 0240 – Shorter answers of the list tools

Status: accepted (concept `agenten-optimum-konzept.md`, idea 4, wave C; the product owner asked on 2026-12-15 and 2026-12-16 for the waves one after the other). Label `blueprint-change` (two new arguments of tools).

## Context

An agent pays for every answer with its own context. The list tools answer with full items: a usage has a column, a depth and a second symbol that most callers do not read. Only `get_context` has a budget; the other tools know `limit` only. The measurement of ADR 0239 makes the size of the answers visible but cannot shrink them.

## Options

1. **Leave it.** The agent cuts with `limit`, and loses entries instead of detail.
2. **One argument `detail` and a list of field names `fields`, handled once for all list tools** (chosen).
3. **A shorter variant of every tool** (`find_usages_short`). More tools to describe, which is the cost ADR 0240 wants to reduce.

## Decision (option 2)

1. **Arguments.** `detail` is `normal` (default, nothing changes) or `compact`; `fields` names the fields of an item that stay. Both are taken off the arguments before the tool parses its own, as `refresh` is (ADR 0232), so no tool knows them; the server shapes the answer after the tool and after the hints.
2. **Tools and lists.** `search_symbols` (`hits`), `find_usages` (`usages`), `impact_of_change` (`symbols`), `find_unused` (`unused`), `find_tests` (`tests`, `symbols`) and `check_conventions` (`findings`). The fields that `compact` keeps per list are one table in `consts.rs` (`COMPACT_LISTS`); a new list tool names its lists there.
3. **What is never cut.** Only the items of the listed lists lose fields. Totals, counts, `preliminary`, `reliability`, `snapshot`, `notice` and `hints` stay: the answer is exactly as complete and as honest as before, in particular the difference between verified and presumed (`verified`, `confidence`, `checked`, `assessment` are kept by `compact`). `fields` is the caller's explicit choice and wins over `detail`.
4. **`approx_tokens`.** The answers of these tools carry the size of the answer in tokens: bytes of the JSON divided by 4, rounded up, counted after the shaping. It is a guide.
5. **Errors.** A `detail` that is no mode and a `fields` that is no list of texts is `MCP-101`. No new code.
6. **Not done:** a `full` mode (it would equal `normal`), cutting nested objects, and a default of `compact`: a change of the default would silently change what existing clients read.

## Consequences

- An agent that sets `detail: "compact"` on a long list gets the same entries in a smaller answer; the measurement of ADR 0239 shows afterwards whether agents use it.
- `compact` loses `to` of a usage for `depth` above 1 (documented); `fields` keeps it.
- The tool schemas gain two properties for six tools, a few hundred bytes of the tool list (ADR 0241 looks at the size of the list as a whole).
