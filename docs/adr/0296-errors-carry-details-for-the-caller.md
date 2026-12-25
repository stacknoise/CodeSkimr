# 0296 – Errors carry details for the caller

Status: proposed (issue #2183; needs the acceptance of the product owner). Label `blueprint-change`: a new field on `CodedError` and a new rule for how texts of error codes are filled.

## Context

Since ADR 0281 a project file in which two layers list the same namespace is refused with `CFG-101`. The refusal does not say which namespace or which layers: `CodedError` (application layer) holds only a registered code and the cause, and `layers.set`, `edit_architecture` and the command line turn it into the fixed text of the code. Even the key (`layers`) of `ConfigError::OutOfRange` is lost on the way. The MCP crate has a way of its own for details (`McpError::report` with `CodeReport` parameters), but only for errors that the MCP tools raise themselves, not for an error that comes from the application layer (`McpError::Port`).

## Decision

1. **Details.** `CodedError` carries an optional, ordered list of details: a fixed name (`&'static str`, registered as a constant) and a text value. A detail never holds a secret, a token, an author or text of a file. A value comes only from the input of the same request or from data that the right of the command covers anyway (this holds above all for the body of an HTTP answer). A value has a fixed maximum length (cut with a mark), holds no control characters, and in MCP answers it is data, never an instruction.
2. **Filling.** An error enum of an adapter or of the application layer may offer its details (`fn details(&self)`); `CodedError::caused_by` takes them over. First use: `ConfigError` gets a variant for a namespace that two layers share, with the namespace and the two layer names as details; the others stay as they are.
3. **Showing.** The Fluent text of a code may use details as variables (`{ $namespace }`); Fluent's isolation marks around variables are kept in the interface and left out in plain text (command line, MCP), one function does this for all places. The command line and MCP answers fill them: MCP puts them into the `CodeReport` parameters as for the errors of the tools. The web interface follows in a second step (the HTTP error body gets the same list as an optional field, so that older clients keep working); until then it shows the fixed text.
4. **Registry.** No new error code: `CFG-101` stays, its text (de/en) names the details when they exist and reads as before when they do not. The error code catalogue gets the list of detail names per code, and a test compares it with the details that the code of the program fills.
5. **Not in this step.** Details for other codes; details in the MCP log of arguments; changes to `McpError` variants.

## Consequences

- `layers.set` and `edit_architecture` tell which entry is in the way.
- Every later error with a useful name (a path rule, a bridge rule) can use the same way instead of a new variant per case.
- A small risk is leaking: each detail name is added in review with the question "may the caller read this value anyway?".

## Work packages

1. `CodedError` details, `ConfigError` variant, texts, tests (application, app).
2. MCP and CLI answers fill the parameters (mcp, cli).
3. Web interface shows them (web, server error body).
