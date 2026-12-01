# 0152 – A page that explains the common design patterns, step by step

Status: accepted (decision of Anton of 2026-12-01). Labelled `blueprint-change` (a new screen, a new kind of shipped content, a new use case and an MCP tool). Decision of the product owner of 2026-12-01: variant B of mock 69 (`docs/mocks/DesignPatterns.html`). On 2026-12-01 he also asked for the places in the project's own code (variants A and C of the mock) from the start, and for all common patterns, not five.

## Context

The product owner wants a section in which the most common design patterns are explained interactively. CodeSkimr shows code to people who often did not write it (generated code, foreign projects). A pattern name such as `Observer` or `Strategy` in a class name says little to a reader who does not know the pattern. Mock 69 compared three forms: a catalogue (A), a table of the places in the project (C) and a lesson that is walked through step by step with a part to try out (B). B was chosen.

## Options

1. A catalogue page with the explanation of each pattern on one screen (mock 69 A). Simple, but not interactive.
2. **A lesson per pattern with steps and a part to try out (mock 69 B).** Chosen.
3. Only the table of the patterns found in the project (mock 69 C). Needs a detection first; a detection is an approximation (see "Not done").

## Decision

Option 2.

**Screen.** A page "Design patterns" with the route `/patterns` and a button in the rail. It needs no open project and no scan; it works offline. A list of the patterns leads to one lesson. The lesson has a stepper (five steps), the text of the step, a diagram in which the boxes and arrows of the step are marked, the code of the step with the lines of the step marked (Rust, TypeScript, Python), a switch "Without pattern / With pattern" and a part "Try it": the parts of the example can be switched on and off, and a button runs the example. The rail button sits last in the upper part, below "Tasks and notes" and above the group with the MCP log and the settings. The whole page works with the keyboard: the steps with the arrow keys, the switches and the buttons with Tab, Space and Enter, and focus is visible. The page follows the UI principles of `docs/ui.md` (code with syntax highlighting, what is not available is greyed out with a tooltip, tables left-aligned and sortable).

**Patterns.** The sixteen patterns of mock 69, each with five steps (starting point, interface, wiring, call, consequences): Singleton, Factory Method, Abstract Factory, Builder, Prototype; Adapter, Decorator, Facade, Proxy, Composite; Observer, Strategy, Command, State, Iterator, Template Method. A new pattern is a new file, not new code. The package is cut so that the page and the first lessons (Observer, Strategy, Factory Method, Singleton, Decorator) come first; the rest follow as separate pull requests of the same ADR.

**Places in the project (mock 69 D).** The page has two tabs: "Catalogue" (the lessons) and "Patterns in the project" (a sortable table: pattern, symbol, path, role, certainty; the side panel shows the roles in the place, and the name of the symbol is the only link to the explorer). A count on each pattern in the catalogue leads to the filtered table.
- **Detection from the facts of the scan, on demand.** No new storage, no migration: the application layer reads symbols, inheritance and implementation edges, members and references of the newest scan and judges them with the rules in the `[detect]` table of `patterns/<id>.toml` (roles with conditions on kind, relations and member shapes; no code per pattern). The rules are language-neutral; a language pack only has to deliver the facts it delivers today.
- **Certainty, never a verdict.** A place is `certain` when the structure matches and a name hint agrees (`*Observer`, `*Factory`), `probable` when only the structure matches. Only direct relations count (like ADR 0081, ADR 0146); the page says that the detection is an approximation and that a pattern is no quality mark. A place can match several patterns.
- **Same ability in the console and for agents** (UI principle of 2026-11-24): `codeskimr patterns` and a read-only MCP tool `find_patterns` (pattern, symbol, role, certainty, path), with the registered output of the other read tools; the table and the tool share one use case.
- **Budget.** The detection runs per request in under one second for 100 000 lines (blueprint budget); if a project is bigger, the answer is cut with a note.
- **Accuracy is measured.** The corpus gets a small set of known places per pattern (Rust: CodeSkimr, Python: click, ABAP: abap2xlsx); the acceptance notes report precision and recall per pattern in percent only (no private counts).

**The try-out is scripted, nothing is run.** The example is a small model in the browser: a list of parts that are on or off and, per press of the button, the lines of a log that the lesson file lists for that case. No example code is executed, parsed or sent anywhere. This keeps the page free of a sandbox and of any security question.

**Content as data.**
- `patterns/<id>.toml` (new folder in the repository root) holds the structure of a lesson: the steps, the boxes and arrows of the diagram per step, the code per language and the lines to mark per step, the lines of the log. It holds no text for a reader.
- The words (title, explanation of each step, labels, "when to use it, when not") are in `locales/de/patterns.ftl` and `locales/en/patterns.ftl`, so a lesson is German and English like the rest of the UI.
- `codeskimr_codegen` generates `web/src/features/patterns/lessons.generated.ts` from the files; the UI has no literal for lesson content (blueprint 3, R-06). A file with a missing text key, a line range outside the code or a language without code fails the generation, as a missing image fails the manual (ADR 0127).

**The texts and the code of the examples are our own.** The lesson texts are written for CodeSkimr, not taken from books or web pages. The code is small and invented. A test checks the syntax of every example with the grammars CodeSkimr has (Rust, TypeScript, Python) and fails the build for a parse error; that the examples also compile is checked by hand when a lesson is written. No example is taken from a project of the product owner or from a private project (ADR 0017); the sample data of the mocks (`beispiel-shop`) stay in the mocks.

**New place for values.** `patterns/*.toml` and the generated `web/src/features/patterns/lessons.generated.ts` join the places in which values may stand (`CLAUDE.md`, blueprint 3 rule R-06 and the folder overview). After acceptance the blueprint and `CLAUDE.md` are changed in the package that brings the generator, by this ADR.

**No effect on scan, storage or API.** The page reads no database and adds no endpoint, no migration and no dependency.

## Not done

- A quiz and a free example editor.
- Patterns that need data flow or runtime knowledge (Singleton as "one instance at runtime", Proxy that only forwards by reflection): the detection reports the structure it sees and marks the rest `probable`.
- A suggestion of missing patterns ("where would a pattern help"): greyed out in the mock with a tooltip, not built.
- The manual (ADR 0127) gets a chapter that points to the page; this is a task of the package, not of this decision.

## Consequences

- A new kind of shipped content (`patterns/`) and a generator step; the build checks it. The same files drive the lessons and the detection, so a pattern is explained and found by one definition.
- A new use case, a CLI command and an MCP tool (read-only, so not `security-sensitive`); `docs/mcp.md`, `docs/cli.md` and the manual get a section.
- A wrong detection is possible; the labels and the note keep it a hint.
- About ten new locale keys per pattern and role; the frontend tests check that every key exists in both languages.
- The new rail button changes every picture of the manual that shows the rail: the package with the button renews them (ADR 0127, `manual:screens`, as for #1066).
- The rail gets one more button. A button without a project is not greyed out; there is no data to wait for.
- The first version explains and does not judge: a pattern is no quality mark. The page says so.
