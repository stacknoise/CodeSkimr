# 0188 – Agents write layers and architecture rules through MCP

Status: accepted (the product owner chose MCP as the way and agreed the storage on 2026-12-06, and chose the three setting values on a decision card the same day). Label `blueprint-change` and `security-sensitive` (the second MCP tool that writes, and the first one that writes into the source folder). Follow-up of ADR 0112 (rules and layers in the project file, written by the UI), ADR 0153 (setting that stands in for a right, text of agents is data) and ADR 0131 (MCP call log and switch).

## Context

Layers (`[[layers]]`) and architecture rules (`[rules]`, `[[rules.forbid]]`, `[[rules.public_api]]`, `may_use` of a layer) live in `.codeskimr.toml` in the project folder. The rule editor and the layer editor of the UI write them (`layers.set`, `rules.set`, ADR 0112). An agent that learns the architecture of a project today has to edit that file by hand, without a check of its input, and can damage comments or other tables. The product owner wants the agent to do this through an MCP tool instead (decision of 2026-12-06), with its own permission, and to commit the result itself.

Two facts shape the design. First, every MCP call runs as the local owner and CodeSkimr cannot tell two agents apart (ADR 0153), so a "right" of a role does not exist; the protection is a **setting of the project** that the UI sets. Second, rules are the thing that makes CI red: an agent that wants a green build can **loosen** them (delete a `forbid` rule, widen `may_use`, switch cycles off). That must be visible and, if the owner wants, impossible.

## Decision

1. **Storage does not change.** Layers and rules stay in `.codeskimr.toml` of the project folder and so stay versioned in the repository. Only the writer changes. A Git project has no folder on this machine and answers `PRJ-101`, as `layers.set` does.
2. **CodeSkimr writes, CodeSkimr never commits.** The tool changes the file in the working folder and does nothing else: no `git` call, no staging, no commit, no push. The change shows up in Git as an unsaved change. The agent commits it, normally in the same commit or pull request as the work it belongs to. This keeps the promise "reads only, no Git access" of blueprint 12 and lets a person see the exact diff and discard it. The tool description says so.
3. **One new tool, `edit_architecture`** (right `annotate`, like `write_instruction`; the tool list stays small). Parameters: `project?`, `layers?` (the whole list of layers, each with `name`, `namespaces`, `may_use?`), `rules?` (`cycles`, `forbid`, `public_api`, the shapes of `rules.set`), `apply?` (default `false`) and `digest?`. A section that is left out is not touched. Layers and rules are given as a whole, the same way the UI gives them, so one validation path serves both (`with_layers`, `with_layer_limits`, `with_rules`, the same limit `MAX_RULES_PER_CALL`).
4. **Preview first, enforced by the tool.** Without `apply: true` the answer is the preview and nothing is written: the layers and rules as they are now, as they would be, a list of changes (added, removed, changed), the list of **weakening** changes (below), the unified diff of the file text and a `digest` (BLAKE3 over the project, the version of the file now and the text that would be written). With `apply: true` the call must carry that `digest`; if the file changed in between or the input differs, nothing is written and the answer is a conflict (`CFG-106`). So an agent writes exactly what it saw, and the answer after the write is the same as the preview.
5. **What is written.** Only the `layers` array and the `rules` tables, and only the one that the call names. Everything else in the file is kept as it is. **Comments and blank lines outside the replaced tables stay. Comments inside a replaced table do not**, because the tables are written anew (the UI does the same, ADR 0112); the preview diff shows that, and the tool description says it. The file is replaced atomically (new file beside it, renamed over it), under the process-wide lock of the project files, a link is never followed, and a text over `PROJECT_FILE_MAX_BYTES` is refused (as in ADR 0112).
6. **The setting `architecture.agent_write`** per project with the values `off` (default), `strengthen` and `full`. It is kept in the catalog like `instructions.agent_write` and `mcp_state`, cannot be set by the project file or by MCP, and is changed only through a command of the UI with the proof of the UI (ADR 0153). `off`: the tool answers with the code "not allowed" (the preview too, so an agent learns that early). `strengthen`: the write is refused if the preview lists any weakening change; adding layers, adding rules and narrowing `may_use` are allowed. `full`: weakening changes are written, and are marked in the answer and in the log. The setting is shown in the status bar when it is not `off`, like the switch of ADR 0131.
7. **Weakening changes** (computed on the parsed state before and after, not on the text): a `forbid` or `public_api` rule is removed or its `from`/`to`/inside list is narrowed; `cycles` goes from `deny` to `off`; a layer is removed; `may_use` of a layer is widened or removed (no list means no limit); the namespaces of a layer shrink. A rule that is only reworded without a change of meaning is not weakening. The test lists each case.
8. **Input is data.** Names, namespaces and rule texts pass the same validators as in the UI; control characters and invisible formatting characters (ADR 0153, package 8) are refused; there is no free text field, so nothing in the answer is an instruction. The file text that the tool answers is shown as data in a field of its own.
9. **Logged.** Every call, preview or apply, is in the MCP log (ADR 0131) with `params_full` as for any tool; an apply also writes the changes list and the digest. The log passes the redaction as always. The switch of ADR 0131 (`MCP-204`) applies first. The order of the guards: switch, setting, project and folder, validation, weakening check, digest, write.
10. **Rate and size.** At most `ARCHITECTURE_WRITES_PER_MINUTE` writes per minute and project (an agent in a loop does not rewrite the file endlessly), and at most `MAX_RULES_PER_CALL` rules and `MAX_LAYERS_PER_CALL` layers per call.
11. **After the write.** The scan results do not change by themselves (rules are judged by `check_rules` on the next call and by the next scan; ADR 0112). The answer of an apply says which tools reflect the change at once (`check_rules`, `check_conventions`) and that `rescan` is not needed.
12. **UI.** The setting appears on the page of the project settings (Scan or Agents; the place is chosen in package 2) with a warning text for `full`. The rule editor and the layer editor are unchanged; they read the file as before. A change written by an agent is picked up by the file version (`CFG-106` for an editor that was open), so a person who edits at the same time loses nothing.

