# 0217 – The shortest call path between two symbols (mock 88)

Status: accepted (the product owner chose "Pfad zwischen Symbolen" from the analysis concept on 2026-12-10 and accepted this ADR as proposed on a decision card the same day). Label `blueprint-change`: it adds a command, a CLI command, an MCP tool and a view.

## Context

"How does the controller reach the payment client?" The sequence diagram (ADR 0197) and `find_usages` with a depth start at one symbol and fan out. Nothing answers "from A to B". The index already holds every reference of kind call with its place, its confidence (certain or probable) and whether level 2 checked it, so a path is a search over edges that exist. CodeSkimr reads no Git history and runs no code; the answer is only as good as the references.

## Decision

1. **The command `symbols.path`** (permission `read`, read only) takes the project, the start symbol, the target symbol, the depth (default 8, at most 12, fixed constants, not settings), whether test code counts (default no), and the number of paths wanted (default 3, at most 5). It answers with the paths, shortest first, and the numbers the screen says (`found`, `depth_reached`, `cut`). It reads only the index, never source text, so it needs no `read_source`.
2. **The search.** A breadth first search over outgoing references of kind call, in the newest snapshot. Equal length is ordered by the number of presumed steps (fewer first), then by name, so the answer is the same on every run. An alternative is a further simple path (no symbol twice) of the same length or longer, found by the same search; paths that share the shortest one's whole set of symbols are not repeated. A fixed limit of index reads bounds the work; the answer says when the limit cut the search and then says "not searched to the end" instead of "no path".
3. **Presumed steps are followed**, unlike in the sequence diagram, because the question is reachability. Every candidate of a presumed call (RES-301, interface, same name) is an edge. Each step carries the chips of ADR 0171: "Checked" (a certain reference, or one level 2 produced) or "Presumed" with the reason. **A path is as certain as its weakest step**: the path is "checked" only if every step is; one presumed step makes the path "presumed". The side panel names the other candidates of a presumed step ("alternative").
4. **What is not an edge.** Type use, imports, inheritance and references from tests (unless the switch is on) are not calls. Reflection, dependency injection by configuration, events and calls through strings form no edge. **"No path found" never means "no path at run time"**; the view and the manual say so and name the depth that was searched.
5. **The row of a path** shows the steps, the length, the certainty, the layers it crosses (the layer of each symbol, as ADR 0171 and the layer rules know them) and the bridge it uses if a step is a bridge (ADR 0126). Each step holds file, line of the call and the caller's name, and links into the explorer by the symbol name only (as everywhere).
6. **Channels (principle "console equals UI").** The command is in the registry, so REST has it. CLI: `codeskimr path <project> --from <symbol> --to <symbol> [--depth N] [--tests] [--paths N] [--json]`. MCP: one tool `find_path` (read permission, same limits, no own state). Texts in German and English.
7. **The screen** follows mock 88 with two differences, on purpose. (a) It is a tab "Path" of the screen "Dependencies" and an action "Path from here" and "Path to here" in the explorer that fills one end; it is **not** a new entry in the sidebar, because the order of the sidebar was fixed by the product owner (2026-12-03). (b) "Show as sequence diagram" does not call `symbols.sequence`: the page hands the steps of the chosen path to the existing pure layout function of the sequence view (ADR 0197 point 6), so only the calls of the path are drawn, with the same dashed and warn style for presumed arrows. "Check with level 2" is greyed out with the tooltip that names why (level 2 not available or already checked), as other unavailable actions are.
8. **Not part of it:** a path across several projects, data flow, a path found by running code, a change of code from the screen.

## Consequences

- A new use case in `application` (the search is a pure function over a port that lists outgoing calls, testable with a fake), a descriptor, CLI and MCP adapters, web tab, texts in `locales/`, error codes in `errors/error-codes.toml` only if a new one is needed (an unknown symbol or an unknown end uses the existing codes).
- Cost: `depth × fan-out` index reads, bounded by the limit. A hub symbol as start can reach the limit; the screen says so.
- Packages: (1) use case, command, CLI, MCP with tests; (2) web tab, explorer actions, hand-over to the sequence view; (3) manual `docs/explain.md` and `docs/mcp.md`, CLI doc.
- The manual says in one table what the chips mean and what a missing path does not mean.
