# Design patterns

The screen **Design patterns** (lower part of the left bar, above the log) explains the common design patterns, one lesson per pattern. It needs no project and no scan; lessons, diagrams and the try-out work without a connection to the server; only the colours of the code need it, and without it the code is shown uncoloured.

## A lesson

Choose a pattern in the list. Every lesson has five steps: the starting point, the interface, the wiring, the call and the consequences. The row of steps at the top moves along them; so do the buttons **Back** and **Next** and the arrow keys when a step has the focus.

Each step shows three things:

- the text of the step, with the diagram below it, in which the boxes and arrows of the step are drawn in the accent colour;
- the code of the example, in Rust, TypeScript or Python, with the lines of the step marked and coloured with the syntax of the language;
- the switch **Without pattern / With pattern**, which shows the example before the pattern and after it. Nothing is marked in the view that the step is not about.

## Try it

Under the steps the part **Try it** lists the parts of the example as switches. Switch parts on and off and press **Run example**. Nothing is run: the lesson only shows, line by line, what the example would do, and names a part that is off as skipped. Changing a switch clears the last result.

## What the lessons are not

A pattern is a way to solve a recurring problem, not a quality mark; the lessons say when a pattern fits and when it does not. The examples are small and invented and are not taken from your project.

## Patterns in the project

The screen **Patterns in the project** has its own item in the upper part of the left bar. It needs an open project: without one the item is greyed out and says why in its tooltip, and a project that was not scanned yet shows a note instead of the list.

The screen lists the places in the newest snapshot where the structure looks like a pattern: the pattern, the symbol, its path, its role (for example base, variant, holder, wrapper) and the certainty.

- The pattern filter narrows the list, and the count button beside a pattern in the catalogue opens the screen for that pattern.
- A click on a row shows the roles of the whole place in the side column at the right.
- A click on the name of a symbol opens it in the explorer.

A pattern whose rule has not been measured on public projects yet (all patterns but decorator and factory method for now) is never shown as certain: its places are **probable** and carry the mark **experimental**.

- **certain** means that the structure and a name hint (such as `Observer` or `Factory`) agree.
- **probable** means that only the structure matches.

This is an approximation from the direct relations of the scan, not a verdict and not a quality mark: a place can be a different pattern than the one named, and a pattern may be there without being found. Languages whose patterns are not judged are named under the table.

The same list is available in the console as `codeskimr patterns` and for agents as the MCP tool `find_patterns`.
