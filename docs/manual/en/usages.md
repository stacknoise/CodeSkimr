# Usages

Usages answer two questions about a symbol: **who uses it** and **what does a change to it reach**. They are the base for planning and for judging the effect of a rework, so it matters how far you can trust them. Read the section on certainty below.

## Opening the screen

In the explorer, select a member (or a type) and press `U`, click "Usages", or click the usage count in the member table. The screen shows the usages of that symbol.

## Toolbar

- **Direction:** both, who calls (incoming), what is called (outgoing).
- **Depth:** 1, 2, 3 or all. It starts at 1: only direct usages, not those that reach a symbol through another one; choose more to see them in the diagram (the hit list always shows direct usages only). "All" is cut at the configured maximum (`mcp.max_depth`, default 5).
- **Show tests:** references from test code are left out unless you switch this on.
- **Level:** this screen is the "Symbol" level. "Namespaces" opens the [dependency map](dependency-map.md) on the namespace level; "Types" opens it with the type chosen in the explorer in the middle (without a chosen type the button is off).

Every change reads the usages again.

## The graph

![The screen "Usages"](../../screenshots/visual/usages-petrol.png)

One column per step of callers on the left, the symbol in focus in the middle (yellow ring), one column per step of callees on the right. A card shows type and member name, kind, layer and the number of places. Click a card to make that symbol the focus.

**The lines**

| Colour      | Meaning             |
| ----------- | ------------------- |
| blue        | calls               |
| orange      | what the focus uses |
| violet      | tests               |
| dashed grey | presumed            |

- A click on a legend entry hides that kind of line (the entry turns grey and is struck through); a second click shows it again.
- The violet test lines have no legend entry and always stay visible.
- At most 30 cards per column are drawn; the heading says how many more exist.
- A reference that closes a cycle is listed but not drawn backwards.

**What you can read from the graph.**

- _Who is affected if I change this?_ The cards on the left are the callers; with depth 2 or 3 you also see their callers.
- _How wide is the influence?_ Many cards in a column or many layers among the cards mean the change radiates far.
- _Is it tested?_ Violet lines lead to tests. If there are none, the symbol is covered only indirectly.
- _How certain is the picture?_ Grey dashed lines are presumed; check those places by hand.

_Example:_ `Submit` has 6 cards on the left in 3 layers and one violet line from a test. If you change the signature, you know the 6 places to adjust and that exactly one test belongs to it.

## The hit list

Every column has a handle on its right edge: drag it to change the width, or double-click it (or press `Enter` on it) to fit the column to its longest cell (a long code line is then shown whole, up to the largest width). `Home` on a handle goes back to the first widths.

One row per place: kind (call, read, write, test and so on), the calling symbol, file and line, and the certainty. The list shows file and line, not the code itself.

**Filter "Certainty"** (ADR 0171). The toolbar has a filter with three choices: **All**, **Verified only** and **Presumed only**. Each shows how many hits it would show.

- It works in the browser on the hits already read and narrows only the list, not the graph.
- It returns to "All" when another symbol is shown.
- A chip over the list says "Preliminary: N of M hits are not verified" while any hit is not verified.

**Operation**

- Click a row and the graph lights the path of that hit; everything else turns faint.
- `F8` and `Shift+F8` step through the hits.
- `Enter` (or a double click) shows the selected hit in the explorer, or the symbol in focus if none is selected.

The side panel shows signature, the description (the documentation comment from the code, only if there is one), counts (places, files, layers), the **impact** of a change (symbols reached, layers, public interfaces) and the button "Open in Explorer". Constants, properties and interface members work the same way as methods.

Places that use a symbol only over a [bridge rule](bridges.md) are listed in a section of their own, "Places via bridge rules", below the list, with the kind "bridge" and the state "declared". They do not count as hits and have neither line nor certainty.

## Certainty: verified, unchecked, presumed

CodeSkimr finds usages in two ways. **Level 1** resolves names without type information: fast, needs nothing installed, but it can miss usages and can include wrong ones. **Level 2** takes the result of the language's own tool, which knows the types ([Language indexers](indexers.md)). Every hit says which one produced it:

| Pill          | Meaning                                                                                                                |
| ------------- | ---------------------------------------------------------------------------------------------------------------------- |
| **verified**  | level 2 produced it; it is as reliable as the language tool                                                            |
| **unchecked** | found by name only; **not** checked by a compiler or indexer, may be wrong                                             |
| **presumed**  | level 1 itself is unsure (several symbols fit, or the call goes through an interface); an unchecked hit of lower value |

Verified hits come first. The side panel counts the three apart ("N places verified, M unchecked, K of them presumed").

**While no hit of the answer is verified** (level 2 did not check this symbol: it did not run, was skipped or found nothing for it, [Language indexers](indexers.md)), every hit is unchecked. The screen says so, and that level 2 runs:

- with `codeskimr scan` in a terminal,
- with a scan in the browser (if it is switched on and confirmed),
- never with a scan through MCP.

The usages and the impact are then preliminary and may be incomplete or contain wrong hits. Take this seriously for decisions: a missing usage can mean you break code you did not know about. An empty list without level 2 does not rule out usages.

Once level 2 has run for a file, its hits are verified and sorted first; files it did not cover (or that changed afterwards) stay unchecked, so a project can show both.

## Same knowledge elsewhere

MCP offers the same data to code agents with the same distinction ([MCP setup](mcp.md)). The usages walk follows these rules: a reference is listed once, a symbol reached before is not walked again (so cycles end), references end at the symbol that contains the occurrence (the usages of a type do not include those of its members; ask for the members separately), and references from tests count only when asked, except in the impact, which always includes them.
