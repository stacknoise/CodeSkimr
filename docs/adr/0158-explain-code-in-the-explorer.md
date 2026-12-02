# 0158 – Explain code in the Explorer (flow diagram, AI explanation, pseudocode)

Status: proposed. Labelled `blueprint-change` (a new screen tab, a new command, a new query file per language pack and, in the AI step, an outgoing network connection). The product owner asked for the idea on 2026-11-29 (concept `codeskimr/entscheidungen/code-erklaeren.md` and the mock images in `codeskimr/code-erklaeren/`, both kept with the project files, not in the repository; the mock file is `docs/mocks/CodeExplain.html`), chose "local first, AI afterwards" on a decision card the same day, said on 2026-11-29 that the pseudocode comes only after everything else is done, and asked on 2026-12-02 to start.

## Context

The product owner wants to understand code, above all generated code, without reading every line. CodeSkimr already has the syntax tree of every file (tree-sitter, `languages/<lang>/symbols.scm`), the figures of a symbol (cyclomatic and cognitive complexity) and `explorer.source` for the text of one symbol. Nothing turns the text into something that is quicker to grasp than the text itself.

Three ways were weighed (details and the comparison table are in the concept):

1. **Flow diagram** from the syntax tree: start, steps, branches, loops, return. Offline, instant, deterministic, shows structure but not the business meaning.
2. **AI explanation**: a model explains the method in plain words, including the business meaning. Works for every language, but the source text leaves the device unless the model is local, and the answer can be wrong.
3. **Local pseudocode**: rule-based translation of the syntax tree into short sentences. Offline and deterministic, but rough, and the quality differs a lot per language and idiom.

## Decision

All three are offered as *views* of one tab, the user chooses, and the choice is a setting. They are built in the order below, not at once.

