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

![The tab Set up an agent in the MCP settings](../../screenshots/mcp-log/ui-mcp-agent-setup-petrol.png)

- **Texts to copy:** The tab "Set up an agent" in the settings under "MCP" shows the same texts. On the left, choose a project or enter a folder and switch on "Short tool list" if you want it; on the right, copy each text with its button, one tab for each file. `codeskimr agent-setup --project /path/to/your/project` prints the entry for `.mcp.json`, a section for `CLAUDE.md` and example hooks. Nothing is written; you copy the texts into your own files. With `--tools core` the entry already asks for the short tool list.
- **Shorter tool list:** add `--tools core` to the start command (`codeskimr mcp --project /path --tools core`). The agent then sees only the twelve tools that most conversations use, which saves context; the other tools (for example writing the architecture rules) are neither listed nor callable. Without the option the agent sees all tools.
- **Claude Code:** `claude mcp add codeskimr -- codeskimr mcp --project /path/to/your/project`. With `--scope project` the entry is written to the file `.mcp.json` of the project folder and applies to everyone who works in it; the default is only for you in this folder. `claude mcp list` shows whether the entry is there and starts.
- **Code sessions of the Claude desktop app:** use the user file instead of `claude mcp add` or a project file `.mcp.json`: put the entry from above under `mcpServers` in the file `.claude.json` in the user folder (Windows: `%USERPROFILE%\.claude.json`).
- **Cursor and other agents:** use the same `mcpServers` entry in the configuration file of the agent.

## A new project from the start

The repository exists, but there is no code yet, and the agent should use CodeSkimr from the first line. That works if you set the project up in this order:

1. **Clone the repository** into the folder the agent works in. Give a repository without any commit a README first, or CodeSkimr reports `SRC-202`.
2. **Add that folder as a project** and scan it ([Projects and scanning](projects-and-scan.md)). An empty folder or one with only a README is fine: the scan reports 0 files and stores the first snapshot.
3. **Open "Set up an agent"** (Settings, MCP), choose the project and copy the three texts into `.mcp.json`, `CLAUDE.md` and `.claude/settings.json`.
4. **Fix the architecture early**, for example layers and rules in the `.codeskimr.toml` of the folder ([Layers and rules](rules.md)). While there is no code, CodeSkimr cannot suggest layers yet.
5. **Start the agent.** As soon as it creates files, `snapshot.stale` is `true`; `rescan` or `refresh: "if_stale"` takes them in. New languages need nothing special.

For the agent's work, add the **folder**, not the Git address ([Folder or Git](projects-and-scan.md#folder-or-git-which-kind-of-project-for-what)). A Git project works on CodeSkimr's own clone and sees only what is on the remote. Changes the agent has not pushed from its working folder stay invisible, and `snapshot.stale` is always `null`.

## If the tools do not show up

