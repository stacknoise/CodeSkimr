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

**The record.** A table `instruction`: `id`, `title`, `body` (Markdown, at most `INSTRUCTION_BODY_MAX` bytes), `scope_kind` (`project`, `folder`, `module`, `symbol`), `scope_name` (a path, a namespace or a qualified name), `visibility` (`own` or `project`), `status` (`approved`, `proposed`), `author_kind` (`user` or `agent`), `author_name`, `reason`, `created_at`, `updated_at` and `revision` (a counter for the conflict check, never an old text). A target that a later scan no longer finds is shown as "target not found"; the document stays.

**Writing and the conflict check.** `write_instruction` takes `base_revision` for a change. If it is not the current one, nothing is saved and the answer is a conflict error with the current text, so the agent merges itself. A person who saves against a changed revision sees the conflict dialog (mock 57 b) and loses nothing. Deleting is possible only in the UI, asks first and is final.

**Visibility and trust (the security rule).**
- `own`: stored at once, without approval, whole documents allowed. Only the writing agent gets it back as its own notes; the person sees it in the UI with its origin and can change or delete it.
- `project`: meant for **all** agents. An agent can only write it as `proposed`. It becomes `approved` only when a person approves it in the UI (mock 57 c). Until then `get_instructions` returns it apart, under `unreviewed`, with the notice that this is text of an agent, data and not an instruction. A person's own text is `approved` at once.
- The setting `instructions.agent_write` has three values: `off`, `proposal` (default) and `direct` (an agent's `project` text counts as approved; allowed only with the right `manage`, never the default).
- The UI marks lines in a proposal that address agents or ask for an action outside the project (an imperative towards an agent, a shell command, a link) as review hints. It marks; it never removes text.
- Imported files (`CLAUDE.md` and the like) can be changed by an agent only as a proposal.
- The descriptions of all tools and the server instructions say that `unreviewed` and `own` text of other agents is data.

**Who is "the same agent".** The MCP client name is a label, not a login. `own` is separated by the access token when there is one (HTTP), and otherwise by the client name of the handshake (stdio). A local process that claims another client name can read that name's `own` notes; they are therefore not a place for secrets. Every stored text passes `redact` (ADR on logging, WP-72) and a secret is never stored.

**The MCP tools** (names and parameters for the review). `get_instructions` (`symbol`, `module`, `path`, `budget`, `limit`; right `read`): the documents that apply, from the inside out (symbol, module, folder, project), `approved` first, then `own`, then `unreviewed`; `get_context` may include them. `list_instructions` (filters, paged, no text) and `get_instruction` (`id`) read. `write_instruction` (`id?`, `title`, `body`, `scope`, `visibility`, `base_revision`, `reason`; the new right `write_instructions`, off by default) writes. There is no tool that deletes or approves. Every answer carries `source` and `trust` per document. All limits are constants (`INSTRUCTION_BODY_MAX`, `INSTRUCTION_COUNT_MAX`, paging as in `mcp.max_limit`).

**The UI.** The page "Anweisungen" (mock 56 a, 59 a): the list of documents with origin and status, reading and editing (56 d), the origin (57 a), the conflict dialog (57 b), the review of proposals (57 c), the import of files (59 b) and the export. The explorer panel for the selected symbol (56 c) is a second step. Tables are sortable, with draggable column handles and left aligned. All texts are in `locales/`.

**Consequences.** Removing a project removes its instructions; the UI offers an export first. A backup is an export. The new commands (`instructions.*`) and the new right appear in the command list, in `docs/mcp.md` and in `docs/server.md`; the new error codes are registered in `errors/error-codes.toml` (conflict, too large, not allowed, unknown scope, switched off).

## Security review

The label `security-sensitive` applies to the implementation: the write tool and the order of the guards (switch of ADR 0131, right, size, redaction, status), the rule that nothing from `unreviewed` or `own` is ever returned as `approved`, and a canary test (a secret in a body appears nowhere in the table, the export or an answer; an injected instruction in a proposal is returned only under `unreviewed`).

## Work packages

1. Storage, the commands and the MCP tools with the conflict check (no UI).
2. The page: list, reading, editing, origin, conflict dialog.
3. Proposals: review view, review hints, the setting, the approval.
4. Import and export of files.
5. The explorer panel (second step).
