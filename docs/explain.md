# Explaining code in the Explorer (ADR 0158)

The flow diagram of one function, method or constructor, as data. The command line (`codeskimr explain`, see `docs/cli.md`) and the tab "Explanation" (a later package) show it.

## The command `symbols.explain`

Registry command, read-only, permission `read_source` (it hands out source text), offered by REST like every command (ADR 0092). **No MCP tool** (decision of 2026-12-02, ADR 0158): AI agents read the code themselves.

Input: `project`, the symbol as `symbol` (id) or `name` (qualified name; the one with the lowest id if several have it) and `mode`. `flow` is the default. `code` answers with the code alone and an empty `flow`, for a language without a `flow.scm` (the flow mode answers `XPL-202` there); the AI explanation needs only the code, so the UI asks for `code` after `XPL-202` and the view stays usable. The mode `pseudo` does not exist (ADR 0158 step 7): pseudocode is an output of the AI explanation.

Answer: `mode`, `symbol`, `name`, `kind`, `language`, `stale`, `path`, `first_line` and `last_line` (counted from 1), `lines` (the code of the symbol, at most 100,000 lines, `truncated` says if it is longer), `tokens` (the colour runs of `lines`, as in `explorer.source`) and `flow`:

- `nodes`: `kind` (`start`, `step`, `decision`, `loop`, `guard`, `return`, `throw`, `end`) and the lines of the node in the file, `first_line` and `last_line` (`null` for `start` and `end`). The first node is the start, the last is the end.
- `edges`: `from` and `to` (indexes into `nodes`) and `kind` (`next`, `yes`, `no`, `case`, `handler`, `back`).
- `max_nodes`: `explain.flow.max_nodes` (60). From this many nodes on a screen folds the inner branches; the answer always holds the whole graph.

The code is read from the project folder as it is now, the symbol comes from the newest scan. `stale` is `true` if the file of the symbol changed since that scan (its content hash differs from the one the scan stored), so the lines and the diagram may not fit the symbol any more; `false` if not; `null` if that cannot be told (the scan holds no hash of the file or the file cannot be hashed). It is the check of ADR 0099 for the one file, not for the whole project.

## Errors

