# 0130 – Route attributes in code as bridge suggestions

Status: accepted (card of the product owner on 2026-11-29: option 1, text scan next to the symbol; work package #940 of ADR 0126, point 5)

## Context

ADR 0126 lets the user declare bridge rules and lets CodeSkimr suggest rules from known contracts. `bridges.suggest` already reads `OpenAPI` files in JSON and `.proto` files. The third source named in the ADR, route attributes in code, is missing: a controller says `[HttpGet("/orders/{id}")]` (C#), `@GetMapping("/orders/{id}")` (Java, Kotlin), `#[get("/orders/{id}")]` (Rust) or `@app.get("/orders/{id}")` (Python), and the route is the contract that a client in another language calls.

Today a symbol has no data about its attributes. The symbol table (blueprint chapter 6) holds kind, name, qualified name, signature, doc and position; the queries of the language packs (`symbols.scm`) do not capture attributes. A reader for routes needs that information from somewhere.

## Options

1. **Text scan next to the symbol (proposed).** A small reader in the app crate looks at the source file of a symbol, takes the lines directly above its start (up to the first blank line, at most a fixed number) and matches them against a short fixed list of attribute shapes per language. It runs only when `bridges.suggest` is asked and only for files of the project folder; nothing is stored.
   - Pro: no change of the symbol schema, the language packs or the scan; no cost for projects that never ask; same pattern as the `OpenAPI` and `.proto` readers (read-only, bounded, draft only).
   - Con: shapes are matched as text, so an unusual style (an attribute on the same line as the code, a constant instead of a string, a route built from a base path on the class) gives no draft or a partial one; every new framework needs a new shape in code.
2. **Queries in the language packs.** Each `symbols.scm` captures attributes and annotations, the scan stores them (new table or column), and `bridges.suggest` reads them from the snapshot.
   - Pro: exact syntax tree, the same data could serve other features (entry points for the unused list, ADR 0033 notes on framework use, `find_constants`); base path of a class could be combined with the method route.
   - Con: a schema change (blueprint chapter 6 and the migration of every project database, ADR 0095), a change in every language pack with golden tests, more stored data, and a re-scan before the first suggestion. It touches the write path that ADR 0125 works on. Much larger than the rest of the bridge work.
3. **Nothing.** Users write route rules by hand; the suggestions stay limited to `OpenAPI` and `.proto`.

## Decision

Option 1 now; option 2 stays open as its own ADR if a second feature needs attributes in the symbol table.

1. **Where it lives.** `bridge_routes.rs` in the app crate, like `bridge_proto.rs`. The input is the interface of `bridges.suggest` unchanged; the answer gets drafts with `source` set to the code file.
2. **Which files and what it costs.** The files of the folder project whose ending belongs to a language with a shape in the list: `.cs`, `.java`, `.kt`, `.rs`, `.py`. The search is its own, with limits for source code and not the 20 files of the interface search: depth 6, 50 000 entries, at most 200 code files read per question and at most 512 KB per file (bigger files are skipped). It skips the folders of the interface search (`node_modules`, `target`, `dist`, `build`, `vendor`, `.git`) and the folders of `scan.excluded_folders` of the configuration (`bin`, `obj`, `.git`, `.claude`, `node_modules`, `target`, `dist` by default; the project file has no list of its own), and it does not follow links. The cost of one question is therefore at most 200 files of 512 KB read once; it is paid only when `bridges.suggest` is asked. A limit that leaves files out sets `search_cut` in the answer.
3. **Which shapes (first version).** Per language one table in a consts file: the attribute name, the HTTP method it stands for and the position of the route text. C#: `HttpGet|HttpPost|HttpPut|HttpDelete|HttpPatch` with a string. Java and Kotlin: `GetMapping|PostMapping|PutMapping|DeleteMapping|PatchMapping` with a string (`RequestMapping` has no fixed method and is not read). Rust: `get|post|put|delete|patch` attributes with a string. Python: `@<name>.get|post|put|delete|patch` decorators at the start of a line with a string. A shape is matched only on the line of the attribute, which must begin with the attribute marker (`[`, `@`, `#[`). Anything else is not read.
4. **Where the symbol name comes from.** The reader takes the first line after the attribute (and further attributes) that has the declaration form of the language: C# and Java a name followed by `(` after a return type, Kotlin `fun <name>`, Rust `fn <name>`, Python `def <name>` or `async def <name>`. It does not use the symbols of the scan, so the suggestion works without a scan and without a database. The name only goes into the `symbols` glob of the server side (`*.<name>`), so a wrong guess shows as a rule that links nothing, which the user sees in the rule check.
5. **What a draft is.** A rule of the kind `route`, name `attr-<method in lower case>-<route>`, where every run of characters that are not letters or digits in the route becomes one `-` and leading and trailing `-` are cut (`GET /orders/{id}` gives `attr-get-orders-id`), contract `<METHOD> <route>`, the server side with the language of the file, the path of the file and the symbol that follows the attribute; two routes that give the same name are one draft (the second counts as `already`, as with the other readers); the client side is left empty, as with `OpenAPI` drafts. The user chooses the client language and saves with `bridges.set`.
6. **What it does not do.** No base path of a class is combined with the method route; a route that is not a plain string is left out and counted in `skipped`. No link appears without a saved visible rule (ADR 0126, point 6 is kept: the file is read as text, never run).
7. **Budget.** The bounds of point 2; a file is read once per question. No scan, no database change, no new dependency.

## Consequences

- New: `bridge_routes.rs` with tests per language, constants with the shapes, docs in `docs/bridges.md` and `docs/server.md`, a row in the answer of `bridges.suggest` (`files` gets code files with `operations`).
- If the shapes prove too weak in practice, option 2 is the next step and gets its own ADR with the schema change.
- Not covered: frameworks outside the list, routes assembled at run time, minimal-API style routes that are not attributes (`app.MapGet(...)`), a base path on a class, TypeScript decorators (NestJS `@Get`), and Python routes that name the method in an argument (`@app.route("/x", methods=[...])`). The Python shape can also match a decorator that is no route (`@cache.get("k")`); as a draft that the user sees and accepts, this is tolerated. Missed routes give no draft and no hint; the user writes the rule by hand.
