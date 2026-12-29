# 0313 – The classes of CSS modules are symbols, and `styles.name` resolves to them

Status: accepted (Anton, 29 December 2026, decision card, option "Klassen von *.module.css"; label `blueprint-change`)

## Context

Issue #2374: the classes of a CSS module (`Lists.module.css`, `.ask`) are not indexed. A search for the file or the class returns nothing, so an agent cannot ask CodeSkimr whether a class is used by one component only before it removes it, and the TypeScript compiler does not check that either.

Since #2420 the error `MCP-202` carries the parameter `not_indexed` when the symbol that was asked for is named like a style sheet (`NOT_INDEXED_ENDINGS` in `crates/mcp/src/consts.rs`), so the agent learns that the file type is out of scope. That is a hint, not an answer.

Making the classes symbols needs three things at once:

1. A language pack for CSS and a new symbol kind `css_class`. A new symbol kind is a change of the blueprint (rule 9 of `CLAUDE.md`): it reaches the symbol table, the Explorer and its filters, the MCP schemas (the list of tools has a limit of 70,000 characters, `TOOL_LIST_MAX_CHARS` in `crates/mcp/tests/protocol.rs`) and the translations.
2. A reference from TypeScript to the class: `styles.ask`, `styles["ask"]` and `className={styles.ask}` must resolve against the classes of the CSS file that the import of `styles` names. ADR 0146 resolves `import * as ns` and `import x from` to the file for the files of code; a style sheet is not in its list of extensions, and a default import of a style sheet is the whole file, not a symbol that `export default` names.
3. A scope: only CSS modules (the name `*.module.css` tells which), or all style sheets, where a class is global and every string that equals a class name is a possible use.

## Options

1. Keep the hint only. No new kind, no new pack, no change to a scan.
2. Classes of `*.module.css` as symbols and `styles.<name>` resolved in TypeScript, TSX and JavaScript (decision).
3. All style sheets, classes as global symbols, every matching string a possible use. The largest effort and by far the most guesses.

## Decision

Option 2, in three work packages, each with its own pull request.

**Package 1: the kind.** `SymbolKind` gets `CssClass` (label `css_class`, `KIND_CSS_CLASS`). It is a member kind: it has a text of its own (a content hash, as a constant has), it is no type and no callable, and its parent is the module symbol of its file. The Explorer shows it with its own icon and filter entry, the MCP schemas that list the kinds (`search_symbols`) name it, the labels exist in German and English, and `docs/language-packs.md` lists it. No existing data changes.

**Package 2: the pack.** `languages/css` (`tier = "basic"`, the grammar `tree-sitter-css`, a new dependency with the label `new-dependency`) reads the files `*.module.css` only; any other style sheet stays unread, as today. As for every file, the pack gives the module symbol of the file, the parent of its classes. A class selector (`.ask`, also as part of a compound selector such as `.ask:hover` or `.list .ask`) gives one `css_class` symbol per distinct name and file, at the first place the name occurs (the key `unique_kinds` of the pack); the other places of the name in that file are no references, a declaration is no use. Rules inside `@media` and `@supports` count; `:global(.name)` does not (it names a class outside the module, the key `symbols_not_inside` of the pack leaves it out). The pack lists the extension `module.css`, so the language of a file is decided by the longest ending of its name. Golden files and an accuracy measurement as for every pack (`docs/accuracy.md`).

**Package 3: the resolution.** The packs of TypeScript, TSX and JavaScript read `import styles from "./x.module.css"` and `import * as styles from "./x.module.css"` as a binding to the file (ADR 0146 point 3, extended by the extension `.css` for an import that names the file with its extension and by the default import of a CSS module as the file itself). `styles.name` and `styles["name"]` resolve as `certain` to the `css_class` `name` of that file when the file holds exactly one; `styles[expression]` and a destructuring (`const { ask } = styles`) are not resolved (a probable reference to every class of the file is not made). `composes: other from "./b.module.css"` in a CSS module is a reference to the class `other` of `b.module.css`, resolved the same way (it needs the file of the specifier, so it belongs here and not to package 2). A name that the file does not hold is a reference that stays unresolved, as for any other import. The incremental scan follows ADR 0146 (point 5 of its implementation status): when a `*.module.css` file comes or goes, the files of TypeScript, TSX and JavaScript whose imports could name it are analysed again (`FileAnalyzer::files_naming_moved`), so the extension `.css` joins the words of the text comparison and the languages count together, as they do for code files.

Not an option here: `className="ask"` as a string in a file that does not import the module (global classes), the other style sheets, Sass or Less modules, and CSS in JavaScript.

## Consequences

- `find_usages`, `find_unused`, `impact_of_change` and the Explorer answer for the classes of CSS modules. `find_unused` reports the classes that no `styles.name` reaches.
- A project with CSS modules needs a full scan after the change; the notes of the release say so. `MCP-202` keeps `not_indexed` for the style sheets that stay unread.
- One new dependency (`tree-sitter-css`) and one new pack folder; the size of the program grows by the grammar.
- The accuracy of the CSS pack is measured on public projects with CSS modules (for example `*.module.css` files of public TypeScript projects) before package 3 is merged; a change that makes the figures of TypeScript worse stops.
- The packages are merged in the order 1, 2, 3.

## Implementation status

Package 1 (#2515): the kind `css_class`. Package 2 (#2517): the pack `languages/css`. Package 3: `import styles from "./x.module.css"` and `import * as styles` bind the name to the module of the file (new captures `@binding` and `@of_module` in `references.scm`, a binding counts only for a specifier that ends with an entry of `bound_extensions` in the `[module_paths]` of the pack, `module.css`), `styles.name` and `styles["name"]` read the class of that file, `composes: a from "./b.module.css"` reads the class `a` of `b.module.css`. The class of a CSS module is never the target of a bare name: the resolver drops the kind from every group unless the occurrence has the namespace of a module as its receiver. The CSS pack gets the family `ecmascript` so that scripts see its symbols. Incremental scan: a style sheet that comes or goes is a moved file with an extension that the pack of the importer does not know, so all files of that language are analysed again; no word comparison for `.css` was added (a later optimisation). Not read, as decided above: `styles[expr]`, destructuring, `composes: a` in the same file. The measurement is in `docs/accuracy.md`.
