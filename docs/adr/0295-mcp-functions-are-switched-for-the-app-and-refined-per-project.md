# 0295 – MCP tools are switched for the app and refined per project

Status: accepted (the product owner asked for the idea on 2026-12-24, chose "before 2.0", the two levels "app" and "project" and a switch for every tool, grouped, on decision cards and in messages the same day, and accepted the ADR on a card). Label `blueprint-change`. Follow-up of ADR 0188, 0153 and 0292 (the three switches of the writing tools) and of ADR 0241 (tool profiles).

## Context

The MCP tool list grows with every feature: releases (ADR 0290), `get_review` (ADR 0291), `sync_explanations` (ADR 0292). Three settings already switch writing tools off (`architecture.agent_write`, the setting of the instructions, `explain.agent_write`), each with its own place in the UI. The profile `core|all` (ADR 0241) is a start option of one process and is not stored anywhere. A person who wants to keep agents out of a part of CodeSkimr has to know three places, and a new tool would add a fourth.

The product owner wants two places: the settings of the app switch functions on or off for every project, and a view in the project settings refines this for one project, never granting more than the app. The AI environment of the agent (Claude Code, Cursor, …) does not matter: the tool list depends only on the project an agent calls. This also removes the question how to recognise a client: `clientInfo.name` and the `User-Agent` are self-reported, and the HTTP endpoint has one token for all clients, so nothing reliable could have been built on them.

## Decision

1. **Groups and tools.** Every tool belongs to exactly one group: search and read; check and scan; review changes (`get_review`); releases; write layers and rules; write instructions; write explanations. **Every tool has its own switch**, grouped under its group; the switch of a group switches all its tools, and single tools can be switched off afterwards. A test fails the build for a tool without a group, like `CORE_TOOLS` (ADR 0241). The group "search and read" as a whole cannot be switched off (the master switch "MCP is on" exists), but single tools of it can be switched off at both levels, for example a tool that is not wanted in one project; `get_instructions` cannot be switched off, because an agent needs the rules of the project. In the UI every group can be folded and unfolded (the state is only a view setting, it changes no switch).
2. **App level.** Settings > MCP gets the tab "Functions": groups with their tools, one switch each, stored in the settings of the app. It is the upper limit for every project on this machine.
3. **Project level.** Project settings get the tab "MCP" with the same groups and tools, stored in the database of the project (not in `.codeskimr.toml`: a repository must not unlock its own agents). A tool that the app switches off is shown grey and cannot be changed. A project without own values inherits the app values; "reset" removes them.
4. **Effective list = app ∩ project.** The tool list of a server is computed from both; `access::require` and the profile `core|all` stay in front of and behind it and only take away. **Defaults:** a reading or checking tool that has no stored value is on in the project if the app has it on. The three writing groups (layers and rules, instructions, explanations) are **off in a project until a person switches them on in the UI and the app never passes its value on**: the effective set of a writing tool is app ∩ project ∩ the existing switch of ADR 0188, 0153 or 0292. Starting the app with "all on" therefore opens no write right that is closed today. **Every call, not only the list,** is checked against the effective set of the project the call names (the argument `project`, or the project of the server or of the address); a read error counts as off. A tool that is off answers as an unknown tool. Switching a tool off applies at the next call (the call reads the switch like `sync_explanations`); switching on and the list apply from the next session. The MCP log shows who switched the tool off (app or project).
5. **Existing settings.** The three switches keep their stored values and their ADRs: the rows "write layers and rules", "write instructions" and "write explanations" read and write them (`off`/`strengthen`/`full` and `off`/`on` stay as the choice in the row of the group). The app level starts with every group on, so nothing changes for anyone who changes nothing. No migration.
6. **HTTP.** The endpoint of the app becomes `/mcp/<project>`; the list depends on that project like the list of `codeskimr mcp --project`. A call on `/mcp/<project>` that names another project in its argument `project` is refused (`MCP` error of the existing registry, no tool runs). `/mcp` without a project stays for reading and checking tools only (the groups the app has on); a writing tool is never offered there and answers as unknown.
7. **Who sets the switches.** Like the three existing switches only the UI sets them (app and project), with the proof of the UI. The console only reads: `codeskimr mcp-functions get [--project]`. The preview in the project settings shows the effective list with "off: app" or "off: project".

## Consequences

- One place per level instead of three scattered switches; a new tool brings a row in its group, not a setting of its own.
- The list of a project can be cut to the few tools an agent really needs, which also keeps the character budget of the tool list (ADR 0241) in check.
- The upper limit of a project can only fall, never rise: a security decision of the app holds in every project.
- No protection against an agent that edits the files of the user: the limit is the list and the call, the right of the MCP client stays what ADR 0033 says.

## Not done

- Settings per AI environment or per client (a self-reported name is no protection and the owner does not want it).
- A tool through which an agent reads or changes these settings.
- Switches for arguments of a tool or for the size of an answer (ADR 0240 and the limits of ADR 0239 stay as they are).

## Addendum (2027-01-01, ADR 0317)

A fourth group writes: "Work in progress" with `submit_plan` and `get_work_feedback`. Like the three writing groups it is off in the app and in every project until a person switches it on, and the app level never passes its value on to a project. The tools check the right `annotate`; a client without it does not see them.
