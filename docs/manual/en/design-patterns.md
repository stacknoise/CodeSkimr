# Design patterns

The page **Design patterns** (the last item in the upper part of the left bar) explains the common design patterns, one lesson per pattern (ADR 0152). It needs no project and no scan, and the lessons work without a connection to the server: the diagrams, the steps and the try-out are part of the program. Only the colours of the code come from the server; without them the code is shown plain.

![The page "Design patterns" with a lesson](../../screenshots/patterns/ui-patterns-petrol.png)

## The lessons

The list at the left groups the patterns by category: **Creation**, **Structure** and **Behavior**. Today it has five lessons: Observer, Strategy, Factory Method, Singleton and Decorator. More follow.

A lesson explains one pattern in five steps: the starting point, the interface, the wiring (the variants, the access point or the real object, depending on the pattern), the call, and the consequences. Under the title the lesson says **when it fits** and **when it does not**.

- **Steps.** The buttons **Back** and **Next** or the arrow keys move along the steps. Each step marks the boxes and arrows it is about in the diagram and the lines it is about in the code.
- **Code.** The example is shown in Rust, TypeScript or Python; choose the language above the code. The switch **Without pattern / With pattern** shows the code before and after: the first shows the problem, the second the solution, and only the second marks lines. The examples are invented and short; they are for reading, not for copying into a project.
- **Try it.** The part "Try it" lists the parts of the example as switches. Switch parts on and off and press **Run example**: the lesson tells what the example would do, for instance that a part which is off gets no event. Nothing is executed. Changing a switch drops the earlier result, and **Reset** starts again.

The lesson, the step, the language and the switches are kept while the program runs, so you can leave the page and come back. They are not stored.

The page does not look at your code yet. Finding the patterns in a project is planned and will be added to this chapter when it exists.
