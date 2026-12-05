# Explaining code in the Explorer (ADR 0158)

The flow diagram of one function, method or constructor, as data. The command line (`codeskimr explain`, see `docs/cli.md`) and the tab "Explanation" (a later package) show it.

## The command `symbols.explain`

Registry command, read-only, permission `read_source` (it hands out source text), offered by REST like every command (ADR 0092). **No MCP tool** (decision of 2026-12-02, ADR 0158): AI agents read the code themselves.

Input: `project`, the symbol as `symbol` (id) or `name` (qualified name; the one with the lowest id if several have it) and `mode`. Only `flow` exists so far and it is the default; `pseudo` and `ai` follow with their own packages and are refused until then.

Answer: `mode`, `symbol`, `name`, `kind`, `language`, `stale`, `path`, `first_line` and `last_line` (counted from 1), `lines` (the code of the symbol, at most 100,000 lines, `truncated` says if it is longer), `tokens` (the colour runs of `lines`, as in `explorer.source`) and `flow`:

- `nodes`: `kind` (`start`, `step`, `decision`, `loop`, `guard`, `return`, `throw`, `end`) and the lines of the node in the file, `first_line` and `last_line` (`null` for `start` and `end`). The first node is the start, the last is the end.
- `edges`: `from` and `to` (indexes into `nodes`) and `kind` (`next`, `yes`, `no`, `case`, `handler`, `back`).
- `max_nodes`: `explain.flow.max_nodes` (60). From this many nodes on a screen folds the inner branches; the answer always holds the whole graph.

The code is read from the project folder as it is now, the symbol comes from the newest scan. `stale` is `true` if the file of the symbol changed since that scan (its content hash differs from the one the scan stored), so the lines and the diagram may not fit the symbol any more; `false` if not; `null` if that cannot be told (the scan holds no hash of the file or the file cannot be hashed). It is the check of ADR 0099 for the one file, not for the whole project.

## Errors

- `XPL-201` (`symbol_has_no_body`): the symbol is not a function, method or constructor, or the project is a Git source.
- `XPL-202` (`language_not_covered`): the language pack has no `flow.scm` (so far C#, TypeScript, TSX, JavaScript, Rust, Java and Python), or the code cannot be read into a flow.
- `XPL-301` (`file_changed_since_scan`): the file changed since the scan and the lines of the symbol no longer hold a body (a file that changed but still has the body gives `stale: true` and a diagram). A new scan helps.
- `XPL-501` (`file_too_long_to_explain`): the file has more than 100000 lines.
- `SRC-201`, `PRJ-201`, `MCP-203`, `MCP-202` and `AUTH-401` as for `explorer.source`; `MCP-101` for input that names no symbol.

## Setting

`explain.flow.max_nodes` in `config/default.toml` (positive). It is editable in the dialog "Parameter" (table `explain`, counts from the next start of the program, ADR 0118).

## The AI explanation (ADR 0187)

The command `symbols.explain_ai` has an AI provider explain one function, method or constructor. It is the only place in the program where source text leaves the machine, so it is narrow:

- **Off by default.** Nothing is sent until `explain.ai.enabled` is `true` and a provider is chosen (`explain.ai.provider`: `anthropic` or `local`). Without the switch the command answers `XPL-401`, without a provider `XPL-402`. The switch and the limits cannot be changed through the dialog "Parameter"; they are set in the configuration file of the user (the screen for them follows). The project file `.codeskimr.toml` is never read for `explain.ai`.
- **Only the UI.** The command is not read-only, needs the right `explain_ai` (held by the page in the browser and the owner at the terminal, never by an MCP channel) and the proof that the call comes from the UI. Over the console, MCP, or REST without the proof it answers `API-402`.
- **Only one symbol.** What is sent is the source text of the one symbol and the name of its language. No path, no project name, no other file. A text longer than `explain.ai.max_chars` (8000) is refused with `XPL-502`, never cut. A text that looks like it holds a secret (the masking of the log would change it) is refused with `XPL-403`; this is a safety net for well-known token and key shapes and no guarantee that no secret is in the text.
- **Preview.** Input `send` is `false` by default. Then nothing is sent, and the answer says the provider, the number of `lines` and `chars` that would be sent and a `digest`. With `send: true` and the `digest` as `confirm` the text is sent and the answer holds `text` and `model`; without it, or if the text changed since, nothing is sent (`XPL-404`). Every send writes one log line without the text.
- **Anthropic.** `explain.ai.provider = "anthropic"` asks the API of Anthropic with the model `explain.ai.anthropic_model`. The API key is read from the key store of the system under the credential name `explain-ai-anthropic`; it is never in a file, an error or a log line. A missing key is `XPL-402`.
- **Local model.** `explain.ai.provider = "local"` asks `explain.ai.local_endpoint` (default `http://127.0.0.1:11434`, the address of Ollama) with the model `explain.ai.local_model`. The endpoint speaks the chat form of the OpenAI API (`/v1/chat/completions`). Only a loopback address (`127.0.0.1`, `::1`, `localhost`) counts as local; any other host is refused with `XPL-402`.
- **Failures.** The provider does not answer in `explain.ai.timeout_seconds`, is overloaded or broken: `XPL-601` (try again). It refuses, for example a wrong key or an unknown model, or answers without text: `XPL-602`.

Input: `project`, `symbol` or `name` as for `symbols.explain`, `level` (`simple`, the default, or `precise`), `answer_language` (`en`, the default, or `de`), `send` and `confirm`.
