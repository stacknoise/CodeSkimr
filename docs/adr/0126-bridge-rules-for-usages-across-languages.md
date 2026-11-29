# 0126 – Bridge rules for usages across languages

Status: accepted (card of the product owner on 2026-11-29: option 3, declared rules first, suggestions from known contracts later; follow-up of roadmap item 4.8 "Sprachübergreifende Verwendungen")

## Context

Level 1 and level 2 (ADR 0033) find usages inside one language. Many real projects call across a language border:

- a TypeScript client calls an HTTP route that a C# or Rust controller serves;
- a Python script starts a command line tool of the same repository;
- a front end reads a key of a configuration or translation file that the back end defines;
- a message name or event name is sent in one language and handled in another.

In all these cases the two sides share **no symbol**, only a *contract*: a route, a name, a key or a schema. SCIP indexers cannot see it, and level 1 finds nothing, so `find_usages` and `impact_of_change` show "unused" for a symbol that another language uses. The product owner ranks missing usages above a few wrong ones (ADR 0033).

## Options

1. **Declared bridge rules (user writes them).** The project says in `.codeskimr.toml` which contract links which symbols, for example "the route `GET /api/orders/{id}` links the function `orders::get` and every call of `getOrder` in `web/`". Precise, no guessing, but work for the user.
2. **Automatic bridges from known contracts.** CodeSkimr reads OpenAPI files, `.proto` files and route attributes and links both sides itself. Less work for the user, but each contract kind needs its own reader and false links are possible.
3. **Both, in steps.** Declared rules first (one mechanism, small), then readers for the most common contract kinds that produce the same rules as a suggestion the user can accept.
4. **Nothing.** Cross-language usages stay unseen; the unused list gets a note for symbols with a public contract.

## Decision

Option 3, in this order.

1. **A bridge is a rule with two sides and a kind.** `kind` is `route`, `key`, `name` or `command`. Each side is a pattern over symbols (language, path, name). A rule never changes level 1 or level 2 references; it adds references of its own.
2. **Bridge references carry their origin.** A new value `bridge` for the origin of a reference, next to level 1 and level 2. They are never `certain` in the sense of ADR 0033 and are shown as "via bridge" with the rule that produced them. `find_usages`, `impact_of_change`, REST and UI count and show them separately, like unverified results.
3. **Resolution happens when asked, inside one project (one database, ADR 0095).** The links are worked out from the symbols of the snapshot (`link_bridges`) the first time a bridge is asked for, and kept in memory for that snapshot. Nothing is written to the database and the scan is not touched. A change of a rule or a new snapshot makes the next question work them out again. (First written as "at scan time"; changed on 2026-11-29 before any code relied on it: an incremental scan holds only the new symbols while it writes, so a scan-time pass would have to run inside the store, in the write path that ADR 0125 works on. If the work per question turns out too slow on a very large project, the links can be stored later with their own ADR.)
4. **One project first.** A bridge runs inside one project. A link between two projects belongs to "Projekte verknüpfen" (roadmap 4.11 B) and gets its own ADR; this ADR keeps its rule format usable for it.
5. **Rules live in the project folder** (`.codeskimr.toml`, like the layer rules) and stay when the project is removed. The console (`codeskimr bridges list|check`) and the UI show and check them; a rule editor follows the pattern of the rule dialogs of the UI.
6. **Only reading.** Rules never write code and never run it. A rule file is untrusted input: patterns are matched as plain text or a bounded glob, never as a regular expression of unbounded cost, and a rule that matches more than `bridges.max_links` places is refused with an error code (to be registered).
7. **Budgets.** The work of the first question for a snapshot (reading the symbols and working out every rule) must stay below 5 % of the time of a full scan of the 100 000 line corpus; later questions of the same snapshot are answered from memory. The budget is measured in the package that builds the pass and is not loosened afterwards. Only the links are kept in memory, not the list of symbols, and they go with the snapshot.

## Decided question

Should a bridge be declared by the user only, or should CodeSkimr also suggest bridges from OpenAPI, `.proto` and route attributes? The product owner chose option 3 on 2026-11-29: the declared rule is the base, and every automatic reader only writes rules the user can accept, so no link appears without a visible rule.

## Consequences

- New: bridge rules and their parser (domain), the bridge pass (application), a port that reads the symbols of a snapshot for the pass, the origin `bridge` in the answers of `find_usages` and `impact_of_change`, texts in de and en, a page "Bridges" with rule list and explorer jump from every symbol.
- Possible packages (estimate, not measured): 1 rule format and parser, 2 bridge pass, symbol port and cache in memory, 3 answers in MCP, REST, CLI, 4 UI list and dialog, 5 readers for OpenAPI and routes as suggestions. Small enough for 4 to 5 PRs.
- Not covered: type-safe links over a contract (CodeSkimr does not check that the types match), links over the network between two servers, and links between two projects.
- The blueprint chapters 9 (references), 10 (answers and interfaces) and 11 (the new error code) get an addendum in the first package.