## Options not chosen

- **Project database instead of the file.** Then the rules would not be in the repository, not reviewable in a pull request and not shared by a clone. Rejected by the product owner.
- **The agent edits the file itself.** What happens today: no validation, no log, no setting that can say no.
- **CodeSkimr commits.** It would need Git write access and a token; rejected (blueprint 12, "no Git access").
- **Two tools (`set_layers`, `set_rules`).** Two more entries in a list that is capped (concept: at most 17); one tool with two sections is enough.
- **A role instead of a setting.** There is none over MCP until personal tokens exist (ADR 0019).

## Changes to the blueprint (rule 9)

Package 1 (label `blueprint-change`): 10.4 (the tool table gets `edit_architecture`; "read-only by default; `rescan`, `write_instruction` and `edit_architecture` are the tools with a side effect"), 10.1 (the setting `architecture.agent_write` and the command of the UI that sets it), blueprint 12 (the project file `.codeskimr.toml` is written also on the request of an agent, only with the setting on, never committed) and S-06 (tests: setting `off` refuses the tool; the setting command is not reachable over MCP, console or REST without the proof). `docs/mcp.md`, `docs/rules.md` and `docs/server.md` get a section.

## Error codes

New codes in `errors/error-codes.toml`, with German and English text: not allowed (setting `off`), weakening not allowed (setting `strengthen`), digest missing or not matching, too many writes, too many layers or rules. `PRJ-101`, `CFG-101`, `CFG-102`, `CFG-104` and `CFG-106` are reused.

## Security review

Label `security-sensitive` for the implementation. Cases: the tool refuses with the setting `off` and writes nothing; `strengthen` refuses each weakening change of point 7; the setting command is refused over MCP, the console and REST without the proof; an apply without the digest or with an old one writes nothing; a symlink at `.codeskimr.toml` is never followed; a file over the limit is refused; the file outside the two replaced sections is byte-identical after a write; no Git process is started (test with the folder as a Git repository: no new commit, no change of the index); a secret canary in a layer name does not appear in the log; invisible characters in names are refused.

## Work packages

1. Application: the port, the setting in the catalog (migration), the command of the UI with proof, the weakening check, the error codes, the blueprint changes (no tool yet).
2. MCP tool `edit_architecture` with preview, digest and write, the log entry, tests of the protocol, `docs/mcp.md`.
3. UI: the setting with the warning and the status bar chip, texts in `locales/`, the manual page.