1. **Tab "Explanation".** The explorer shows a tab "Explanation" for every symbol with a body (method, function, constructor). On the left the source with syntax highlighting, on the right the chosen view; lines and nodes are linked (a click marks the counterpart). A view that cannot be used is greyed out with a tooltip that says why (no provider set up, language not covered, a scan is running). Mock 53: `53a` pseudocode, `53b` AI, `53c` flow diagram, `53d` the dialog "Choose view".
2. **Command.** One registry command `symbols.explain`, read-only, permission `read_source` (blueprint 10.1), with title and description keys in `locales/` (de and en). Input: the symbol (id or qualified name, ADR 0099) and `mode` = `flow`, `pseudo` or `ai`. The modes `flow` and `pseudo` need only `read_source`; the mode `ai` needs a right of its own (step 6). Answer: the mode, the language, `stale` (as in ADR 0099) and the result of the mode (for `flow` the graph as nodes and edges with the line range of each node, for `pseudo` the sentences with the line range of each, for `ai` the text, the provider and the detail level). The registry generates the REST endpoint (ADR 0092: nothing only in the UI).
3. **CLI.** `codeskimr explain <symbol> [--mode flow|pseudo|ai] [--project ID|FOLDER] [--json]`; the text output prints the sentences or an indented outline of the graph. `--mode ai` needs the right and the setting of step 6.
4. **Language packs.** The rules live in the pack, not in the core (R-06, no literals in code): `languages/<lang>/flow.scm` names the syntax-tree nodes that are a branch, a loop, an exit, a handler, and `languages/<lang>/explain.toml` (step 7) holds the sentence patterns. Texts of the sentences come from Fluent in `locales/`. A language without these files shows the view greyed out; nothing else changes. First language: C#, because most generated code of the product owner is C#; TypeScript second.
5. **Flow diagram.** The core builds a graph per symbol from the matches of `flow.scm`: start, step (a run of statements is one node), decision, loop, return, exit by exception. A symbol with more than `explain.flow.max_nodes` nodes (new key in `config/default.toml`, default 60) is shown with the inner branches folded; the node shows how many it hides and unfolds on click. The layout is a top-down mode of the existing graph component of the dependency map. Constructs that cannot be drawn exactly (`async` continuations, callbacks, `goto`) are drawn as one step with the line range, never guessed.
6. **AI explanation (own package, own review, `security-sensitive`).** Off by default. Rules, binding for the package:
   - It works only after the user allowed it in the settings (area "Explanation" in the dialog "Parameter") and chose a provider: an API key, or a local model through a local endpoint.
   - **Right.** The mode `ai` needs a new right `explain_ai` (not `read_source`) that the role `remote_client` does not have, so no MCP or REST caller can make the program send source text to a provider with `read_source` alone. The permission to use the mode is given in the UI only: the registry marks the mode with the flag `ui_proof` like ADR 0153, and a test with a restricted principal (S-06) shows that REST without the proof, the console and MCP are refused for `mode=ai` while `flow` and `pseudo` stay open. Blueprint 10.1 gets the right with the package.
   - **Local endpoint.** Only loopback addresses (`127.0.0.0/8`, `::1`, `localhost`) count as "local"; any other host is a remote provider and is treated as such (shown, and the key rules apply).
   - **Answer.** The answer is shown as plain text only (no HTML, `RichText` with http and https links only). The text sent is limited to `explain.ai.max_chars` (new key, default 8000); a longer symbol is refused with an error, not cut.
   - Only the source text of the chosen symbol is sent. Never other files, paths, configuration or the project name. Files the secret scanner marks as sensitive (blueprint 10.1, S-06) are never sent; the view says so.
   - Before the first request per session the view shows what is sent ("source of this method, 9 lines") and to which provider.
   - The key is stored in the operating system key store through `codeskimr_secrets`, never in `ui-settings.json` or the project database (ADR 0103). The canary-secret suite gets a case for it.
   - Answers are cached in the project database per symbol, provider, level and hash of the text, and are dropped when the text changes. The answer is marked "AI, may contain errors".
   - The team version (after 1.0) needs its own decision.
   - New errors: a new family `XPL` ("Explanation of code"; `EXP` is taken by the export, ADR 0090) in `errors/error-codes.toml`, registered with texts in de and en: language not covered, symbol without a body, provider not set up, provider refused or unreachable, text too long.
7. **Pseudocode (last step).** Built after the other steps are done, on the same graph, with sentence patterns per language in `explain.toml`. What a pattern does not cover stays as source text, so the view is never wrong in a silent way. Pseudocode shows structure ("for each line of the order lines"), not business meaning; this is stated in the view.
8. **Settings** (dialog "Parameter", with explanation text, ADR 0103): `explain.mode` (default `flow` until pseudocode exists, then `pseudo`), `explain.flow.max_nodes`, `explain.ai.max_chars`, and the area for the AI provider.

## Consequences

- The blueprint gets the command in 10.1, the CLI line in 10.2 and the tab in the UI chapter with the packages that build them; `docs/cli.md`, `docs/ui.md` and the manual (de and en) follow.
- Every language pack needs two more small files to be covered; a pack without them keeps working.
- The AI step is the first outgoing connection with user code. It is therefore its own work package with the label `security-sensitive`, reviewed by the security role, and it can be dropped without touching steps 1 to 5.
- Work packages, each its own PR, in this order: (1) this ADR with the mock file and the row of mock 53 in `docs/mocks/README.md`; (2) domain: the flow graph and its tests, C# `flow.scm`, golden tests; (3) command, CLI and REST for `mode=flow`; (4) the tab with the flow diagram, the dialog "Choose view" and the settings; (5) TypeScript and further languages in order of the stage-2 languages; (6) the AI explanation (`security-sensitive`, with the errors `XPL`); (7) pseudocode; (8) manual, screenshots and acceptance on a real project.
- Open questions that the product owner may still change (the defaults above apply until he does): first language C# or TypeScript; API key only or also a local model in the first AI package (default: API key first, local model second).
