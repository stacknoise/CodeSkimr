# Design patterns

Two screens deal with design patterns: the catalogue **Design patterns** with one lesson per pattern, and the screen **Patterns in the project**, which shows where patterns occur in your own code.

## A lesson

The screen **Design patterns** explains the common design patterns, one lesson per pattern. It needs no project and no scan. Lessons, diagrams and the try-out work without a connection to the server; only the colours of the code need it.

### How to open

Choose **Design patterns** in the lower part of the left bar, above the log. Then choose a pattern in the list.

### Layout

Every one of the 17 patterns has a lesson with five steps: the starting point, the interface, the wiring, the call and the consequences. Each step shows three things:

- the text of the step, with the diagram below it, in which the boxes and arrows of the step are drawn in the accent colour;
- the code of the example, in Rust, TypeScript or Python, with the lines of the step marked;
- the switch **Without pattern / With pattern**, which shows the example before the pattern and after it.

### Controls

- The row of steps at the top moves along the steps; so do the buttons **Back** and **Next** and the arrow keys when a step has the focus.
- The switch **Without pattern / With pattern** changes the view of the example. Nothing is marked in the view that the step is not about.
- Under the steps the part **Try it** lists the parts of the example as switches. Switch parts on and off and press **Run example**. Nothing is run: the lesson only shows, line by line, what the example would do, and names a part that is off as skipped. Changing a switch clears the last result.

### What you can read

| Question                              | Answer                                                                                                               |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Which problem does the pattern solve? | The step "Starting point" shows the code without the pattern and what is difficult about it.                         |
| What does the solution look like?     | The steps "Interface" and "Wiring" show in the diagram and in the code which parts exist and how they are connected. |
| How is it used?                       | The step "Call" shows how the code uses the pattern.                                                                 |
| When does it fit, when not?           | The step "Consequences" names the benefits and the price of the pattern.                                             |

### Example

You read the lesson **Observer**. In the step "Starting point" a sender calls every receiver by hand. In the step "Wiring" the diagram shows that the sender now knows only a list of observers. Under **Try it** you switch one observer off and run the example: the lesson names it as skipped, and the others are notified.

### Limits

A pattern is a way to solve a recurring problem, not a quality mark; the lessons say when a pattern fits and when it does not. The examples are small and invented and are not taken from your project.

## Patterns in the project

The screen **Patterns in the project** lists the places in the newest snapshot where the structure looks like a pattern.

### How to open

Choose **Patterns in the project** in the upper part of the left bar. It needs an open project: without one the item is greyed out and says why in its tooltip. A project that was not scanned yet shows a note instead of the list.

### Layout

The table shows for each place the pattern, the symbol, its file, its role (for example base, variant, holder, wrapper) and the certainty. A column at the right shows the roles of the selected place.

### Controls

- The field **Language** shows only places in files of one programming language of the project.
- The pattern filter narrows the list, and the count button beside a pattern in the catalogue opens the screen for that pattern.
- A click on a row shows the roles of the whole place in the column at the right.
- A click on the name of a symbol opens it in the explorer.
- The same list is available in the console as `codeskimr patterns` and for agents as the MCP tool `find_patterns`.

### What you can read

| Question                              | Answer                                                                                                                                                                                                                                            |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Where in the code does a pattern sit? | The columns symbol and file name the place.                                                                                                                                                                                                       |
| Which role does a symbol play?        | The role column, for example base, variant, holder or wrapper.                                                                                                                                                                                    |
| How reliable is the finding?          | **certain**: the structure and a name hint such as `Observer` or `Factory` agree. **probable**: only the structure matches.                                                                                                                       |
| Why is a finding "experimental"?      | The rule of the pattern has not been measured on public projects yet (all patterns for now; decorator and factory method were set back when their rules changed). Such places are never certain, but **probable** with the mark **experimental**. |

### Example

You filter for **Decorator**. A row shows a class with the role "wrapper" and the certainty **certain**, because its name ends in `Decorator`. A click on the row shows the roles of the whole place at the right, a click on the name opens the class in the explorer.

### Limits

A strategy, observer, state, command or decorator needs behaviour that is replaced: the variants must override a method of the base, so a hierarchy of exceptions or of data classes is no pattern. A base class counts as a strategy only with a name such as `Strategy` or `Policy`; an interface does without. In Python and TypeScript a class that has all methods of a `Protocol` or an interface is one of its variants even if it never names it. A factory is a type with a `create`, `make` or `build` member whose return type is a base with several variants. A function that declares such a return type counts as well (such as `create_store`). A repository needs a name such as `Repository` or `Store`. A strategy, state or command with such a name and at least two variants is also found when no type keeps the base (a factory function or the caller chooses it). A state may be a sealed hierarchy without methods if the base has `State` or `Status` in its name. A singleton is a type with a hidden constructor and a static accessor, a class with a static accessor next to the field that keeps the instance (in Python `_instance` and a `@classmethod instance`), or a static type such as a Kotlin `object` with a name such as `Registry` or `Singleton`. JavaScript has no type annotations, so only shapes that need none are found there (template method, factory method, abstract factory, iterator, singleton, builder).

This is an approximation from the direct relations of the scan, not a verdict and not a quality mark: a place can be a different pattern than the one named, and a pattern may be there without being found. Languages whose patterns are not judged are named under the table.
