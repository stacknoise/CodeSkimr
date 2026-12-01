# 0152 – A page that explains the common design patterns, step by step

Status: proposed. Labelled `blueprint-change` (a new screen and a new kind of shipped content). Decision of the product owner of 2026-12-01: variant B of mock 69 (`docs/mocks/DesignPatterns.html`). The links to places in the project's own code (variants A and C of the mock) are a separate matter, see "Not done".

## Context

The product owner wants a section in which the most common design patterns are explained interactively. CodeSkimr shows code to people who often did not write it (generated code, foreign projects). A pattern name such as `Observer` or `Strategy` in a class name says little to a reader who does not know the pattern. Mock 69 compared three forms: a catalogue (A), a table of the places in the project (C) and a lesson that is walked through step by step with a part to try out (B). B was chosen.

## Options

1. A catalogue page with the explanation of each pattern on one screen (mock 69 A). Simple, but not interactive.
2. **A lesson per pattern with steps and a part to try out (mock 69 B).** Chosen.
3. Only the table of the patterns found in the project (mock 69 C). Needs a detection first; a detection is an approximation (see "Not done").

## Decision

Option 2.

**Screen.** A page "Design patterns" with the route `/patterns` and a button in the rail. It needs no open project and no scan; it works offline. A list of the patterns leads to one lesson. The lesson has a stepper (five steps), the text of the step, a diagram in which the boxes and arrows of the step are marked, the code of the step with the lines of the step marked (Rust, TypeScript, Python), a switch "Without pattern / With pattern" and a part "Try it": the parts of the example can be switched on and off, and a button runs the example. The page follows the UI principles of `docs/ui.md` (code with syntax highlighting, what is not available is greyed out with a tooltip, tables left-aligned and sortable).

**Patterns of the first version.** Observer, Strategy, Factory Method, Singleton and Decorator. Each has five steps: starting point, interface, wiring, call, consequences. A new pattern is a new file, not new code.

**The try-out is scripted, nothing is run.** The example is a small model in the browser: a list of parts that are on or off and, per press of the button, the lines of a log that the lesson file lists for that case. No example code is executed, parsed or sent anywhere. This keeps the page free of a sandbox and of any security question.

**Content as data.**
- `patterns/<id>.toml` (new folder in the repository root) holds the structure of a lesson: the steps, the boxes and arrows of the diagram per step, the code per language and the lines to mark per step, the lines of the log. It holds no text for a reader.
- The words (title, explanation of each step, labels, "when to use it, when not") are in `locales/de/patterns.ftl` and `locales/en/patterns.ftl`, so a lesson is German and English like the rest of the UI.
- `codeskimr_codegen` generates `web/src/features/patterns/lessons.generated.ts` from the files; the UI has no literal for lesson content (blueprint 3, R-06). A file with a missing text key, a line range outside the code or a language without code fails the generation, as a missing image fails the manual (ADR 0127).

**The code of the examples is invented.** It is small, written for the lesson, and compiles in the languages named. No example is taken from a project of the product owner or from a private project (ADR 0017); the sample data of the mocks (`beispiel-shop`) stay in the mocks.

**No effect on scan, storage or API.** The page reads no database and adds no endpoint, no migration and no dependency.

## Not done

- **Places in the project's own code** (mock 69 A and C): which classes play the roles of a pattern. This needs a detection from structure and names, which is an approximation and finds direct uses only (like the probable layers, ADR 0146). It gets its own ADR after this page exists. The mock 69 C and D show the intended form, with the labels "certain" and "probable".
- A quiz, more patterns than the five and a free example editor.
- The manual (ADR 0127) gets a chapter that points to the page; this is a task of the package, not of this decision.

## Consequences

- A new kind of shipped content (`patterns/`) and a generator step; the build checks it.
- About ten new locale keys per pattern; the frontend tests check that every key exists in both languages.
- The rail gets one more button. A button without a project is not greyed out; there is no data to wait for.
- The first version explains and does not judge: a pattern is no quality mark. The page says so.
