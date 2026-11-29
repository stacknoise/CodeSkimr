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
2. **Which files.** The files of the folder project whose ending belongs to a language with a shape in the list: `.cs`, `.java`, `.kt`, `.rs`, `.py`, `.ts`. The search uses the same limits as the interface file search (depth, entries, bytes, number of files per kind) and reports `search_cut`.
3. **Which shapes (first version).** Per language one table in a consts file: the attribute name, the HTTP method it stands for and the position of the route text. C#: `HttpGet|HttpPost|HttpPut|HttpDelete|HttpPatch` with a string. Java/Kotlin: `GetMapping|PostMapping|PutMapping|DeleteMapping|PatchMapping|RequestMapping`. Rust: `get|post|put|delete|patch` attributes with a string. Python: `<name>.get|post|put|delete|patch` decorators with a string. Anything else is not read.
4. **What a draft is.** A rule of the kind `route`, name `attr-<method>-<route with `/` and `{}` replaced>`, contract `<METHOD> <route>`, the server side with the language of the file, the path of the file and the symbol that follows the attribute; the client side is left empty, as with `OpenAPI` drafts. The user chooses the client language and saves with `bridges.set`.
5. **What it does not do.** No base path of a class is combined with the method route; a route that is not a plain string is left out and counted in `skipped`. No link appears without a saved visible rule (ADR 0126, point 6 is kept: the file is read as text, never run).
6. **Budget.** Same bounds as the other readers; a file is read once per question. No scan, no database change, no new dependency.

## Consequences

- New: `bridge_routes.rs` with tests per language, constants with the shapes, docs in `docs/bridges.md` and `docs/server.md`, a row in the answer of `bridges.suggest` (`files` gets code files with `operations`).
- If the shapes prove too weak in practice, option 2 is the next step and gets its own ADR with the schema change.
- Not covered: frameworks outside the list, routes assembled at run time, minimal-API style routes that are not attributes (`app.MapGet(...)`), and a base path on a class.
