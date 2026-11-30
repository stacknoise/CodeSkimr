# Bridges

![The screen "Bridges"](../../screenshots/bridges/bridges-petrol.png)

A bridge says that symbols of two languages share a contract that no indexer can see: a route that a C# service offers and a TypeScript client calls, a key that a back end defines and a front end reads, an event name that one side sends and the other handles, a command that one side starts and the other implements. Without a bridge the explorer shows no link between the two sides; with one, `find_usages` and `impact_of_change` of the MCP server show it too (field `via_bridge`).

A bridge is **declared**, never checked: CodeSkimr does not look into the code to see whether the contract really holds. It links the symbols that your rule describes and nothing else.

## Where to find the screen

The item **Bridges** in the left bar opens the screen for the active project. It needs a scanned project; before the first scan it says so. A Git project has no project folder and no project file, so rules cannot be written there (the button says why). While a scan runs, what the screen shows belongs to the scan before; "Accept" is off until it is done.

## Rules and links

The tab **Rules** has a card per rule: its name, the kind (route, key, name or command), the number of links, the contract in words, the provider side (who offers the contract) and the consumer side (who uses it), and the buttons **Change** and **Delete**. A rule that would link more places than the limit `bridges.max_links` (500 by default) is marked "too wide, links nothing"; make one side more precise.

The tab **Links** is a table of what the rules link: rule, kind, consumer, provider, their paths, contract and file. It sorts by every column and every column has a handle for its width. A click on the **name** of a symbol shows it in the explorer; a click elsewhere in the row does nothing. The table shows a sample per rule; the foot says how many of all links are shown.

## Adding, changing and deleting a rule

![The dialog for a bridge rule](../../screenshots/bridges/bridges-dialog-petrol.png)

**Add rule** opens a dialog with the name, the kind, the contract, a reason (free text) and, for each side, a language, paths and symbols (one pattern per line, `*` for any run of characters, `?` for one character; nothing is run as code or read as a regular expression). Every condition a side has must hold for a symbol to belong to it, and each side needs at least one. A moment after your last key the dialog shows a preview: how many links the rule would make and the limit, or that it would be too wide. **Save** is off, with the reason, while the name, the contract or a condition is missing or the name is taken.

Saving writes the rule as `[[bridges.rule]]` into `.codeskimr.toml` of the project, so everyone who gets the project from Git has it; comments and other tables of the file stay. Deleting asks first and removes the rule from the file. The format and the checks are in `docs/bridges.md`.

## Suggestions

Under the rules the screen lists **suggestions from the files of the project**, found before any scan:

- `OpenAPI` files (JSON or YAML): every operation with an `operationId`;
- `.proto` files: every `rpc` of a `service`;
- route attributes in the code: `[HttpGet("/orders")]` in C#, `@GetMapping("/orders")` in Java and Kotlin, `#[get("/orders")]` in Rust and `@app.get("/orders")` in Python.

**Accept** opens a suggestion as a new rule; you still choose the languages and, for routes, the consumer side, because only you know who calls the route. Nothing links before you save. A suggestion is only a proposal, and the Python shape can also match a decorator that is no route. If the search reached a limit, a line says that more files may be missing.

## On the console and for agents

The same answer comes from the MCP tool `get_bridges` and the console; rules can also be written in the file by hand (`docs/bridges.md`).
