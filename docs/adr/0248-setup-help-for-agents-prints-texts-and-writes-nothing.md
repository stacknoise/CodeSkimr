# 0248 – The setup help for agents prints texts and writes nothing

Status: accepted (concept `agenten-optimum-konzept.md`, idea 8, wave D; the product owner chose "only print and copy" on 2026-12-15 and asked on 2026-12-16 to continue with wave D). Label `blueprint-change` (a new command and a new console command).

## Context

An agent uses CodeSkimr well only if it is told how: start the MCP server for the project, call `get_context` before a change and `verify_change` after it, read `stale`, `verified` and `reliability`. Today each person writes this from the manual. CodeSkimr writes no file of an agent and never commits (blueprint, the product owner's rules), so the help must not write either.

## Options

1. **Leave it to the manual.** Every setup is typed by hand.
2. **A command that writes the files** (`.mcp.json`, `CLAUDE.md`, hooks). Rejected by the product owner: CodeSkimr writes only `.codeskimr.toml`.
3. **A command that builds the texts, and the person copies them** (chosen).

## Decision (option 3)

1. **Command.** `agent_setup.get` (right `read`, read only) takes the project folder as a text and `core_tools` and answers `parts`: `mcp` (entry for `.mcp.json`, built as JSON so that a folder with quotes or backslashes stays valid), `instructions` (a section for `CLAUDE.md`, in English because the agent reads it) and `hooks` (example hooks for `.claude/settings.json`). Each part names its `file` and its `format`.
2. **No access to the file system and no project data.** The command reads no folder, writes none and starts nothing; it builds texts from its input and from two template files in `crates/screens/templates/agent-setup/`. The folder is limited to 4096 bytes (a longer one is an invalid request).
3. **Console.** `codeskimr agent-setup [--project <folder>] [--tools core|all] [--json]` prints the parts with a line naming the file and a closing line that nothing was written. The page of the UI follows in its own package.
4. **Examples are examples.** The hook runs `codeskimr check` after an edit; the text says what it is. Nothing in it is a promise about the agent of a vendor.

## Consequences

- The entry of the server and the section of instructions come from one place and change with the tools (a change of the workflow is a change of one template).
- The example hook runs `codeskimr check` on every machine that takes over the file `.claude/settings.json`, so it is a decision of the team and not of one person; docs/cli.md says so.
- A person who wants a different server name or file layout edits the copied text.
- The templates are English; the texts around them (the console lines, the page) are German and English.

## Addendum: the page in the user interface

The tab "Set up an agent" (de: "Agent einrichten") on the page "MCP log" calls the same command `agent_setup.get`. It shows the three texts with a copy button each and writes nothing. The project list offers only projects that lie in a folder. The page needs no new right and no new command.

## Addendum 2: the page moves into the MCP settings (17 December 2026)

Anton chose Mock 105 variant C. The tab "Set up an agent" leaves the page "MCP log" and becomes the second tab of the tab "MCP" in the settings; the first tab is called "Set up MCP" (de: "MCP einrichten") and holds the former list of switches. On the left the person chooses the project or folder and the short tool list, on the right each text has its own tab with its copy button. The command `agent_setup.get`, the rights and the rule that nothing is written stay as decided above. The page "MCP log" keeps the tabs "Calls" and "Usage".
