# 0217 – The shortest call path between two symbols (mock 88)

Status: accepted (the product owner chose "Pfad zwischen Symbolen" from the analysis concept on 2026-12-10 and accepted this ADR as proposed on a decision card the same day). Label `blueprint-change`: it adds a command, a CLI command, an MCP tool and a view.

## Context

"How does the controller reach the payment client?" The sequence diagram (ADR 0197) and `find_usages` with a depth start at one symbol and fan out. Nothing answers "from A to B". The index already holds every reference of kind call with its place, its confidence (certain or probable) and whether level 2 checked it, so a path is a search over edges that exist. CodeSkimr reads no Git history and runs no code; the answer is only as good as the references.

## Decision

1. **The command `symbols.path`** (permission `read`, read only) takes the project, the start symbol, the target symbol, the depth (default 8, at most 12, fixed constants, not settings), whether test code counts (default no), and the number of paths wanted (default 3, at most 5). It answers with the paths, shortest first, and the numbers the screen says (`depth`, the depth that was searched, and `cut`). A depth of 0 or none means the default in the command and on the console; the MCP tool refuses 0, as `find_usages` does. It reads only the index, never source text, so it needs no `read_source`.
2. **The search.** A breadth first search over outgoing references of kind call, in the newest snapshot. Equal length is ordered by the number of presumed steps (fewer first), then by name, so the answer is the same on every run. An alternative is a further simple path (no symbol twice) of the same length or longer, found by the same search; paths that share the shortest one's whole set of symbols are not repeated. Only symbols that can still reach the target within the shortest length plus two steps are entered, so the enumeration has no dead ends; one step per called symbol is kept (the best call site: certain, then checked, then the first). Fixed limits of index reads and of listed candidates bound the work; the answer says when the limit cut the search and then says "not searched to the end" instead of "no path".
3. **Presumed steps are followed**, unlike in the sequence diagram, because the question is reachability. Every candidate of a presumed call (RES-301, interface, same name) is an edge. Each step carries the chips of ADR 0171: "Checked" (a certain reference, or one level 2 produced) or "Presumed" with the reason. **A path is as certain as its weakest step**: the path is "checked" only if every step is; one presumed step makes the path "presumed". The side panel names the other candidates of a presumed step ("alternative").
4. **What is not an edge.** Type use, imports, inheritance and references from tests (unless the switch is on) are not calls. Reflection, dependency injection by configuration, events and calls through strings form no edge. **"No path found" never means "no path at run time"**; the view and the manual say so and name the depth that was searched.
5. **The row of a path** shows the steps, the length, the certainty, the layers it crosses (the layer of each symbol, as ADR 0171 and the layer rules know them) and the bridge it uses if a step is a bridge (ADR 0126). Each step holds file, line of the call and the caller's name, and links into the explorer by the symbol name only (as everywhere).
6. **Channels (principle "console equals UI").** The command is in the registry, so REST has it. CLI: `codeskimr path --from <symbol> --to <symbol> [--depth N] [--paths N] [--include-tests] [--project ID|FOLDER] [--json]`. MCP: one tool `find_path` (read permission, same limits, no own state). Texts in German and English.
7. **The screen** follows mock 88 with two differences, on purpose. (a) It is a tab "Path" of the screen "Dependencies" and an action "Path from here" and "Path to here" in the explorer that fills one end; it is **not** a new entry in the sidebar, because the order of the sidebar was fixed by the product owner (2026-12-03). (b) "Show as sequence diagram" does not call `symbols.sequence`: the page hands the steps of the chosen path to the existing pure layout function of the sequence view (ADR 0197 point 6), so only the calls of the path are drawn, with the same dashed and warn style for presumed arrows. "Check with level 2" is greyed out with the tooltip that names why (level 2 not available or already checked), as other unavailable actions are.
8. **Not part of it:** a path across several projects, data flow, a path found by running code, a change of code from the screen.

## Consequences

- A new use case in `application` (the search is a pure function over a port that lists outgoing calls, testable with a fake), a descriptor, CLI and MCP adapters, web tab, texts in `locales/`, error codes in `errors/error-codes.toml` only if a new one is needed (an unknown symbol or an unknown end uses the existing codes).
- Cost: `depth × fan-out` index reads, bounded by the limit. A hub symbol as start can reach the limit; the screen says so.
- Packages: (1) use case, command, CLI, MCP with tests; (2) web tab, explorer actions, hand-over to the sequence view; (3) manual `docs/explain.md` and `docs/mcp.md`, CLI doc.
- The manual says in one table what the chips mean and what a missing path does not mean.

## Addendum 2026-12-12: choosing the other end

The product owner asked for help to find the second end (messages of 2026-12-12). Changes, all on the screen and in one new read command; the search of point 2 and the answer of `symbols.path` stay as they are.

