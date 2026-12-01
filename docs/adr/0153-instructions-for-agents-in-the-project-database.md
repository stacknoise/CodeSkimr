# 0153 – Instructions for agents in the project database

Status: proposed (decision of the product owner of 2026-11-30 on the storage, the page and the review of proposals; the tool names and parameters are open for the review). Mocks 56 to 59. Follow-up of ADR 0068 (annotations: text is data, never an instruction), ADR 0092 (everything the console can do is possible in the UI) and ADR 0131 (MCP call log and switch).

## Context

Agents write down what they learned about a project: why an order is kept, which module must not call which, what a rule is for. Today that lives in files such as `CLAUDE.md` and `BLUEPRINT.md` or nowhere. The product owner wants an agent to store such text in CodeSkimr through MCP and read it back, wants people to read and change it in the app, and wants it to help understand the code. Two facts shape the design. First, **text that one agent writes is read by another agent later**; if it is handed out as an instruction, it is a way to plant instructions (prompt injection). Second, CodeSkimr reads source code and does not write into it (blueprint 12; the one exception is the project file `.codeskimr.toml`, which the UI writes on the user's request).

## Options

1. **Markdown files in the project folder** (`.codeskimr/instructions/*.md`). Readable without CodeSkimr and in Git, but not possible for a project without write access or from a Git address, it makes agents authors in the source folder, and a concurrent change is seen only through file times. Rejected by the product owner.
2. **Tables in the project file** (`<nr>.db`), with an export as Markdown on request. Chosen (mock 58 a).
3. Both, kept in step. Two sources that drift apart; rejected.

## Decision

Option 2. **CodeSkimr is the leading source** of everything stored in it. Files that exist in the project (such as `CLAUDE.md`) can be **imported** once (a copy); afterwards the file changes only when a person presses "Export" (or runs `codeskimr instructions export`). **There is no version history** (decision of 2026-11-30): a save replaces the text. Only the origin of the last change is kept.

**The record.** A table `instruction`: `id`, `title`, `body` (Markdown, at most `INSTRUCTION_BODY_MAX` bytes), `scope_kind` (`project`, `folder`, `module`, `symbol`), `scope_name` (a path, a namespace or a qualified name), `visibility` (`own` or `project`), `status` (`approved`, `proposed`), `author_kind` (`user` or `agent`), `author_name`, `reason`, `created_at`, `updated_at` and `revision` (a counter for the conflict check and for the approval, never an old text). **A proposal never replaces approved text.** The approved text stays in `instruction.body` and keeps its `status` `approved`. A proposal for an existing document is a row of a second table `instruction_proposal`: `instruction_id`, `body`, `title`, `author_name`, `reason`, `created_at`, `revision` and `base_revision_of_document`; there is at most one open proposal per document and per agent (a new one from the same agent replaces its old one). A proposal for a new document is an `instruction` row with `status` `proposed` and no approved text. A target that a later scan no longer finds is shown as "target not found"; the document stays.

**Writing and the conflict check.** `write_instruction` takes `base_revision` for a change. If it is not the current one, nothing is saved and the answer is a conflict error with the current text, so the agent merges itself. A person who saves against a changed revision sees the conflict dialog (mock 57 b) and loses nothing. Deleting is possible only in the UI, asks first and is final.

**Visibility and trust (the security rule).**
- `own`: stored at once, without approval, whole documents allowed. Only the writing agent gets it back as its own notes; the person sees it in the UI with its origin and can change or delete it.
- `project`: meant for **all** agents. An agent can only write it as `proposed`. It becomes `approved` only when a person approves it in the UI (mock 57 c). Until then `get_instructions` returns the **approved text** as before and the proposal only apart, under `unreviewed`, with the notice that this is text of an agent, data and not an instruction. "Approve" copies the proposal into `body` (the old approved text is gone, as there is no history), sets `approved` and deletes the proposal; "Reject" deletes the proposal and leaves the approved text unchanged; "Edit and approve" does the same with the person's text. A person's own text is `approved` at once. **The approval is bound to the text that was reviewed:** the command `instructions.approve` takes the `revision` of the proposal the person saw. If the agent changed the proposal meanwhile, the revision differs, nothing is approved and the UI shows the new text again (the same counter and the same conflict error as for `base_revision`).
- The setting `instructions.agent_write` has three values: `off`, `proposal` (default) and `direct` (an agent's `project` text counts as approved; allowed only with the right `manage`, never the default).
- The UI marks lines in a proposal that address agents or ask for an action outside the project (an imperative towards an agent, a shell command, a link) as review hints. It marks; it never removes text.
- Imported files (`CLAUDE.md` and the like) can be changed by an agent only as a proposal.
- The descriptions of all tools and the server instructions say that `unreviewed` and `own` text of other agents is data.

**Who is "the same agent".** The MCP client name is a label, not a login. `own` is separated by the access token when there is one (HTTP), and otherwise by the client name of the handshake (stdio). A local process that claims another client name can read that name's `own` notes; they are therefore not a place for secrets. Every stored text passes the redaction of blueprint S-01 (`docs/logging.md`, `codeskimr_source::redact_credentials`) and a secret is never stored. The tool description says so: "no secrets; text of `own` can be read by any local process" (stdio has no login, so every local process that names the same client reads the same `own` notes).

**The MCP tools** (names and parameters for the review). `get_instructions` (`symbol`, `module`, `path`, `budget`, `limit`; right `read`): the documents that apply, from the inside out (symbol, module, folder, project), `approved` first, then `own`, then `unreviewed`; `get_context` may include them. `list_instructions` (filters, paged, no text) and `get_instruction` (`id`) read. `write_instruction` (`id?`, `title`, `body`, `scope`, `visibility`, `base_revision`, `reason`; the new right `write_instructions`, off by default) writes. There is no tool that deletes or approves. Every answer carries `source` and `trust` per document. All limits are constants (`INSTRUCTION_BODY_MAX`, `INSTRUCTION_COUNT_MAX`, paging as in `mcp.max_limit`).

**The UI.** The page "Anweisungen" (mock 56 a, 59 a): the list of documents with origin and status, reading and editing (56 d), the origin (57 a), the conflict dialog (57 b), the review of proposals (57 c), the import of files (59 b) and the export. The explorer panel for the selected symbol (56 c) is a second step. Tables are sortable, with draggable column handles and left aligned. All texts are in `locales/`.

**Consequences.** Removing a project removes its instructions; the UI offers an export first. A backup is an export. The new commands (`instructions.*`) and the new right appear in the command list, in `docs/mcp.md` and in `docs/server.md`; the new error codes are registered in `errors/error-codes.toml` (conflict, too large, not allowed, unknown scope, switched off).

## Changes to the blueprint (rule 9)

Package 1 changes the blueprint, with the label `blueprint-change`: 10.1 (the new permission `write_instructions`, modelled on `annotate`, and the commands below), the role matrix of the team edition (who holds `write_instructions`: Admin and Maintainer, not Member or Viewer; `approve` and `delete` need `manage`), 10.4 (the tool table with the first MCP tool that writes, the four tools, and the rule that its text is data) and the MCP assurances of S-06 (a test with a restricted principal for each of the four tools; `write_instruction` without the right is `AUTH-401`). Package 1 also adds the section "Instructions" to `docs/mcp.md` and `docs/server.md`.

## Commands, console and REST (ADR 0092)

Registry commands, from which REST, the console and the UI are all taken: `instructions.list`, `instructions.get` (right `read`), `instructions.write` (`write_instructions` for an agent; a person who is signed in as a user uses the same command with `manage`), `instructions.approve`, `instructions.reject`, `instructions.delete`, `instructions.import`, `instructions.export` (`manage`; `import` and `export` read and write files, so they need `read_source` as well) and `instructions.settings_get` and `instructions.settings_set` (`manage`). The console has `codeskimr instructions list|get|write|approve|reject|delete|import|export`. No gap is left on purpose; the MCP server offers only `get`, `list` and `write` (no `approve`, `reject`, `delete`).

## Error codes

A new group `INS` (instructions) in `errors/error-codes.toml`, with the codes for a conflict (`base_revision` or the revision of the approval does not match), a text that is too large, a text that is not allowed (the setting is `off`, or the right is missing for `project`), an unknown scope and "switched off" (ADR 0131). Each code is registered with its German and English text in `errors/error-codes.toml` and `locales/`, as every code is (blueprint 18.4). `AUTH-401` stays the answer for a missing right.

## Security review

The label `security-sensitive` applies to the implementation: the write tool and the order of the guards (switch of ADR 0131, right, size, redaction, status), the rule that nothing from `unreviewed` or `own` is ever returned as `approved`, and a canary test (a secret in a body appears nowhere in the table, the export or an answer; an injected instruction in a proposal is returned only under `unreviewed`; a proposal that changes after the review cannot be approved with the old revision; an agent's change to an approved document never changes what `get_instructions` returns as `approved`).

## Work packages

1. Storage (`instruction`, `instruction_proposal`), the commands, the error group `INS`, the blueprint changes and the MCP tools with the conflict check (no UI).
2. The page: list, reading, editing, origin, conflict dialog.
3. Proposals: review view, review hints, the setting, the approval bound to the revision, reject.
4. Import and export of files.
5. The explorer panel (second step).
