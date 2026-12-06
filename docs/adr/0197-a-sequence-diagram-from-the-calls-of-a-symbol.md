# 0197 – A sequence diagram from the calls of a symbol (mock 81)

Status: proposed (the product owner chose all six visualisations of mocks 78 to 83 on 2026-12-06 from a decision card; this ADR is shown to him as a card and the implementation starts in parallel). Label `blueprint-change`: it adds a command and a third view to the explorer (blueprint 15, ADR 0158).

## Context

The tab "Explanation" of the explorer (ADR 0158) shows the flow of one function: its own statements. It does not show who it calls and in which order. The index knows every reference from a symbol with its place in the file (`UsageIndex::usages`, direction outgoing), its kind, its confidence and whether level 2 checked it. Mock 81 draws these calls as a sequence diagram: the classes as columns, the calls as arrows from top to bottom in the order of the code.

## Decision

1. **A third view "Sequence"** beside "Source text" and "Flow diagram" in the explorer, for a function, method or constructor (as the flow diagram). A symbol of another kind has the view greyed out with the reason. The choice is kept in the address as the other views are (ADR 0157).
2. **The command `symbols.sequence`** (permission `read`, read only) takes the project, the symbol, the depth (default and maximum from the settings, `explain.sequence_depth` default 3, at most 6) and whether presumed calls are included. It answers with the participants (one per class or module that owns a called symbol, in the order of their first appearance), the calls in order, and the numbers the screen says (`calls`, `classes`, `cut`). It reads only the index; it does not read source text and so needs no `read_source` (the text of a call is shown in the panel through the existing source command).
3. **The order** is the order of the code: the calls of one symbol sorted by line and column of the reference. The walk is depth first: after the call to a callee come, nested one step deeper, the calls of that callee, and then the next call of the caller. A symbol that is already on the path is called once more as an arrow but not expanded (recursion). A callee is expanded only for a **certain** call; a presumed call (RES-301: the name fits several symbols, or the call goes through an interface) ends the branch. A limit of calls (`explain.sequence_max_calls`, default 200) cuts the walk; the answer says how many were cut, and the screen says so under the picture.
4. **What is a call.** A reference of kind call from the symbol, or from a member of a local function it contains (which the index already attributes to the symbol); references of the other kinds (type use, import) are not calls and do not appear. References from tests are left out.
5. **Presumed calls.** The calls that the resolver is not sure about (ambiguous or without level 2) are drawn dashed, in the warn colour, with the chip "Presumed" (ADR 0171); the filter "Show" switches between "Checked + presumed" and "Checked only". The target is the participant of the first candidate; the side panel lists all candidates ("possible targets") as links to the explorer. A call that level 2 verified is "Checked".
6. **The picture** is one SVG made from a pure function (data to layout units): columns with the module in small letters above the class name, activation bars, numbered arrows with the name of the called symbol (a link into the explorer, as everywhere), a self call as a loop. It scrolls sideways in its box; wide diagrams keep a minimum column width. "Copy as Mermaid" puts a `sequenceDiagram` text on the clipboard, the same data as the picture.
7. **Differences from the mock, on purpose.** (a) No dashed return arrows and no frames ("if", "loop"): the index knows neither what a call returns nor the conditions around it; the frames could come later from the flow reader (ADR 0158) and then need their own ADR. (b) The arrows carry the name of the callee, not its arguments, because the index holds no argument text. (c) "Runtime order" is greyed out with the tooltip "The order is the order of the code, not of a run", as in the mock.
8. **Not part of it:** a diagram across several projects, a trace of a real run, a change of the code from the picture, an MCP tool (as for the flow diagram, ADR 0158).

## Consequences

- A new read-only command with its descriptor, texts in German and English, three settings with their defaults in `config/default.toml`, and the entry in the command catalogue (`docs/server.md`, `docs/mcp.md` unchanged: no MCP tool).
- The cost of a diagram is `depth × fan-out` index reads; the limit of calls bounds it. A diagram of a hub method is cut and says so.
- The unsure part is visible by design: the diagram is as certain as the references behind it, and presumed arrows are never expanded.
