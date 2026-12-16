# 0241 – Tool profiles for the MCP tool list

Status: accepted (concept `agenten-optimum-konzept.md`, idea 5, wave C; the product owner asked on 2026-12-15 and 2026-12-16 for the waves one after the other). Label `blueprint-change` (a new option of `codeskimr mcp`).

## Context

Every client reads the whole tool list once per session: 34 tools, about 74,000 characters, roughly 18,500 tokens (measured with ADR 0239). Most conversations use a handful of tools. The rest is context the agent pays for and reads before the first question.

## Options

1. **Leave it.** Clients with a tool filter of their own can cut; many cannot.
2. **A profile `core` that offers twelve tools and a profile `all`, chosen when the server starts** (chosen).
3. **Tools that appear on demand** (the list changes during the session). Clients handle `list_changed` unevenly, and a tool that appears is a surprise for the permission model.

## Decision (option 2)

1. **Option.** `codeskimr mcp --tools core|all` (default `all`, nothing changes for existing setups). The running app (`serve`, HTTP) keeps `all`: its list is shared by every client.
2. **Core tools.** `search_symbols`, `get_symbol`, `get_context`, `find_usages`, `impact_of_change`, `find_tests`, `find_similar_code`, `find_constants`, `check_conventions`, `verify_change`, `rescan` and `get_instructions`: the table `CORE_TOOLS` in `crates/mcp/src/consts.rs`. A tool is added there with a reason in an ADR.
3. **A profile only takes tools away.** It never adds a tool, never widens a right and never changes what a tool answers. A tool outside the profile is not in `tools/list` and a call to it answers as an unknown tool; it is not callable by name either.
4. **Not done:** shorter descriptions for the core tools (the descriptions are what tells the agent how to use a tool) and a profile chosen by the client over the protocol.

## Consequences

- An agent that needs only the daily tools reads a list that is a third of the size; `mcp-stats` (ADR 0239) shows the size of the list that was served.
- Tools such as `edit_architecture` and `write_instruction` are not offered in `core`, which also removes the writing tools from sessions that never need them.
- A user who wants the full list changes nothing.
