# 0237 – MCP prompts name the calls before and after a change

Status: accepted (concept `agenten-optimum-konzept.md`, idea 9, wave B; the product owner asked on 2026-12-15 for the four waves one after the other, and `verify_change` (ADR 0235) was chosen as a tool of its own so that the prompts only name it). Label `blueprint-change` (a new kind of MCP object in blueprint section 10.4).

## Context

An agent that works with CodeSkimr has to know which tools exist and in which order they help: look up before a change, `verify_change` after it, review a change. The tool descriptions say what each tool does, not the order. MCP has a standard object for this, the prompt, which a client may show as a command (Claude Code: `/mcp__codeskimr__before_change`). CodeSkimr offers none today.

## Options

1. **Leave it** to the instructions for agents (ADR 0153) that a project writes itself. Works, but every project writes the same text.
2. **Three fixed prompts** from the language packs (chosen). One text per step of the work, the same for every project.
3. **Prompts built from the project** (its layers, its rules, its instructions). More helpful, but it reads project data and can be wrong; the instructions already cover it through `get_instructions`.

## Decision (option 2)

1. **Three prompts**, announced by the capability `prompts`: `before_change` (optional argument `symbol`), `after_change` and `review_diff`. They name the tools in the order to call them, say what `stale`, `preliminary` and `unknown` mean, and say that an empty list is no proof. `after_change` and `review_diff` name `verify_change` (ADR 0235); `review_diff` changes no code.
2. **The texts are Fluent messages** (`mcp-prompt-*`, `locales/en/mcp.ftl` and `locales/de/mcp.ftl`), announced in English like the tool descriptions (`TEXT_LANGUAGE`). A missing text is `I18N-201` when the server is built.
3. **No project data and no tool call.** A prompt answer is the text, plus for `before_change` a second message `Symbol to change: <symbol>` when the caller gave one. The `symbol` is not looked up and not interpreted. It is the caller's own text and is put in a message of its own, never into the instruction text. It must be a string of 1 to 200 characters (constant `PROMPT_SYMBOL_MAX_CHARS`) without a control character, so that it cannot add a line of instructions; anything else, and any argument the prompt does not take, is `MCP-101`.
4. **Same rules as the tools.** The right `read` is needed: without it `prompts/list` is empty and `prompts/get` answers a known and an unknown name alike (ADR 0044). While the MCP switch is off the list is empty and `prompts/get` fails with `MCP-204` (ADR 0131).
5. **Not in the MCP log.** The log lists calls of tools and reads of resources, which touch project data and cost time (ADR 0131). A prompt does neither; the calls that the agent makes after it are in the log, so the evaluation of wave C still sees whether prompts are used.
6. **No new error code.**

## Consequences

- An agent that runs `/before_change` and `/after_change` follows the order without reading the tool descriptions, so `verify_change` is used more often.
- The texts name tools and fields; a rename of one needs the text changed with it. A reviewer of a rename searches the locale files for the old name.
- Nothing here can change a file or start a scan: a prompt is text.
- Risk: a text can be read as an order that overrides the project's own instructions. The text says "follow the instructions an owner approved", and the instructions of the project come first.
