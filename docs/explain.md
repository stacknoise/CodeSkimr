# Explaining code in the Explorer (ADR 0158)

Package 3: the flow diagram of one function, method or constructor, as data. The tab "Explanation" (package 4) and the command line (`codeskimr explain`) show it.

## The command `symbols.explain`

Registry command, read-only, permission `read_source` (it hands out source text), offered by REST like every command (ADR 0092). **No MCP tool** (decision of 2026-12-02, ADR 0158): AI agents read the code themselves.

Input: `project`, the symbol as `symbol` (id) or `name` (qualified name; the one with the lowest id if several have it) and `mode`. Only `flow` exists so far and it is the default; `pseudo` and `ai` follow with their own packages and are refused until then.

Answer: `mode`, `symbol`, `name`, `kind`, `language`, `path`, `first_line` and `last_line` (counted from 1), `lines` (the code of the symbol, at most 400 lines, `truncated` says if it is longer), `tokens` (the colour runs of `lines`, as in `explorer.source`) and `flow`:

- `nodes`: `kind` (`start`, `step`, `decision`, `loop`, `guard`, `return`, `throw`, `end`) and the lines of the node in the file, `first_line` and `last_line` (`null` for `start` and `end`). The first node is the start, the last is the end.
- `edges`: `from` and `to` (indexes into `nodes`) and `kind` (`next`, `yes`, `no`, `case`, `handler`, `back`).
- `max_nodes`: `explain.flow.max_nodes` (60). From this many nodes on a screen folds the inner branches; the answer always holds the whole graph.

The code is read from the project folder as it is now, the symbol comes from the newest scan.

## Errors

- `XPL-201` (`symbol_has_no_body`): the symbol is not a function, method or constructor, or the project is a Git source.
- `XPL-202` (`language_not_covered`): the language pack has no `flow.scm` (so far only C#), or the code cannot be read into a flow.
- `SRC-201`, `PRJ-201`, `MCP-203`, `MCP-202` and `AUTH-401` as for `explorer.source`; `MCP-101` for input that names no symbol.

## Setting

`explain.flow.max_nodes` in `config/default.toml` (positive). Making it editable in the dialog "Parameter" comes with the tab (package 4).
