# 0317 – An agent on this PC hands in its plan and reads the objections through two MCP tools in a group that is off by default

Status: accepted (the product owner chose the way "plan and way back through MCP" on a decision card on 2027-01-01 and accepted this ADR on a second card on 2027-01-01). Label `blueprint-change`, `security-sensitive`. Works out package 7 of ADR 0315 and follows ADR 0295 (switches for MCP tools), ADR 0241 (size of the tool list) and ADR 0316 (switch per project).

## Context

ADR 0315 gives a person a review of the work of an agent. Two things are missing for an agent that runs on the same PC as CodeSkimr and can call its MCP server:

1. **The plan before the work** (mock 166): the agent says what it is going to do, the person approves or asks for changes, and only then the agent works.
2. **The way back**: what the person objected to in the review (ADR 0315 package 5) should reach the agent without the person pasting text. ADR 0315 named a task annotation (ADR 0068) for this; the product owner chose MCP instead.

Two limits frame it. The tool list of the MCP server is near its cap (ADR 0241: test limit 70,000 characters, 68,500 measured at the last count), and a tool that writes is a risk of its own (ADR 0295: writing tools are off until a person switches them on). Every text an agent writes is foreign input.

## Decision

1. **Two tools, one new group.** `submit_plan` writes the plan of a work and `get_work_feedback` reads the answer of the person. Both belong to a new group "Work in progress" in the switches of ADR 0295 (app level and project level, every tool with its own switch). **The group is off** in the app and in every project **until a person switches it on in the UI**, as the three writing groups are; the app level never passes its value on (ADR 0295, point 4). A project also needs `work.follow` (ADR 0316). Reading and writing are both in the group, so an agent that may not write cannot read either.
2. **`submit_plan`** takes `plan` (text, at most `work.plan_chars` characters, default 4,000) and optionally `branch`. The project is the one of the endpoint (`/mcp/<project>`, ADR 0295 point 6). The work is found by the branch name; CodeSkimr does not know the branch an agent is on, so the argument is required unless the project has exactly one followed work in the phase "plan". It sets the phase to "plan", stores the text as the plan of that work and the state "waiting for the person", and answers with the state. `branch` is foreign text too (at most 200 characters, cleaned like the task file, never logged). A second call replaces the plan, raises the version of the plan by one and starts waiting again, **also after an approval**: an earlier approval never holds for a newer plan, and `get_work_feedback` says `changed_after_approval` for it. At most `work.plan_writes_per_hour` (default 6) calls per work and hour; the counter is kept in the catalog (`instruction_state`, key `work:plan_writes:<id>`, hour window), then the `WRK-` error "too many".
3. **`get_work_feedback`** takes the same `branch` and answers: the state of the plan (`waiting`, `approved`, `changes_requested`), the comment of the person on it, and the open objections of the review of the work in the form of the text to copy of ADR 0315 (kind from the fixed list, the reason the person typed, names of the foreign branch inside marked quotes, cut and counted as there). It is a read of what the person decided, not of what any agent wrote.
4. **The person decides only through the UI command.** Approving the plan, asking for changes and their comment are a command of the UI (`work.plan_decide`, right `annotate`), **not** an MCP tool and not offered to the MCP principals: an agent cannot approve its own plan **through MCP**. **The decision is bound to the version of the plan:** the UI sends the version it showed, and a decision for another version is refused (`WRK-` error "plan changed"), so a second agent cannot swap the text while the person reads and get an approval for text that was never seen. **The limit is the channel, as in ADR 0316:** `remote_client` holds the right `annotate` like the browser, so whoever can read the installation token reaches the HTTP commands and could call `work.plan_decide`. This ADR does not claim more than ADR 0295 does (no protection against an agent that reads the files of the user); it only keeps the decision out of the tool list. A tool of the agent cannot change the phase of a work beyond "plan", cannot write objections and cannot change any setting.
5. **Storage without a migration.** Plan text, version, state and comment are kept in the catalog `instruction_state` under the keys `work:plan:<id>`, `work:plan_version:<id>`, `work:plan_state:<id>` and `work:plan_comment:<id>`, like the "seen" mark of ADR 0315 package 4. A dropped or ended work loses them with the other marks of the sweep.
6. **The plan is foreign text.** It is cleaned like the task file (control characters, invisible format characters, ADR 0315), cut at the limit, shown only as plain text in the tab "Plan" of the page of a work, never put into a prompt of the explanation feature, never into the text to copy except as a marked quote, and **never written to the MCP log, to the log of the program or to an error message** (as the answer of `trace_to_code`, ADR 0311: the log keeps only the length after the tool name).
7. **Limits and errors.** A new error family in the group `WRK` (plan too long, too many plan writes, no work for this branch, work not followed) with texts in `de` and `en`, registered before use. The tools check the right `annotate` of the principal like `write_explanations`; a client without it does not see them.

## The size of the tool list

Two tools take about 2,500 characters. The tool list would then pass the limit of 70,000 characters of ADR 0241 although the group is off. **Decision: the guard measures the list that a client gets with the default switches** (the groups that are on by default) **and keeps 70,000 for it; the full list of all groups gets its own, looser guard of 75,000 characters**, raised only with a reason in the pull request. The looser guard is a loosening of ADR 0241 (which limited the full list) and is decided here: the full list is 68,500 + about 2,500 = about 71,000 characters, 75,000 leaves room for a tool or two while the default selection, which agents read, stays at 70,000. The build adds a short addendum to ADR 0241 and ADR 0295 that points here. The tool list of the default selection does not grow, so an agent that does not use the feature pays nothing; the preview of the sizes in the settings (ADR 0295) shows both. This matches what other servers with many tools do: switchable toolsets that are partly off by default, and clients that load the definitions of tools only when they are needed (read by the coordinator session in a web search on 2027-01-01, not checked again here).

## Options not taken

- **Task annotation as the way back** (ADR 0315): needs no tool, but the agent has to look the annotations up by itself and the plan has no place. Not taken, the product owner chose MCP.
- **Tools that appear on demand** (list changes during the session): clients handle `list_changed` unevenly (ADR 0241, option 3).
- **Approving through the agent's tool with a code that the person pastes:** more steps, and it makes the agent a party of its own approval. Not taken.

## Consequences

- An agent that is allowed may hand in a plan and poll the answer; it sees nothing of a work of another project and nothing unless a person switched the group on.
- The person has one more tab, "Plan", on the page of a work; the phase "plan" of ADR 0315 gets content.
- The guard of the tool list gets a second limit; the reason is in this ADR.
- `get_work_feedback` answers for the named branch only when `branch` is given; without it, for the one followed work in the phase "plan". An agent may still ask for any branch of the same project and read what the person wrote there: the content is the person's own words and the quoted names of the project, inside the same project and the same switch.
- A second agent on the same PC could write a plan for the branch of another agent (the branch name is self-reported, as `clientInfo.name` is, ADR 0295). It changes only text that waits for the person, cannot approve and shows no secret; the page shows the time of the last plan write and the person sees a plan they do not expect.

## Not done

- Approval, objecting or any setting through an MCP tool.
- Writing into the repository or the branch (concept package 6, own ADR).
- Agents in the cloud (they cannot reach the MCP server of the PC; they keep the text to copy).
- Recognising the agent by its name or client (ADR 0295).