- An agent reads its MCP entries when a session starts. Start a new session; for Claude Desktop quit the app completely.
- Check the path of the program and, on Windows, the doubled backslashes.
- Check that the project was scanned (`PRJ-201`, `MCP-203`).
- Check the chip in the status bar: while MCP is switched off it says "MCP off" and agents see no tools ([The MCP log in the app](#the-mcp-log-in-the-app)).

## Two ways to connect

|          | stdio (recommended)                          | HTTP at `/mcp`                                                                                                                        |
| -------- | -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Start    | the agent starts `codeskimr mcp` itself      | the running app (`codeskimr serve`) answers at `http://127.0.0.1:7421/mcp`                                                            |
| Projects | one project per entry, no `project` argument | `/mcp/<project id>`: that one project, no `project` argument needed; plain `/mcp`: every call names its project (otherwise `MCP-101`) |
| Access   | the agent runs as you                        | every request needs the installation token as `Authorization: Bearer <token>`                                                         |

With stdio nothing but the protocol is written to standard output; errors go to standard error. HTTP answers are JSON and no session is kept; `Host` and `Origin` are checked first. The project ids are the ones of the project list.

On the address of a project (`http://127.0.0.1:7421/mcp/<project id>`) the tool list is the one of that project and a call that names another project is refused (`MCP-101`). Plain `/mcp` offers reading and checking tools only, never a writing tool; a writing tool is offered only on the address of a project that switched it on.

The token is meant for HTTP clients that send it themselves. Agents that are started from a configuration file use stdio.

## Questions to ask the agent

You do not name tools. Ask in plain words; the agent picks the tool.

| You ask                                                   | The agent uses                        | You get                                                                                                                                    |
| --------------------------------------------------------- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| "Where is `OrderService` defined and what does it offer?" | `search_symbols`, `get_symbol`        | the place, signature, documentation, layer and members                                                                                     |
| "Who calls `OrderService.Submit`?"                        | `find_usages`                         | the calling symbols with file and line and how certain each hit is                                                                         |
| "What breaks if I change the signature of `Submit`?"      | `impact_of_change`, `get_context`     | the symbols, layers and public interfaces a change can reach                                                                               |
| "Is there already a function that formats prices?"        | `find_similar_code`, `find_constants` | similar functions and existing constants, before you write new code                                                                        |
| "Which code is not used any more?"                        | `find_unused`                         | symbols without usage, with the assessment and the reason                                                                                  |
| "Which tests reach `Submit`, and which code has no test?" | `find_tests`                          | the tests that reach a symbol, or the code that no test reaches; not line coverage                                                         |
| "Where in my code does this stack trace lead?"            | `trace_to_code`                       | each frame of the pasted trace with the symbol and line it points to, or why it has none                                                   |
| "Does my change break an architecture rule?"              | `check_rules`, `get_dependencies`     | the violations down to the place in the code                                                                                               |
| "What did the last two snapshots change?"                 | `list_snapshots`, `impact_of_diff`    | removed or changed symbols with their direct usages as a checklist                                                                         |
| "Is my change complete?"                                  | `verify_change`                       | one checklist: usages not adapted, new rule violations, findings, tests that reach the change and which changed symbols need a closer look |
| "What would renaming `Submit` to `Send` hit?"             | `preview_rename`                      | places that use it, name clashes and lines with the old name; nothing is changed                                                           |
| "What must I know before I touch the billing module?"     | `get_instructions`, `get_context`     | the written instructions for that place and everything about the symbol                                                                    |

## An example session

You ask: "I want to make `Submit` async. What do I have to look at?"

1. The agent calls `search_symbols` with `query: "Submit"` and takes the id of `OrderService.Submit`.
2. It calls `get_context` for that id: signature, callers, dependencies and notes in one answer.
3. It calls `find_usages` with `include_tests: true` to see the callers, tests included.
4. It calls `get_instructions` for the path of the file and reads what the project says about it.
5. After the change it calls `check_conventions` and `check_rules`, and the answer tells you what is left to fix.

An answer says which snapshot it is based on (`snapshot.id`, `snapshot.age_seconds`). `snapshot.stale` says whether files changed since that scan: `true` means the answer may describe code that no longer exists (`snapshot.changed_files` names some of the files), `false` means the folder is as the scan saw it, and `null` means that cannot be told, which is never "current". After you changed files, ask the agent to call `rescan` first, or to pass `refresh: "if_stale"` to any reading tool: the tool then scans the changed files before it answers. That needs the permission `scan`; without it the answer stays marked as stale. Long lists cost the agent context: the tools `search_symbols`, `find_usages`, `impact_of_change`, `find_unused`, `find_tests` and `check_conventions` take `detail: "compact"`, which keeps in each item of the lists what is needed to open and judge it (name, path, line, whether level 2 verified it), or `fields` to name exactly what to keep. Counts, `preliminary`, `reliability` and notices are never cut. Their answers also carry `approx_tokens`, the size of the answer in tokens, roughly.

The answers about usages (`find_usages`, `impact_of_change`, `find_unused`) also carry a `reliability` block: for each language whether level 2 checked it (`level2: checked`) or only level 1 guessed (`not_run`, `outdated`, `partly`, `skipped`, `failed`), how many files have syntax errors, and, if nothing was found, a note that this is not proof that nothing uses the symbol. Level 2 is started by you, never by the agent.

Where it helps, an answer ends with `hints`: short notes that name the next useful call, for example to read the next page with `next_offset`, to scan again because files changed, or to call `find_syntax_errors` before trusting an empty answer.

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
| `find_tests`         | which tests reach a symbol (nearest first, with the steps and whether the way is checked), or which code no test reaches or reaches only indirectly; reachability in the call graph, not line coverage                        |
| `trace_to_code`      | maps a pasted stack trace (C# or Java) to the symbols and lines of the scan; the text is not stored and not logged, and nothing is run                                                                                        |
| `find_syntax_errors` | which files the parser read with syntax errors (warning `PRS-103`), with path, language, lines and the first symbol; symbols and usages after the error may be missing there, so check them before you trust "no usage found" |

### Impact and change

| Tool               | Use it to                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `impact_of_change` | which symbols, layers and public interfaces a change can reach                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `impact_of_diff`   | what the difference between two snapshots hits: the removed symbols and those whose signature or visibility changed, with their direct usages in the older snapshot and the ones that were not touched as a checklist; with `since` (`branch:main`, `tag:v1.0`, `release:v1.0.0` or `commit:3fa9c21`) it compares a whole branch with the newest snapshot; it cannot see reflection, strings or other repositories. With `metrics: true` it also lists the objects whose metrics got worse or better (`metrics_level`: `member`, `type` or `module`; `include_tests`).                          |
| `verify_change`    | the check after a change, in one call: scans the changed files if the caller may scan, compares (with `since`: everything since a branch, tag or commit; otherwise) the newest snapshot with the one before and answers a checklist (`snapshot_current`, `usages_adapted`, `critical_reviewed`, `rules_kept`, `conventions_kept`, `tests_reach_changes`, each `done`, `open` or `unknown`) with the usages that no change touched, the new rule violations in the changed files, the findings in the changed symbols and the tests that reach the changed code; it runs no test and no compiler |
| `preview_rename`   | what renaming a symbol would hit, without changing anything: the places that use it, symbols that already have the new name, and lines of the project folder (strings, configuration, documentation) that hold the old name                                                                                                                                                                                                                                                                                                                                                                     |

### Architecture, rules and checks

| Tool                   | Use it to                                                                                                                                                                                                                                                          |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `check_rules`          | the architecture rules of the project with their violations, down to the place in the code; violations that are already in the baseline are marked, only new ones fail the CI                                                                                      |
| `get_dependencies`     | what a symbol, namespace or layer depends on, and whether that breaks the layering                                                                                                                                                                                 |
| `get_architecture`     | the layers and the dependencies between them                                                                                                                                                                                                                       |
| `check_conventions`    | run the convention checks over files of the project                                                                                                                                                                                                                |
| `find_similar_code`    | does this already exist? Give a `symbol` or a `snippet` with its `language`                                                                                                                                                                                        |
| `find_constants`       | find existing constants by name before adding a literal                                                                                                                                                                                                            |
| `find_change_coupling` | pairs of files that changed in the same scans: the paths, the shared scans, the coupling in percent and whether the code connects them. A hint based on scans, not on Git                                                                                          |
| `get_review`           | a review of a change that a person is making: the items that are still to look at, in the order of the review (highest level first when it was made), and which of them changed since the person checked them. Without a review id the reviews with their progress |
| `get_hotspots`         | the files that change often and are complex, ranked, each with its changes, its complexity and whether the complexity rose, fell or stayed. Based on the scans, not on Git                                                                                         |
| `find_reachable`       | the symbols that a symbol reaches over calls, field accesses and the use of types (or the ones that reach it), nearest first, each with its distance and file. It helps to find the other end of `find_path`                                                       |
| `find_patterns`        | the design patterns that the structure of the newest snapshot shows (the 16 patterns of the patterns page): the symbol, its role, its path and the certainty `certain` or `probable`. An approximation, not a quality mark                                         |
| `get_bridges`          | the bridge rules of the project (`[[bridges.rule]]` in `.codeskimr.toml`) and what each one links across languages: contract, number of links and a few examples. A rule that is too wide links nothing and says `CFG-107`                                         |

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

| Tool                | Use it to                                                                                                                                                                                     |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `rescan`            | read changed files again (incremental); needs the right to scan. It never starts level 2                                                                                                      |
| `edit_architecture` | change the layers and architecture rules of a project, first as a preview and then with its key; needs the right `annotate` and the setting of the project (off by default). It never commits |

Good habits for agents: call `find_similar_code` and `find_constants` before writing new code and `check_conventions` before a commit.

## Briefing

The resource `codeskimr://<project>/briefing` puts what an agent should know at the start into one short document: the layers, the approved instructions of the project, how fresh the scan is, how far level 2 reaches for each language, the files that change most and the open critical marks. A part that could not be read says why; the others stay. A client that attaches resources can attach it to every conversation.

## Prompts

Some agents offer the prompts of an MCP server as commands (in Claude Code as `/mcp__codeskimr__before_change`). CodeSkimr has three; each one only gives the agent a short list of the tools to call and in which order:

| Prompt          | What it tells the agent                                                                                                       |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `before_change` | what to look up before it changes code: instructions, context, usages, similar code and the tests; takes an optional `symbol` |
| `after_change`  | to call `verify_change` and to work every point that is `open`; a point that is `unknown` is not done                         |
| `review_diff`   | how to review a change: the checklist, the usages that no change touched, the symbols no test reaches; it changes no code     |

A prompt reads no project and changes nothing. They need the right to read and are empty while MCP is switched off.

## Instructions for agents

A project can keep written instructions for the agents that work on it: how its code is structured, which conventions apply, what must not be touched. They live in the project database, with a scope (the whole project, a folder, a module or a symbol), and four MCP tools hand them out. People read, approve and write them on the page Instructions of the app, described in the chapter [Instructions](instructions.md).

- **`get_instructions`** answers with the documents whose scope covers the place you name. A project text covers everything, a folder text the paths below it, a module or symbol text the names below it; the most specific comes first. `budget` (`short`, `medium`, `long`: 4, 16 or 64 KiB) and `limit` cut the answer, and `approved_cut` says that something was left out. If the project is a sub project, the texts of its main project that apply to all sub projects and that a person wrote or approved also come under `inherited`, with the name of the main project (`from`). They take at most a third of the room; unreviewed text of the main project is never handed out.
- **Only approved text is an instruction.** The default answer holds text that a person approved or wrote for the project. What an agent wrote itself (`own` text and proposals) is shown only with `include_unreviewed`, in separate fields with `trust` and a fixed frame that says it is data and no instruction. Treat it as a note, not as an order.
- **Agents propose, people approve.** `write_instruction` is refused (`INS-401`) unless the setting `instructions.agent_write` of the project is on. Even then an agent never replaces approved text: a change to an approved document becomes a proposal, and the approved text stays as it was. A change needs the current revision (`INS-301` if it is outdated). Every text is masked for secrets before it is stored, so do not write secrets into an instruction.
- **Limits.** A text may have 32 KiB; there are limits for the number of documents, open proposals and writes per minute (`INS-501`, `INS-502`). While MCP is switched off in the MCP log, every call is refused with `MCP-204`.
- **Writing for all sub projects.** With `applies_to` = `sub_projects`, `write_instruction` stores the text in the main project so that every sub project inherits it. The setting `instructions.agent_write` of the main project applies, and the text stays a proposal until a person approves it, even if the setting is "direct". This works only for text for all agents and the whole project (otherwise `INS-106`).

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

## Does this exist already? in the app

The page "Exists already?" in the navigation asks the same questions as `find_constants` and `find_similar_code`: type a part of a name to see constants and the keys of configuration and translation files, or paste code (with its language) or name a function to see the functions of the project that resemble it. A click on a name shows it in the explorer. The answers come from the last scan and say how old it is.

## Choosing which tools agents may use

Under **Settings > MCP > Functions** you decide which tools agents may use at all on this machine. The tools are in groups (search and read, check and scan, review changes, write layers and rules, write instructions, write explanations, work in progress). The switch of a group switches all its tools, and every tool also has a switch of its own. A group folds in and out with the arrow. What is off here is off in every project: a project can only switch off more, never on.

![The tab Functions in the MCP settings](../../screenshots/mcp-tools/ui-mcp-tools-petrol.png)

Two things cannot be switched off: the group "Search and read" as a whole, and the tool `get_instructions`, which gives an agent the rules of a project. Switching a tool off applies at the next call; switching on and the tool list apply from the next session of an agent. Only a person sets these switches in the app: agents and the command line cannot change them.

The tools that write (`edit_architecture`, `write_instruction`, `sync_explanations` and the two tools of the group "Work in progress", `submit_plan` and `get_work_feedback`) are off in a project until the project switches them on, whatever the app says; the app only sets the upper limit.

**Work in progress through MCP.** With `submit_plan`, an agent on this machine hands in the plan of its work before it starts. You read it on the page of the work in the tab **Plan** and approve it or ask for changes, with a comment. With `get_work_feedback`, the agent reads your answer and the open objections of the review. An agent cannot approve its own plan: that is possible in the app only. If it hands in a new plan, the decision starts again, also after an approval. The tools exist only if the group is switched on in the app and in the project, the project follows its branches and the agent has the right to annotate. The plan is text of the agent: the app shows it as plain text only, limited to `work.plan_chars` characters (4000), and takes at most `work.plan_writes_per_hour` (6) plans per work and hour.

### Refining the tools for one project

In the settings of a project, the tab **MCP** shows the same groups and tools. A project can only take away what the app allows: what the app switched off is grey and cannot be changed here. A project without values of its own follows the app, and **Reset to the values of the app** takes its own values away again. **Open the settings of the app** leads to the tab Functions.

![The tab MCP in the settings of a project](../../screenshots/mcp-tools/ui-mcp-tools-project-petrol.png)

Below the switches, a list shows the tool list that an agent gets: one row for each group (on, partly, off because of the app, off because of the project), the number of tools and about how many characters the list has. Every client reads this list once per session, so a smaller list leaves more room for the work. In the settings of the app the list shows at most what any project can get.

![The tool list of a project](../../screenshots/mcp-tools/ui-mcp-tools-preview-petrol.png)

The tools that write are off in a project until it switches them on. If you switched on the older setting of such a tool for the project (architecture, instructions or explanations), that counts as the project's "on" until you set the tool here. A tool that is on here but whose older setting is still off carries the note "Older switch off" and is not offered to agents yet. An agent sees the tools of the project it calls: with the address `/mcp/<project>` or with `--project`, never those of another project.

The console shows which tools are on with `codeskimr mcp-functions get`, for the app or, with `--project`, for one project. It only reads; the switches are set in the app.

## The MCP log in the app

The page "MCP log" in the navigation shows every call that an agent or tool made through MCP: when, which client (name and version in their own columns; the version is what follows the last space if it starts with a digit, otherwise it stays empty), which tool, for which project and symbol, how long it took, how big the answer was and whether it failed. If the agent names no project, the log shows the project the MCP server really used, that is its default project (for example the one from `--project` or the working folder), also for tools that need no project; older entries stay empty.

A click on the tool name of a row opens the details of the call and its parameters in a window (Esc or "Close" closes it); a click on the symbol name shows it in the explorer. If a call failed, the window also names the reason: the words the server gave for the error, with every text in quotes or backticks left out and no control characters, so a value or a name you or an agent typed is not kept. The answers themselves are in the log only if the switch "Keep answers" of the MCP settings was on when the call started. Then "Show answer" shows the text in the window; otherwise the button stays grey and says why.

The filter narrows by client (the name only), version, tool and project, shows errors only, or searches symbols and parameters; "Live" reads the log again every two seconds, and "Export as JSON" saves what is shown. "Clear log" asks first.

The tab "Usage" on the same page adds the calls up. It shows how many calls and sessions there are, how many calls failed, how big the answers were (and about how many tokens that is), how big the tool list is that every client reads once per session, a table of the tools with their counts and sizes, the tools that nobody called, and the newest sessions. A session is the run of calls of one client for one project with no pause longer than 5 minutes. The filter above narrows by client and tool or keeps only the failed calls. The console shows the same figures with `codeskimr mcp-stats`, and under a tool with failed calls it names the reason of the newest failure; the page shows only counts and sizes, never a symbol, a parameter or an answer text. Each table scrolls on its own: it shows five rows, and its head stays in place while you scroll.

| Question                                      | Where you read it                                     |
| --------------------------------------------- | ----------------------------------------------------- |
| How much do agents use the tools?             | "Calls" and "Sessions"                                |
| Which tools do they use, which never?         | the table of tools and "Tools that were never called" |
| How much does the tool list cost per session? | "Tool list"                                           |
| Do some answers get too big?                  | "Answer (median)" and "Answer (95 %)"                 |

The tab "MCP" in the settings has two tabs, "Set up MCP" and "Set up an agent" (see above). "Set up MCP" switches MCP off and on (all of it, or standard input and output and HTTP apart) and chooses what the log keeps: nothing, metadata only, short parameters (the default) or full parameters. A change reaches a running agent within a second; while MCP is off, agents see no tools and every call answers `MCP-204`. By default the log keeps 7 days, 10,000 calls and 64 MB at most; the values are shown under "Retention" and can be changed under Settings, Parameters in the section "MCP log" (`mcp_log.keep_days`, `mcp_log.keep_count`, `mcp_log.keep_mb`). A change counts at once and shows under "Retention". A value given at the start with `--set mcp_log.…` is not seen by the running pruning; it reads the configuration files and the values saved in the app. Secrets in parameters are removed before anything is stored. The switch "Keep answers" (off by default) makes the log also keep the text of the answers of new calls, cut at 16 KB and without secrets. Answers can contain source code and make the log larger, so CodeSkimr asks before it is switched on. Calls that are already in the log do not get an answer afterwards. Everyone who may read source text (everyone who has the token) can read the stored answers. "Clear log" deletes the answers with the calls; switching off does not delete them, they go with their calls after the set time, at too many calls or at too much text (default 7 days, 10,000 calls, 64 MB). The answers count in the text.

The status bar shows a chip "MCP on" or "MCP off" at all times. While MCP is off the chip is red, so that nobody wonders why an agent gets no tools; a click opens the MCP log.

![The red chip "MCP off" in the status bar](../../screenshots/mcp-log/ui-mcp-chip-off-petrol.png)