- `XPL-201` (`symbol_has_no_body`): the flow diagram, the sequence or the pseudocode is asked for a symbol that is not a function, method or constructor (or the symbol is of no explainable kind).
- `XPL-203` (`source_not_on_machine`): the project is a Git source, whose code is not in a folder on this machine, so no explanation can read it. The explorer greys out the flow diagram for a type or a declaration, with a tooltip.
- `XPL-202` (`language_not_covered`): the language pack has no `flow.scm` (so far C#, TypeScript, TSX, JavaScript, Rust, Java, Kotlin, Go, PHP, C, C++ and Python), or the code cannot be read into a flow.
- `XPL-301` (`file_changed_since_scan`): the file changed since the scan and the lines of the symbol no longer hold a body (a file that changed but still has the body gives `stale: true` and a diagram). A new scan helps.
- `XPL-501` (`file_too_long_to_explain`): the file has more than 100000 lines.
- `SRC-201`, `PRJ-201`, `MCP-203`, `MCP-202` and `AUTH-401` as for `explorer.source`; `MCP-101` for input that names no symbol.

## Setting

`explain.flow.max_nodes` in `config/default.toml` (positive). It is editable in the dialog "Parameter" (table `explain`, counts from the next start of the program, ADR 0118).

## The AI explanation (ADR 0187)

The command `symbols.explain_ai` has an AI provider explain one symbol: a function, method or constructor, a type (class, interface, trait, record, struct, enum, union) or a declaration without a body (property, field, constant, event, enum member, type alias); a namespace and a module are refused with `XPL-201` (ADR 0228). It is the only place in the program where source text leaves the machine, so it is narrow:

- **Off by default.** Nothing is sent until `explain.ai.enabled` is `true` and a provider is chosen (`explain.ai.provider`: `anthropic` or `local`). Without the switch the command answers `XPL-401`, without a provider `XPL-402`. The settings tab "AI explanation" sets the switch, the provider, the models and the address of the local model; it saves them in `explain-ai.json` in the data folder, over the configuration. The limits (`max_chars`, `timeout_seconds`) and the keys of `explain.ai` cannot be changed through the dialog "Parameter". The project file `.codeskimr.toml` is never read for `explain.ai`.
- **Only the UI.** The command is not read-only, needs the right `explain_ai` (held by the page in the browser and the owner at the terminal, never by an MCP channel) and the proof that the call comes from the UI. Over the console, MCP, or REST without the proof it answers `API-402`.
- **Only one symbol.** What is sent is the source text of the one symbol and the name of its language. No path, no project name, no other file. A text longer than `explain.ai.max_chars` (8000) is refused with `XPL-502`, never cut. A text that looks like it holds a secret (the masking of the log would change it) is refused with `XPL-403`; this is a safety net for well-known token and key shapes and no guarantee that no secret is in the text.
- **Preview.** Input `send` is `false` by default. Then nothing is sent, and the answer says the provider, the number of `lines` and `chars` that would be sent and a `digest`. With `send: true` and the `digest` as `confirm` the text is sent and the answer holds `text` and `model`; without it, or if the text changed since, nothing is sent (`XPL-404`). Every send writes one log line without the text.
- **Anthropic.** `explain.ai.provider = "anthropic"` asks the API of Anthropic with the model `explain.ai.anthropic_model`. The API key is read from the key store of the system under the credential name `explain-ai-anthropic`; it is never in a file, an error or a log line. A missing key is `XPL-402`.
- **Local model.** `explain.ai.provider = "local"` asks `explain.ai.local_endpoint` (default `http://127.0.0.1:11434`, the address of Ollama) with the model `explain.ai.local_model`. The endpoint speaks the chat form of the OpenAI API (`/v1/chat/completions`). Only a loopback address (`127.0.0.1`, `::1`, `localhost`) counts as local; any other host is refused with `XPL-402`.
- **Failures.** The provider does not answer in `explain.ai.timeout_seconds`, is overloaded or broken: `XPL-601` (try again). It refuses, for example a wrong key or an unknown model, or answers without text: `XPL-602`. A model that uses up `explain.ai.max_output_tokens` before it wrote an answer (a reasoning model spends the tokens on its thoughts first; LM Studio and llama.cpp send them as `reasoning_content`, some models write them between `<think>` and `</think>`) gets its own code, `XPL-603`: raise `explain.ai.max_output_tokens` in the configuration file. The thoughts are never shown.

Input: `project`, `symbol` or `name` as for `symbols.explain`, `level` (`simple`, the default, or `precise`), `answer_language` (`en`, the default, or `de`), `output` (`explanation`, the default, or `pseudocode`), `send` and `confirm`.

**Types and declarations (ADR 0228).** For a type the text that is sent is the type itself; if it is longer than `explain.ai.max_chars` it is an outline (its first line and the first line of each direct member, no bodies) and the answer says `text_form: "outline"` (else `"whole"`). If the outline is still too long the symbol is refused (`XPL-502`). The instruction depends on the subject: `config/prompts/explanation.txt` (body), `explanation-type.txt` and `explanation-declaration.txt`. `symbols.explain` in the mode `code` also takes these kinds (the mode `flow` and the sequence stay for functions, methods and constructors), and the output `pseudocode` of a type or declaration is refused with `XPL-201`.

**Output `pseudocode`.** The model gets the lines of the symbol with their number in the file in front (`12: if (x) {`) and answers a list of entries with `first_line`, `last_line` and `text`. The prompts of both outputs are the files `config/prompts/explanation.txt` and `config/prompts/pseudocode.txt`. The answer holds `output` and, for the pseudocode, `pseudocode`: a list of `{first_line, last_line, text}`. A range that is reversed or not inside the symbol is answered as `null` for both lines, so the entry is shown without a link and never marks code of another place. An answer that is not such a list is `XPL-602` and is not kept; so is one with a negative or too large line number, with more than 2000 entries or with a sentence of more than 1000 characters (a range that is only outside the symbol just loses its link). The text that is sent, its size limit, the secret check and the preview are the same as for the explanation (they count over the numbered text).

## The screen that sets it up (ADR 0187, mock 77 A)

The tab "AI explanation" of the settings holds the switch, the provider (Anthropic or local), the model names, the address of the local model and the API key. Five commands serve it: `explain_ai.status` (says `ready`, `key_stored`, `cached_answers` and the choices, never the key; it needs the right `explain_ai` and no proof of the UI, ADR 0190), `explain_ai.save`, `explain_ai.key_set`, `explain_ai.key_delete` and `explain_ai.cache_clear`. The four that change something need the right `explain_ai` and the proof of the UI (`API-402` without it). `save` refuses a local address that is not a loopback address or a name that is empty (`API-101`); `key_set` stores the key in the key store under `explain-ai-anthropic` and answers with the status only. The view "AI explanation" in the Explorer is chosen in the dialog "Choose view" and is greyed out until `ready` is `true`; it asks for the preview on opening and sends only on the button "Send" with the `digest` of that preview.

## Kept answers (ADR 0190)

An explanation is kept per symbol, provider, model, level, language of the answer, output and hash of the text that was sent. The same call that confirms the digest of the preview gets the kept answer with `cached: true` and `sent: false`, and nothing goes out; a changed text, level or language is another key. `refresh: true` in the input asks the provider again and replaces the kept answer. The answers are kept in the file of the project (the table `explain_answers`, ADR 0212): only answers (which can quote parts of the code), the model name, the name and path of the symbol and a digest of its text, never the text that was sent, at most 500 answers per project and none longer than 20 000 characters; the limits hold inside the write. They go with the project when it is removed. The file `explain-ai-cache.json` of the older storage is deleted at the first start after the update and not imported. `explain_ai.cache_clear` forgets the answers of every project, and the old file if it is still there (a file that cannot be removed is an error, `APP-201`).

## Sequence diagram (`symbols.sequence`, ADR 0197)

The calls a symbol makes, as data for the tab "Sequence" of the explorer. Input: `project`, `symbol` (id), `depth` (default 3, at most 6; 0 means the default) and `presumed` (default true: also list the calls the resolver is not sure about). Permission `read`, read only; it reads the usage index only, no source text. The project is resolved like for `usages.query` (the newest snapshot of the project).

Answer: `snapshot`, `start` (the symbol, as a place with `id`, `qualified_name`, `kind`, `layer`), `depth` (the depth used), `participants` (`key`, `name`, `module`: one per class or module that owns a called symbol, in order of first appearance; the owner of the start symbol is first), `calls` and `cut`. A call has `number` (from 1, the order of the diagram), `depth` (1 for a call of the start symbol), `from` and `to` (indexes into `participants`), `caller` and `callee` (places), `path` and `line` (counted from 1), `confidence` (`certain` or `probable`), `verified` (level 2 checked it) and `candidates` (the other symbols a presumed call may go to; empty for a certain call). `cut` counts the calls that are missing: those beyond the limit of 200 calls and the references that the usage index left out of a symbol with more than 500 of them.

The calls come in the order of the code (line and column), depth first: the calls of a callee follow directly after the call to it, one level deeper. Only a certain call is followed further; a presumed call is listed with its candidates and not followed. A symbol already on the path is called once more but not expanded. A symbol that is no function, method or constructor is refused with `XPL-201`. There is no MCP tool.

The frames of the picture (loops and branches) are not part of this answer: the page reads `symbols.explain` for every function in the picture (at most 24) and frames the calls on the lines of its loops and the two ways of its branches (ADR 0197). Without the right `read_source` or for a function without a flow, there is no frame.

## Call path (`symbols.path`, ADR 0217)

The shortest chain of calls between two symbols, as data for the page "Path". Input: `project`, `from` and `to` (symbol ids), `depth` (default 8, at most 12; 0 means the default), `paths` (default 3, at most 5; 0 means the default) and `include_tests` (default false). Permission `read`, read only; it reads the usage index only. The same search is the CLI command `path` and the MCP tool `find_path` (see `docs/cli.md`, `docs/mcp.md`).

Answer: `snapshot`, `from` and `to` (places), `depth` (the depth searched), `routes` (shortest first) and `cut` (a limit stopped the search). A route has `length`, `confidence` (`certain` only if every step is), `presumed_steps`, `layers` and `steps`; a step has `caller`, `callee`, `path`, `line`, `kind` (`call`, `read`, `write` or `type_use`: a path follows calls, reads and writes of fields and the use of types, ADR 0217), `confidence`, `verified` and the other `alternatives` of a presumed call. The page hands the steps of the chosen route to the pure layout of the sequence diagram (`path/model.ts`), so only the calls of the path are drawn.

### Symbols a path can start from or lead to (`symbols.path_reach`, ADR 0217)

Input: `project`, `symbol`, `way` (`forward`: the symbol is the start and the answer lists what it reaches; `backward`: it is the target and the answer lists what reaches it), `depth` (as above) and `include_tests`. Permission `read`, read only. Answer: `snapshot`, `depth`, `symbols` (nearest first, at most 300; each with `id`, `name`, `qualified_name`, `kind`, `path`, `parent`, `distance` and `confidence`, `certain` only if every step of the shortest path is) and `cut` (a limit stopped the search or cut the list). The tab "Path" lists them while one end is missing, and the dialog "Choose" of the tab offers only them.

## The wait, the running request and the list of jobs (ADR 0199)

`explain.ai.timeout_seconds` (default 60) is the longest the program waits without any data from the provider (ADR 0200): the provider is asked to send the answer in parts, every part starts the wait again, and a server that sends nothing until the answer is whole is waited for in one piece, as before. The tab "AI explanation" saves a value of 5 to 3600 seconds in `explain-ai.json` (`timeout_seconds`; a file without it keeps the value of the configuration); the dialog "Parameter" still cannot change it, and the project file is never read for it.

`explain.ai.max_output_tokens` (default 4096, raised from 1024 because a model that thinks first spends tokens on its thoughts) is the most tokens one answer may have. The tab saves a value of 256 to 32000 in `explain-ai.json` (`max_output_tokens`) the same way, with the same locks.

At most two requests to the provider run at the same time (a request holds a worker of the server while it waits); a third one is refused with `XPL-604` (try again). A request for the same text as one that runs is not a new one: it answers with `running_since_ms`.

A request that runs is held in a list of the running requests under the same key as its kept answer, so a second call for the same text, provider, model, level and language does not start another request: `symbols.explain_ai` answers with `running_since_ms` (milliseconds since the Unix epoch) and no text, and the page asks for the preview again until the answer is there. The preview of `symbols.explain_ai` also carries a kept answer (`cached: true`, `sent: false`), so a page that opens finds it at once. While a request runs it is a job of the kind `ai_explain` in the list of the panel "Background processes"; it cannot be stopped there, because a request that is under way cannot be taken back.

## The answer in parts (ADR 0200)

The provider is asked to send the explanation as it writes it (`stream`): Anthropic as server-sent events, a local model in the chat form of the `OpenAI` API. The command `symbols.explain_ai` still answers once, when the explanation is complete; meanwhile the page looks at the preview of the same request every second and gets `partial_text`, the text so far (at most 256 KiB, never kept, never an answer). Three limits hold for every answer: no data for `explain.ai.timeout_seconds` gives it up (the wait counts from the sending of the request, so it also covers the time a model needs before its first word) (`XPL-601`, also when the connection ends before the provider said it was done), no answer is read beyond 4 MiB of data, and none takes longer than one hour; the last two end the reading with the text that is there, marked as cut off. A request that is given up is closed at once. Only a complete answer is kept; a part and a cut-off answer never are. A server that does not stream (it answers with plain JSON) is read as before.

## Search in the kept explanations (ADR 0212)

`search.query` takes the inputs `explanations` (default off) and `explanation_language` (`de` or `en`, default `en`; the screen sends the language of the app). With them, the answer holds the list `explanations` with the kept answers of the searched project (or of every project with `all_projects`) that hold the words, best first, at most 20 per project. A hit has the project, the qualified name and path of the symbol, the output (`explanation` or `pseudocode`), the language, a `snippet` and `outdated`.

- **Right.** It needs the right `explain_ai` (the owner's browser). For every other caller (MCP channels, readers, tokens without it) the answer is the same as for a search that did not ask: no list, no count, no error, and the index is not asked.
- **Words.** Every word the user types is quoted as a phrase, so there is no operator, no column filter and no `NEAR`; at most 8 words and 200 characters count. The standard tokenizer ignores case and diacritics; there is no stemming, and only answers in the asked language are found.
- **Snippet.** Plain text, never markup. The hit words sit between the characters U+0001 and U+0002; an answer cannot carry them, because the store replaces them with a space.
- **Outdated.** `outdated` is `true` if the text of the symbol differs from the text the answer was asked for (a digest over output and text, kept with the answer), `false` if it is the same and `null` if the symbol cannot be read now (for example a name that exists twice).
- **Storage.** The index `explain_answers_fts` lies in the file of the project beside the table. Forgetting, replacing and making room overwrite the deleted text and merge the index; the log is cut after the write.

