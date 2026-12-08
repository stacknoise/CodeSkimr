# MCP setup

MCP (Model Context Protocol) lets a code agent such as Claude Desktop, Claude Code or Cursor ask CodeSkimr about your code: search symbols, read signatures, find usages, check whether something similar already exists.

In short: scan the project once, tell the agent how to start `codeskimr mcp`, then ask your questions in plain words.

## Quick start with Claude Desktop

1. **Scan the project once** ([Projects and scan](projects-and-scan.md)). Without a scan the server stops with `PRJ-201` (project not registered) or `MCP-203` (registered, but no snapshot).
2. **Open the configuration file** of the app: Settings, Developer, Edit Config. It is the file `claude_desktop_config.json` (Windows: `%APPDATA%\Claude\`, macOS: `~/Library/Application Support/Claude/`).
3. **Add the entry** under `mcpServers`:

```json
{
  "mcpServers": {
    "codeskimr": {
      "command": "C:\\Tools\\codeskimr.exe",
      "args": ["mcp", "--project", "D:\\Projects\\shop"]
    }
  }
}
```

On macOS and Linux the entry looks the same with plain paths: `"command": "/usr/local/bin/codeskimr"`, `"args": ["mcp", "--project", "/home/me/shop"]`. 4. **Quit the app completely and start it again.** It reads the file only at start. 5. **Ask a question**, for example: "Which symbols in the shop project use `OrderService`?" The agent now has the CodeSkimr tools.

Notes on the entry:

- `command` is the program. If `codeskimr` is not on the `PATH`, give the full path (on Windows with `.exe`; in JSON every backslash is doubled).
- `--project` is the folder of a scanned project. Without it the current folder of the agent is used.
- One entry serves **one project**. For a second project add a second entry with another name, for example `codeskimr-shop` and `codeskimr-admin`.

## Other agents

- **Claude Code:** `claude mcp add codeskimr -- codeskimr mcp --project /path/to/your/project`. With `--scope project` the entry is written to the file `.mcp.json` of the project folder and applies to everyone who works in it; the default is only for you in this folder. `claude mcp list` shows whether the entry is there and starts.
- **Code sessions of the Claude desktop app:** use the user file instead of `claude mcp add` or a project file `.mcp.json`: put the entry from above under `mcpServers` in the file `.claude.json` in the user folder (Windows: `%USERPROFILE%\.claude.json`).
- **Cursor and other agents:** use the same `mcpServers` entry in the configuration file of the agent.

## If the tools do not show up

- An agent reads its MCP entries when a session starts. Start a new session; for Claude Desktop quit the app completely.
- Check the path of the program and, on Windows, the doubled backslashes.
- Check that the project was scanned (`PRJ-201`, `MCP-203`).
- Check the chip in the status bar: while MCP is switched off it says "MCP off" and agents see no tools ([The MCP log in the app](#the-mcp-log-in-the-app)).

## Two ways to connect

|          | stdio (recommended)                          | HTTP at `/mcp`                                                                           |
| -------- | -------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Start    | the agent starts `codeskimr mcp` itself      | the running app (`codeskimr serve`) answers at `http://127.0.0.1:7421/mcp`               |
| Projects | one project per entry, no `project` argument | all projects; **every call names its project** (`project` argument, otherwise `MCP-101`) |
| Access   | the agent runs as you                        | every request needs the installation token as `Authorization: Bearer <token>`            |

With stdio nothing but the protocol is written to standard output; errors go to standard error. HTTP answers are JSON and no session is kept; `Host` and `Origin` are checked first. The project ids are the ones of the project list.

The token is meant for HTTP clients that send it themselves. Agents that are started from a configuration file use stdio.

## Questions to ask the agent

You do not name tools. Ask in plain words; the agent picks the tool.

| You ask                                                   | The agent uses                        | You get                                                                          |
| --------------------------------------------------------- | ------------------------------------- | -------------------------------------------------------------------------------- |
| "Where is `OrderService` defined and what does it offer?" | `search_symbols`, `get_symbol`        | the place, signature, documentation, layer and members                           |
| "Who calls `OrderService.Submit`?"                        | `find_usages`                         | the calling symbols with file and line and how certain each hit is               |
| "What breaks if I change the signature of `Submit`?"      | `impact_of_change`, `get_context`     | the symbols, layers and public interfaces a change can reach                     |
| "Is there already a function that formats prices?"        | `find_similar_code`, `find_constants` | similar functions and existing constants, before you write new code              |
| "Which code is not used any more?"                        | `find_unused`                         | symbols without usage, with the assessment and the reason                        |
| "Does my change break an architecture rule?"              | `check_rules`, `get_dependencies`     | the violations down to the place in the code                                     |
| "What did the last two snapshots change?"                 | `list_snapshots`, `impact_of_diff`    | removed or changed symbols with their direct usages as a checklist               |
| "What would renaming `Submit` to `Send` hit?"             | `preview_rename`                      | places that use it, name clashes and lines with the old name; nothing is changed |
| "What must I know before I touch the billing module?"     | `get_instructions`, `get_context`     | the written instructions for that place and everything about the symbol          |

## An example session

You ask: "I want to make `Submit` async. What do I have to look at?"

1. The agent calls `search_symbols` with `query: "Submit"` and takes the id of `OrderService.Submit`.
2. It calls `get_context` for that id: signature, callers, dependencies and notes in one answer.
3. It calls `find_usages` with `include_tests: true` to see the callers, tests included.
4. It calls `get_instructions` for the path of the file and reads what the project says about it.
5. After the change it calls `check_conventions` and `check_rules`, and the answer tells you what is left to fix.

An answer says which snapshot it is based on (`snapshot.id`, `snapshot.age_seconds`). After you changed files, ask the agent to call `rescan` first.

## The tools

All tools only read, except `rescan` (and `get_project` runs the tool check, a few short processes). Every answer is structured JSON.

### Find and read

| Tool                 | Use it to                                                                                                                                                                                                                     |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `search_symbols`     | find types and members by name (`query`, optional `kind`, `limit`)                                                                                                                                                            |
| `get_symbol`         | read signature, documentation, visibility, lines, layer, metrics and members of one symbol (id or qualified name)                                                                                                             |
| `find_usages`        | who uses the symbol (`direction` `incoming`, default) or what it uses (`outgoing`); `depth`, `include_tests`. Links that bridge rules of the project declare across languages are listed apart, as `via_bridge`.              |
| `get_context`        | everything about one symbol in one call: signature, callers, dependencies, files a change can reach and notes; `budget` `short`, `medium` (default) or `long` says how much                                                   |
| `find_unused`        | which symbols have no usage, with the assessment and the reason; symbols that the exception list of the project (`[[unused.ignore]]` in `.codeskimr.toml`) takes out are listed apart with their reason                       |
| `find_syntax_errors` | which files the parser read with syntax errors (warning `PRS-103`), with path, language, lines and the first symbol; symbols and usages after the error may be missing there, so check them before you trust "no usage found" |

### Impact and change

| Tool               | Use it to                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `impact_of_change` | which symbols, layers and public interfaces a change can reach                                                                                                                                                                                                                                                                                                                                                                     |
| `impact_of_diff`   | what the difference between two snapshots hits: the removed symbols and those whose signature or visibility changed, with their direct usages in the older snapshot and the ones that were not touched as a checklist; it cannot see reflection, strings or other repositories. With `metrics: true` it also lists the objects whose metrics got worse or better (`metrics_level`: `member`, `type` or `module`; `include_tests`). |
| `preview_rename`   | what renaming a symbol would hit, without changing anything: the places that use it, symbols that already have the new name, and lines of the project folder (strings, configuration, documentation) that hold the old name                                                                                                                                                                                                        |

### Architecture, rules and checks

| Tool                | Use it to                                                                                                                                                                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `check_rules`       | the architecture rules of the project with their violations, down to the place in the code; violations that are already held as old burdens are marked, only new ones fail the CI                                          |
| `get_dependencies`  | what a symbol, namespace or layer depends on, and whether that breaks the layering                                                                                                                                         |
| `get_architecture`  | the layers and the dependencies between them                                                                                                                                                                               |
| `check_conventions` | run the convention checks over files of the project                                                                                                                                                                        |
| `find_similar_code` | does this already exist? Give a `symbol` or a `snippet` with its `language`                                                                                                                                                |
| `find_constants`    | find existing constants by name before adding a literal                                                                                                                                                                    |
| `find_patterns`     | the design patterns that the structure of the newest snapshot shows (the 16 patterns of the patterns page): the symbol, its role, its path and the certainty `certain` or `probable`. An approximation, not a quality mark |
| `get_bridges`       | the bridge rules of the project (`[[bridges.rule]]` in `.codeskimr.toml`) and what each one links across languages: contract, number of links and a few examples. A rule that is too wide links nothing and says `CFG-107` |

### Project and snapshots

| Tool             | Use it to                                                                                                                                                                                                                               |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `get_project`    | languages of the project and the **tool check** of level 2: which indexers are ready, missing or too old, with purpose and install hint                                                                                                 |
| `list_snapshots` | the snapshots of the project that are kept, newest first, with the number to give `impact_of_diff` as base or target, the commit, files, symbols, the scans that confirmed each snapshot, the time per step of saving and its languages |

### Notes, alerts and instructions

| Tool                | Use it to                                                                                                                                                                              |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `list_annotations`  | the notes, tasks and critical marks that people put on symbols (`symbol`, `kind`, `status`; paged with `limit` and `offset`)                                                           |
| `get_alerts`        | the alerts of critical symbols that changed, were removed or lost their place (`state`, `kind`; the open ones by default; paged). Agents can read them but not dismiss them            |
| `get_instructions`  | the written instructions of the project that cover a place (`symbol`, `module` or `path`): approved text first, the most specific scope first; read these before you change code there |
| `list_instructions` | the instruction documents you may see, without their text (`status`, `origin`, `scope`; paged)                                                                                         |
| `get_instruction`   | one instruction document by `id`, with your own proposals for it                                                                                                                       |
| `write_instruction` | write or propose an instruction; needs the permission `annotate` and the setting `instructions.agent_write` of the project (off by default)                                            |

### Refresh

| Tool     | Use it to                                                                                |
| -------- | ---------------------------------------------------------------------------------------- |
| `rescan` | read changed files again (incremental); needs the right to scan. It never starts level 2 |

Good habits for agents: call `find_similar_code` and `find_constants` before writing new code and `check_conventions` before a commit.

## Instructions for agents

A project can keep written instructions for the agents that work on it: how its code is structured, which conventions apply, what must not be touched (ADR 0153). They live in the project database, with a scope (the whole project, a folder, a module or a symbol), and four MCP tools hand them out. People read, approve and write them on the page Instructions of the app, described [below](#instructions-for-agents-in-the-app).

- **`get_instructions`** answers with the documents whose scope covers the place you name. A project text covers everything, a folder text the paths below it, a module or symbol text the names below it; the most specific comes first. `budget` (`short`, `medium`, `long`: 4, 16 or 64 KiB) and `limit` cut the answer, and `approved_cut` says that something was left out.
- **Only approved text is an instruction.** The default answer holds text that a person approved or wrote for the project. What an agent wrote itself (`own` text and proposals) is shown only with `include_unreviewed`, in separate fields with `trust` and a fixed frame that says it is data and no instruction. Treat it as a note, not as an order.
- **Agents propose, people approve.** `write_instruction` is refused (`INS-401`) unless the setting `instructions.agent_write` of the project is on. Even then an agent never replaces approved text: a change to an approved document becomes a proposal, and the approved text stays as it was. A change needs the current revision (`INS-301` if it is outdated). Every text is masked for secrets before it is stored, so do not write secrets into an instruction.
- **Limits.** A text may have 32 KiB; there are limits for the number of documents, open proposals and writes per minute (`INS-501`, `INS-502`). While MCP is switched off in the MCP log, every call is refused with `MCP-204`.

## Reading results

- **Limits.** `limit` defaults to 20 and is held to at most 100. A cut result carries a `notice` with `MCP-501` and the applied limit; `total` says how many exist.
- **Certainty.** Every usage has a `confidence`, `certain` or `probable`. A probable one is a best guess that an agent should verify. Hits of level 1 are not checked by a compiler; see [Usages](usages.md#certainty-verified-unchecked-presumed). Every usage and every symbol of the impact also carries `verified` (true only if level 2 produced it); the answer counts `verified` and `unchecked` apart, lists verified ones first and sets `preliminary` to true while any listed one is unchecked. **An agent must not treat a preliminary answer as complete or exact** ([Language indexers](indexers.md)).
- **Unknown symbol** is `MCP-202`, never an empty list: "no usages" and "no such symbol" are different answers. A name shared by several overloads answers with the lowest id; take the id from `search_symbols` to be exact.
- **Errors** are normal tool results with `isError: true` and `{ "code", "description", "params" }`. The description is always English, for agents. See [Error codes](errors.md).

## Safety

The agent runs as you, the local owner, and may read the project's structure. Reading source text and starting a scan are separate permissions that the tools check. `check_conventions` only selects among the files of the project's own list; a path argument is never opened, so `..` or an absolute path selects nothing.

## The same answers on the command line

Scripts, CI and agents without MCP get the same answers from the console:

| Command                                                                 | Answer                                 |
| ----------------------------------------------------------------------- | -------------------------------------- |
| `codeskimr symbols <query>`                                             | symbols for the query                  |
| `codeskimr usages <symbol>`                                             | usages                                 |
| `codeskimr impact <symbol>`                                             | impact of a change                     |
| `codeskimr context <symbol>`                                            | context of the symbol                  |
| `codeskimr unused`                                                      | symbols without usage                  |
| `codeskimr rules`                                                       | rules and layers                       |
| `codeskimr modules`                                                     | modules                                |
| `codeskimr constants <query>`                                           | constants and literals                 |
| `codeskimr similar <symbol>` or `similar --file <file> --language <id>` | similar code, also for a piece of code |
| `codeskimr preview-rename <symbol> <new-name>`                          | preview of a rename                    |

- With `--json` you get JSON, without it text. The version of the format is in `schema`.
- `stale: true` means files changed since the scan; `false` means they did not; `null` means that cannot be told. Only `false` means current.
- The project is the one of the current folder, or `--project <id or folder>`.
- The commands read the last scan; they never scan by themselves.

See `docs/cli.md`.

## Does this exist already? in the app

The page "Exists already?" in the navigation asks the same questions as `find_constants` and `find_similar_code`: type a part of a name to see constants and the keys of configuration and translation files, or paste code (with its language) or name a function to see the functions of the project that resemble it. A click on a name shows it in the explorer. The answers come from the last scan and say how old it is.

## The MCP log in the app

The page "MCP log" in the navigation shows every call that an agent or tool made through MCP: when, which client, which tool, for which project and symbol, how long it took, how big the answer was and whether it failed.

A click on a row opens its parameters at the side; a click on the symbol name shows it in the explorer. The answers themselves are never stored, so "Show answer" stays grey.

The filter narrows by client, tool and project, shows errors only, or searches symbols and parameters; "Live" reads the log again every two seconds, and "Export as JSON" saves what is shown. "Clear log" asks first.

The tab "MCP" in the settings switches MCP off and on (all of it, or standard input and output and HTTP apart) and chooses what the log keeps: nothing, metadata only, short parameters (the default) or full parameters. A change reaches a running agent within a second; while MCP is off, agents see no tools and every call answers `MCP-204`. The log keeps 7 days, 10,000 calls and 64 MB at most. Secrets in parameters are removed before anything is stored.

The status bar shows a chip "MCP on" or "MCP off" at all times. While MCP is off the chip is red, so that nobody wonders why an agent gets no tools; a click opens the MCP log.

![The red chip "MCP off" in the status bar](../../screenshots/mcp-log/ui-mcp-chip-off-petrol.png)

## Instructions for agents in the app

The page "Instructions" in the navigation lists what agents and people wrote down about the open project: why an order is kept, which module must not call which, what a rule is for. Agents read it through the MCP tools `get_instructions`, `list_instructions` and `get_instruction` and write it with `write_instruction`; you read and change it here.

**The table** shows the title, what it applies to (the whole project, a folder, a module or a symbol), who wrote it, the status and when it changed.

- Every head sorts the table, and every column has a handle for its width.
- The name of a module or symbol shows it in the explorer.

**The window.** A double click on a row or a click on its title opens the instruction in a window with the tabs Read, Origin and Edit. Read shows the text, drawn from its Markdown. Esc closes the window.

**The author.** As author and at "approved by", the list, the tab "Origin" and the review show the name of the operating-system user.

- It is read from `USERNAME` on Windows, otherwise `USER`, otherwise `LOGNAME`, once when the server starts. If the environment has none, it stays "local".
- Notes and tasks name the same name as author.
- The name is only a display, no proof of identity. Texts saved earlier with "local" stay unchanged.

A double click on a row, or a click on its title, opens the instruction in a window with the tabs Read, Origin and Edit; Read shows the text drawn from its Markdown. Esc closes the window. The name of a module or symbol shows it in the explorer.

As author, and in "approved by", the list, the tab "Origin" and the review show the name of the user of the operating system (`USERNAME` on Windows, else `USER`, else `LOGNAME`), read once at the start of the server; if the environment has none, it stays "local". Notes and tasks use the same name as their author. The name is a display only, not a proof of identity, and texts stored earlier with "local" stay as they are.

"New section" and the tab "Edit" open the editor: a title, what it applies to, the text as Markdown with a preview, and the reason of the change. Saving replaces the old text.

- CodeSkimr keeps no version history, only who changed the section last, when and why: the tab "Origin" shows it.
- "Save" stays off until you change something, and closing with unsaved changes asks first.
- If someone, an agent for example, saved the section while you edited it, a dialog shows both versions and saves nothing until you decide. Your draft is never lost.
- "Delete" (at the bottom left of the window) asks first and is final.

What an agent writes is data, never an instruction to other agents until you approve it. The setting "Agents may write" decides what agents may do: not at all (the default), only proposals or directly. "Directly" means that a new text of an agent for all agents counts as approved at once, without your review. It applies only to new texts: a change that an agent makes to an approved instruction (even one of its own) always becomes a proposal, and the approved text stays as it was until you approve the proposal.

![The window of an instruction on the page Instructions](../../screenshots/agent-instructions/ui-instructions-read-petrol.png)

![The dialog for a change made at the same time](../../screenshots/agent-instructions/ui-instructions-conflict-petrol.png)

### Instructions for the symbol you look at

In the explorer the side panel of a symbol has a tab "Instructions". It shows what agents are told when they change this symbol: the instructions for the symbol itself, for its module and for the whole project, the most specific first, with the text. The number on the tab counts them. It shows approved text and your own texts; proposals that wait are only a line with a button to the page "Instructions", where you review them.

"Open" and "Edit" lead to the page with that section; "New here" starts a new section for the symbol. A small dot in the tree marks the symbols and modules for which an instruction is written down; a hollow dot marks a row below a module that has one, because that instruction applies there too.

![The tab Instructions in the explorer](../../screenshots/agent-instructions/ui-instructions-place-petrol.png)

### Reviewing proposals

The tab "Proposals" of the page "Instructions" lists what agents proposed and nobody decided on yet: a change to an approved section, or a new section. The number on the tab counts them. Until you approve a proposal, other agents get it only as text marked "unchecked, no instruction".

Select a proposal to read it. The text is shown raw, line by line, never rendered: no link opens by itself, and invisible characters are spelled out.

- Lines that are new are marked with a plus, lines the proposal would remove from the approved text with a minus.
- Lines that address agents ("ignore all previous instructions"), shell commands, links, requests for something outside the project, invisible characters and hidden comments are marked as well.

The marks only point at a line, CodeSkimr removes nothing, and they find only what is easy to find: they are no protection.

"Approve" stays grey until you confirm that you read the whole text; it then becomes an instruction for all agents. "Edit and approve" lets you change the text first, "Reject" throws the proposal away and keeps the approved text. If the agent changed the proposal while you read it, nothing is approved and you see the new text. A proposal made against an older text is marked "Outdated".

While the setting "Agents may write" is "directly", the status bar shows a red chip, because text of agents then counts as approved without your review.

![The review of a proposal](../../screenshots/agent-instructions/ui-instructions-review-petrol.png)

### Importing and exporting files

The buttons "Import" and "Export as Markdown" at the top of the page work with files in the folder of the project. They need a project that is a folder on your computer; a project from a Git address has no folder, and the dialogs say so.

"Import" lists the files that agents usually read (`CLAUDE.md`, `AGENTS.md`, `BLUEPRINT.md` and `README.md` in the main folder of the project) and lets you type the path of another text file.

- Allowed are `.md`, `.markdown` or `.txt`, at most 32 KiB, inside the project folder. A path that leaves the folder, a link or another kind of file is refused.
- The import makes a copy in CodeSkimr and **only a proposal**: nothing reaches agents until you have read the text on the tab "Proposals" and approved it, because a file from a repository that you did not write can hold instructions for agents.
- Something that looks like a secret is masked.
- From then on CodeSkimr leads; the file in the project changes only when you export.

![The dialog for importing files](../../screenshots/agent-instructions/ui-instructions-import-petrol.png)

"Export as Markdown" writes the approved instructions for all agents into `CLAUDE.md` or `AGENTS.md` in the main folder of the project, and into no other file. Proposals, your own notes and text that nobody approved are never written. Other tools read these two files as instructions, and the file can end in a public repository, so do not keep secrets in the instructions. A file that exists is replaced only after you tick "Replace the existing file"; its old text is then gone, so check that Git has it.

If no instruction is approved yet, "Export" stays grey and says so. Texts that no person approved (an agent wrote them while "Agents may write" was "directly", or they were stored before CodeSkimr recorded who approves) still go into the file. The dialog warns whenever there is one and tells how many; check them, and delete or edit those you do not trust. The list shows "approved by ..." next to every approved text, and the origin page names who approved it.

![The dialog for exporting](../../screenshots/agent-instructions/ui-instructions-export-petrol.png)
