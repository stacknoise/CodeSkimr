# 0313 – CSS classes are no symbols, and the hint for style sheets stays

Status: proposed (label `blueprint-change`; the decision is Anton's, on a decision card)

## Context

Issue #2374: the classes of a CSS module (`Lists.module.css`, `.ask`) are not indexed. A search for the file or the class returns nothing, so an agent cannot ask CodeSkimr whether a class is used by one component only before it removes it, and the TypeScript compiler does not check that either. The issue names two ideas: index the classes of `*.module.css` as symbols (kind `css_class`) and resolve `styles.<name>` in TypeScript, or at least say in the answer that the file type is not covered.

The second idea is done: since #2420 the error `MCP-202` carries the parameter `not_indexed` when the symbol that was asked for is named like a style sheet, so the agent learns that the file type is out of scope and searches the text instead.

The first idea needs three things at once:

1. A language pack for CSS and a new symbol kind `css_class`. A new symbol kind is a change of the blueprint (rule 9 of `CLAUDE.md`): it reaches the symbol table, the Explorer, the filters, the MCP schemas (the list of tools has a limit of 70,000 characters, `TOOL_LIST_MAX_CHARS` in `crates/mcp/tests/protocol.rs`) and the translations.
2. A reference from TypeScript to the class: `styles.ask`, `styles['ask']` and `className={styles.ask}` must resolve against the classes of the CSS file that the import of `styles` names. The resolver does not follow imports of files that are no code today, and the access by a computed key (`styles[name]`) cannot be resolved at all.
3. A decision about the scope: only CSS modules (the name tells which), or all style sheets, where a class is global and every `className="ask"` string in every file is a possible use.

## Options

1. Keep the hint only (proposed). `MCP-202` says that style sheets are not indexed; an agent checks a class with a text search over the project. No new symbol kind, no new pack, no change to a scan.
2. Index the classes of `*.module.css` as symbols and resolve `styles.<name>` in TypeScript and TSX. Answers the question of the issue exactly for CSS modules, at the price of the three parts above: a new kind (this ADR as the first step), a CSS pack with golden files and an accuracy measurement, and a resolver step for imports of non-code files. A first scan of every project with CSS modules would be a full scan.
3. Index all style sheets, with classes as global symbols and every string that equals a class name as a possible use. Largest effort and by far the most guesses (probable references), so little that an agent can rely on.

## Decision (proposed)

Option 1. The question that the issue asks is rare for an agent that has a text search, the answer of a text search is exact for a name that is used in one convention (`styles.ask`), and the hint already tells the agent what to do. The cost of options 2 and 3 (a new symbol kind through all layers, a new pack, a resolver step, full scans) does not stand against that gain before 2.0. Nothing is built for this ADR; the issue is closed with a reference to it.

If Anton prefers option 2, the work is split into three packages: the ADR for the kind `css_class` (this one amended), the pack with its measurement, and the resolver step for `styles.<name>`; the first scan of a project with CSS modules is then a full scan.

## Consequences

- No change to the code, the data or the scans; `MCP-202` keeps `not_indexed`.
- CSS classes stay out of Explorer, impact and unused-code answers; `find_unused` reports no unused CSS classes.
- The decision can be reopened with a measurement: how often agents ask for a style sheet, which `mcp-stats` shows.
