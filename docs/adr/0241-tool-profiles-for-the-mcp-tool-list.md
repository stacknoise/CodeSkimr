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

## Addendum (2026-12-23): a smaller list for every client

The product owner asked whether the list can be smaller still. A measurement of `tools/list` (rc.5: 34 tools, 79,600 characters, about 19,900 tokens) showed that two thirds are input schemas and that a third is text that repeats: the explanation of `refresh` (475 characters in 26 tools), `project` (34 tools) and `detail`/`fields` (6 tools). Decision (option B of the card of that day):

1. **Slimmer schemas.** The list leaves out `$schema`, `format` and `minimum` (`SCHEMA_DROPPED_KEYS`): the type `integer` says what a client needs, and a call is checked by the server anyway.
2. **Shorter repeated texts.** `refresh`, `detail` and `fields` get one short sentence in every tool; the full explanation of the stale snapshot stays in the instructions of the server and in `rescan`. The descriptions of the tools are not touched (point 4 above stays).
3. **Writing tools by setting.** A server that has an own project (`codeskimr mcp`) does not list `edit_architecture` while `architecture.agent_write` of the project is `off`, and not `write_instruction` while the setting of the instructions is `off`. The HTTP endpoint of the app, which has no own project, lists both as before. A call of a tool that is not listed but that exists still answers with the code of the setting (`CFG-110`, `INS-401`); the list is read once at the start of a session, so a setting changed later reaches a running agent only with its next session.
4. **A guard.** The test `the_tool_list_stays_below_its_size_limit` limits the list to 70,000 characters (all 34 tools; 68,500 measured after the merge of main of 2026-12-23); raising the limit needs a reason in the pull request.

Result (tools/list, all tools listed): 79,600 to 67,300 characters (-15 %); with the two writing tools off (the default) about 60,000 (-24 %). The profile `core` stays a choice and not the default: an agent that does not see `impact_of_diff` or `find_path` does not know it could ask.

## Addendum (2027-01-01, ADR 0317)

The guard of point 4 keeps 70,000 characters for the list that a client gets with the default switches, that is without the tools of groups that are off by default. The full list with every tool, also those of the group "Work in progress" (`submit_plan`, `get_work_feedback`, about 1,800 characters together), has its own guard of 75,000 characters (test `the_list_with_every_tool_stays_below_its_size_limit`). Raising either limit needs a reason in the pull request.
