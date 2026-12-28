# 0311 – A pasted stack trace is mapped to symbols of a snapshot, without running anything

Status: accepted by the product owner on 2026-12-28 (decision card; he chose to build it before 2.0 on the same day; the proposal follows the concept `stacktrace-konzept` and the measurement of 2026-12-28)

## Context

The product owner asked for a debugger. A debugger builds and runs the program, needs a security concept and a setup per language, and Visual Studio and VS Code do it well. The smaller step that CodeSkimr can do with what it already holds: the user pastes a stack trace, and CodeSkimr shows the way of the error through the code, with a jump into the explorer. Nothing is built or executed.

Measured on 2026-12-28 on real runtime stack traces of public libraries (level 1 only, the same version built and scanned; a C# library written for the test; one library per language): with file and line the innermost function symbol of the line is the named frame for 100 % of the frames in C# (38 of 38), Python (50 of 50) and Go (46 of 46), 95 % in Java (71 of 75) and Rust (52 of 55), and never a wrong symbol. By name only (a trace without file and line): Go 100 %, C# 63 % unique and 100 % with parameter count, signature and type names, Rust 82 %, Java 47 % (45 % are overloads, since a Java frame has no parameter types). The four Java misses are compiler-generated bridge methods that point at the line of the class; the Rust misses are methods of `impl Trait for &mut Type` (no type in the qualified name, issue 2455) and macro bodies.

The scan already holds what is needed: file, range, qualified name, argument range and signature per symbol, and `file_symbols` gives the symbols of a file by start position. What is missing is a reader for stack traces and a lookup of a file by the end of its path, because a trace names the path of the build machine.

## Options

1. A debugger through the Debug Adapter Protocol. Needs to build and run programs, a security concept, a setup per language. Rejected for now; it stays a separate, large topic.
2. Read only the stack trace and map it onto the stored scan. Nothing is built or run.
3. Map by name only, never by line. Simpler, but it loses the exact line and half of the Java frames.

## Decision

Option 2.

1. **Reader.** A new domain type `StackTrace` with ordered `Frame`s. A reader per language reads the text of an exception from that language: a frame holds the owner (namespace and type, or module), the method, the parameter list as written (types and count, where the language prints them), and optionally a file path and a line. The language is detected from the text and can be changed by the user. The first step reads C# (.NET) and Java; Python, Go, Rust and TypeScript are later steps behind the same interface. Compiler-generated names go back to the named method: C# `<M>d__N.MoveNext`, `<>c__DisplayClassX_Y.<M>b__Z`, `<M>g__Local|N_M`, `.ctor`, `.cctor`, `get_X`, generic arity (`Type`1`, `Method[T]`); Java `lambda$m$N`, `Outer$Inner`, `<init>`, `<clinit>`, and bridge methods (a frame whose line is the line of a class declaration or of a field initialiser maps to the method of that name inside that symbol, not to the class).
2. **Mapping.** Per frame, in this order: (a) file by the end of the path (a new port method `file_by_path_suffix`, longest match wins; a path with several matches is `ambiguous`), then the innermost function-like symbol (method, function, constructor, property, local function) whose range holds the line; (b) without file or line, the qualified name from owner and method, narrowed among overloads by the parameter count (the stored argument range, or counted from the signature where the range is missing) and then by the parameter type names; (c) otherwise the frame stays unmapped. A frame is `sure` when (a) hit and the name of the symbol is the name of the frame, or (b) left exactly one candidate; `probable` when only the name agrees but several candidates remain and one is preselected by a following frame that calls it; `choice` when several candidates remain; `not found` when none is left (the fuzzy `search` gives similar names); `outside` when the owner is no namespace or module of the snapshot (framework and library code). It never reports `sure` for a guess.
3. **Snapshot.** The user chooses the state the trace belongs to: newest scan, a release (ADR 0290) or a snapshot. When the line lies in a symbol of the chosen snapshot but the frame's name differs, the frame says that the file changed since.
4. **Application.** A use case `MapStackTrace` in the application layer (`StackTraceMapper`), no new dependency between layers; the domain holds the reader and the result types, storage adds `file_by_path_suffix`. The same answer feeds the user interface, the command `codeskimr trace --project … [--file …|-] [--snapshot …]` and, in a later step, an MCP tool `trace_to_code`.
5. **Interface.** The screens of mocks 154 to 156: paste field with detected language and state, list and diagram of the way (by layer), cases for no line, several overloads, a different state and a symbol that is gone. Texts in German and English through the Fluent files.
6. **The pasted text is foreign input.** This part is `security-sensitive` and needs the OK of the security reviewer. Binding rules:
   - **Limits.** At most 256 KiB of text and 4,000 lines; longer text is cut and says so. At most 2 KiB per line (a longer line is cut), at most 200 frames per request, and a time budget per request (a request that exceeds it ends with a coded error and no partial guess).
   - **Run time of the readers.** A reader uses a linear-time engine (the Rust crate `regex`, which has no backtracking) or hand-written scanning, never a pattern engine with backtracking. Each reader gets a test with long, repetitive and nested input that must stay within the budget.
   - **Never an open of the path.** A path in the text is only compared with the paths of the snapshot; it is never opened, resolved on the disk or passed to a command. Before the comparison it is normalised (separators, drive letter, `..` and `.` segments removed, case kept as the snapshot holds it).
   - **`file_by_path_suffix`.** The path is only ever a bound parameter, never part of the query text. The comparison does not use `LIKE` (`%` and `_` would act as wildcards): the candidates are found by the file name and the suffix is compared in code, longest match first. The cost per frame is bounded (at most 1,000 candidates by file name per frame; more is `ambiguous`).
   - **No way into a log or a store.** The text is held only for the duration of the request. `StackTrace` and `Frame` implement `Debug` by hand and print counts, never content. The REST and command log, the console history, the MCP log, error texts, the database and the browser storage (local storage, session storage, URL, history of the field) never receive the text or a frame; the field is cleared when the view closes. Error and answer texts repeat nothing beyond symbol names found in the snapshot. A test searches log, database and answer for a marker string of a pasted trace and must find none.
   - **MCP.** The later MCP tool `trace_to_code` takes the text, never a path to a file.
   - A setting may keep a short history of the symbol names of the frames, never the text; it is off by default.

Error codes are registered in `errors/error-codes.toml` (group `TRC`).

## Consequences

- The way of an error is one paste away, with the layer, callers and tests of each frame from the scan; no build and no execution.
- Real stack traces of other projects are the best input for the measurement; the measurement script and drivers are kept in the project files and reused for the acceptance test.
- Languages that print no file and line in release builds (.NET without symbols, Rust without debug info) work by name, with the measured limits above.
- Minified or bundled JavaScript and generated code cannot be mapped without source maps; this is not covered.
- Level 2 usages are not needed. The Rust gap (issue 2455) and the missing argument range of generic C# methods (possibly fixed by 2453) improve the by-name path without changing this decision.
- No migration and no full scan.

## Later steps (not part of this decision to build before 2.0)

Readers for Python, Go, Rust and TypeScript; the MCP tool `trace_to_code` (the tool list is at 67,644 of 70,000 characters, so one description must be short or another shortened); a short history of frames; source maps.
