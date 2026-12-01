# 0145 – Suggesting layers from the measured dependencies

Status: proposed (the screen is Mock 64 A, chosen by the product owner on 2026-12-01; the algorithm below is for his review)

## Context

A project without `[[layers]]` shows every type under "(no layer)" and an empty dependency map. ADR 0031 ruled out any detection of layers ("a guess would be wrong for some project and silently so"), ADR 0065 let the user build layers from the list of namespaces and said that a suggestion from the dependency graph stays ruled out. In practice the user still has to know the structure of the project before the screens show anything, although CodeSkimr has measured it: the namespace graph (ADR 0108) says which namespace uses which and how often, and `find_cycles` says which edges close a ring.

The product owner chose Mock 64 A: a button "Vorschlag aus Abhängigkeiten …" on the screen "Layers" opens a window "Schichten vorschlagen" with the proposed layers, a preview of the `[[layers]]` tables and three ways out: cancel, "take over into the editor" and "write into `.codeskimr.toml`". The console does the same with `codeskimr layers suggest`.

This record keeps the reason of ADR 0031 and changes only its decision 5 and the remark in ADR 0065: **a suggestion is not a detection.** It is computed on request, shown as a diff, and never changes anything until the user confirms. The configuration stays the only source of layers (ADR 0031, decision 4).

## Decision

1. **Input.** The `NamespaceGraph` of the newest snapshot at depth 0 (every namespace is a node), with the edges and reference counts that the layer graph counts: certain references, no tests (unless the project includes them), no ambiguous names, no references inside one namespace. The suggestion reads nothing else and does not run or read project files.
2. **Algorithm** (a pure function of the graph in `codeskimr_domain`, deterministic, linear in nodes and edges, no recursion):
   1. Namespaces without any edge in either direction take no part. They are counted and listed as "not placed".
   2. `find_cycles` gives the rings and their resolution (ADR 0108, decision 2). The edges of the resolutions are set aside as **back references**; the rest of the graph has no ring.
   3. Each namespace gets a **level**: 0 if it uses no other namespace in the remaining graph, otherwise 1 plus the highest level among the namespaces it uses (longest path to a namespace that uses nothing). Low levels are used by many and use little, as the window says.
   4. A level is a layer. When there are more levels than `graph.suggest_max_layers`, the two adjacent levels with the fewest references between them are merged, again and again (ties: the lower pair), until the limit holds.
   5. `may_use` of a layer is the set of lower layers that it uses at least once in the remaining graph; a layer that uses nothing gets an empty list (it may use no other layer), not a missing one.
   6. **Safety per layer.** A layer is "clear" when no back reference starts in it. Otherwise it carries the number of its back references ("1 Rückverweis"): after the suggestion is saved, these references are reported as violations of `may_use`, and the window says so. The row belongs to the layer in which the back reference *starts*, because that is the layer whose rule it breaks; In Mock 64 A the sentence names the back reference from Kern to Fachlogik but the flag sits on another row; the implementation follows the sentence.
3. **Names.** The algorithm cannot know meaning, so it writes neutral names `layer-1` (lowest level, used by most) to `layer-n`, in that order in the file. The user renames them in the editor; CodeSkimr's own layer names are not guessed from folders (ADR 0031, decision 5 stays for guessing).
4. **Ownership stays correct.** A layer owns a name below its namespace and the first layer in the file wins (ADR 0031, decision 2). The suggestion is checked with the real resolver: every placed namespace must resolve to the layer the suggestion gave it. The layers are ordered by level, except that a layer with a namespace more specific than a namespace of another layer is listed before it; if two layers need each other in front, the more specific namespace joins the layer of its parent and the window names it. An unplaced namespace resolves to no layer, as before.
5. **Doors, one function.** The command `layers.suggest` (right `read`; input: project id; output: the layers with name, namespaces, `may_use`, `back_references`, the list of back references with their places, the number of references considered, the namespaces not placed, and whether the project file can be written) feeds the window; `codeskimr layers suggest` (`--json`, `--max-layers N`) prints the same as TOML text with a comment per layer, or as JSON. Both call `codeskimr_application::layer_suggest`, so they cannot drift apart. A project whose graph has no edge answers with an empty suggestion and the reason, and the window says "no dependencies found yet".
6. **Taking it over.** "Take over into the editor" puts the layers into the editor of the screen as an unsaved draft, with the names editable, and nothing is written. "Write into `.codeskimr.toml`" calls `layers.set` (right `manage`, ADR 0065) with the suggested layers. For this, `layers.set` accepts an optional `may_use` per layer: given, it replaces the list; missing, the list of the same name stays as before (ADR 0065, decision 4). `codeskimr layers suggest --write` does the same from the console and asks for the confirmation `--yes` when layers exist already. A Git project cannot be written (ADR 0065); its window offers the editor draft and the TOML text to copy.
7. **Replace, not merge.** If the project has layers already, the preview shows the difference (`+` new, `-` removed lines) and the writing replaces all `[[layers]]` tables as `layers.set` always does; comments inside the replaced tables are lost, as ADR 0065 says. Nothing is stored before the user presses the button.
8. **Limits.** `graph.suggest_max_layers` in `config/default.toml` (6). No other literal lives in the code.
9. **Not decided here.** Suggesting from folders, an MCP tool that writes layers (it needs its own permission and a record, see the thread on layers for agents), keeping a user's own layer names when suggesting again, and a limit for the number of namespaces per layer.

## Consequences

- A project without layers reaches a working first version of layers, groups in the explorer and a dependency map in one click; the user corrects names and edges afterwards.
- The first suggestion can be wrong: a wrongly placed namespace is visible as a back reference or in the diff, which is why it is a proposal, never a state.
- ADR 0031, decision 5 and the remark in ADR 0065 are narrowed: guessing without confirmation stays ruled out; a confirmed suggestion is allowed.
- Blueprint 6.1 and section 14 do not change (layers and `may_use` exist); `docs/cli.md`, `docs/ui.md`, the manuals (de, en) and the new text keys follow with the implementation.
- `layers.set` gains one optional field; existing callers are unaffected.