1. **The command `symbols.path_reach`** (permission `read`, read only) takes the project, one symbol, the way (`forward`: the symbol is the start, list what it reaches; `backward`: it is the target, list what reaches it), the depth and whether test code counts. It answers with the symbols nearest first, each with its name, qualified name, kind, file, parent, the steps of the shortest path and the certainty of that path (as point 3), at most 300, and says when a limit cut the list. It follows the same edges as the search (calls only, presumed steps included).
2. **While one end is set**, the tab "Path" lists these symbols with the steps and a chip; a press takes one as the other end and the search starts. If none is reachable, the tab says so and names the depth.
3. **The dialog "Choose …"**, when the other end is set, offers only these symbols. The typed text narrows that list by the qualified name, on the client. The ordinary search (Ctrl+K, the comparison) is not changed. If the list cannot be read, the dialog searches all symbols.
4. **The same symbol as both ends** is refused by emptying the other end, because a path from a symbol to itself says nothing.
5. **No path in the asked direction** but one the other way: the tab says so and offers "Swap start and target".
6. **The explorer** has one dropdown button "Path" with the entries "Path from here" and "Path to here" (UI principle: option groups are dropdowns).
7. Fields read and type use as steps stay open (not decided here).

## Addendum: MCP tool `find_reachable`

The read-only MCP tool `find_reachable` (permission `read`) lists the symbols a walk over the calls, accesses and uses of types (addendum 2026-12-13) reaches from a symbol (`outgoing`) or the symbols that reach it (`incoming`), with the same search as the page "Path" (`path_reach`). It is the way to find the other end for `find_path`.

## Addendum 2026-12-13: accesses and the use of types are steps

The product owner decided on 2026-12-13 that a path follows more than calls (this replaces point 4 for these kinds and closes point 7 of the first addendum).

1. **What is a step.** A call, a read or a write of a field or property, and the use of a type (a reference of kind `call`, `read`, `write` or `type_use`). Inheritance, implementation, override, imports and references from tests (unless the switch is on) are still no steps.
2. **Where it applies.** The search of `symbols.path`, `find_path`, the console command `path` and the list of `symbols.path_reach`. The rules of point 2 and 3 stay: shortest first, then fewer presumed steps; a path is as certain as its weakest step; one step per reached symbol, and a call wins over an access when both reach the same symbol.
3. **The answer** names the kind of each step in the new field `kind` (`call`, `read`, `write`, `type_use`), in the command, the CLI JSON and the MCP tool. The page "Path" shows it in a column "Use". The sequence diagram of a path draws an access like a call.
4. **Honest limits.** A type or a field has no body, so a path ends there; "No path found" keeps its meaning (point 4 of the first decision). The reach list is wider than before, bounded by the same limits. `find_reachable` follows the same step kinds.

## Addendum 2026-12-13: Path is a page of its own

The product owner decided on 2026-12-13 that the path leaves the dependencies page (this replaces "the tab Path of the dependencies page" in the decision and in the first addendum).

1. **A page of its own.** "Path" is a button of the rail directly under "Dependencies" (route `/path`, shut without a project and while the project has no finished scan, like the other screens that read scan data). The switch "View" of the dependencies page no longer offers it; an old address `view=path` shows the map. The code moves to `web/src/features/path/`.
2. **The address holds the question** (ADR 0157): both ends as `from` and `to` (`id:name`) and the limits `depth`, `paths`, `tests` and `shown` (defaults left out).
3. **Icon buttons.** The ends are chosen with a magnifier button, the ends are swapped with an arrows button, each with a tooltip; no button text ends in "…".
4. **Folded paths.** A path is a row with an arrow like the scans of the snapshot list; the steps show only the name of each symbol as a link to the explorer, the whole path as the tooltip.
5. **Flow diagram (mock 96).** The page shows the chosen path by default as a flow diagram: the layers are lanes, each symbol of the path a box (name only, the whole name is the tooltip), each step an arrow that names the kind of use; a presumed step is dashed and shows the other symbols it may reach faintly under its target. The choice "Show" offers flow diagram, steps and sequence diagram; `shown` in the address keeps it (the flow diagram is the default and is left out). The product owner asked for it on 2026-12-13 after mock 96.

## Addendum 2026-12-14: names of the explorer entries

The product owner decided on 2026-12-14 that the entries of the explorer dropdown "Path" are called "From object" and "To object" (de: "Vom Objekt", "Zum Objekt") and that the menu is compact (smaller entries, narrower menu). They replace "Path from here" and "Path to here" in point 6 of the first addendum; what the entries do is unchanged except that an entry now also empties the other end, so a start from the explorer is always a new question (decided 2026-12-14). A fold row of the reach list opens only details and never chooses; a cross next to each end empties it.
