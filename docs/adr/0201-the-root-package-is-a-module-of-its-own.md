# 0201 – The root package is a module of its own

Status: accepted (Anton, 7 December 2026: option "own package with an ADR", then "fixed name (Wurzel)" on the card of the same day). Label `blueprint-change`. Changes ADR 0119 (the root package has no name) and the namespace graph of ADR 0108/0193.

## Context

On the corpus abap2xlsx the dependency matrix shows only `not_cloud`, `test.run` and `test`. The symbols that lie directly in the starting folder (`src/`) belong to no namespace, because their qualified names carry no package (ADR 0119: "the root package has no name"). The namespace graph counts only references between two namespaces and leaves a symbol without a namespace out. So the root package, which holds most of the code of an ABAP project, is missing in the matrix, the map, the bundled edges and the MCP tools. The explorer shows it as "(Wurzel)" / "(root)". The same holds for every language whose top level has no namespace (C, C++, scripts, a project that is one flat folder).

The question was whether the real name of the root package can be shown. It cannot be read from the repository: `package.devc.xml` of abapGit holds the description (`CTEXT`) of a package and its settings, not its name. The name of the root package is stored in the SAP system, with the link to the repository, and the folders below it are named after it only in the logic `PREFIX`. ADR 0119 already takes the names of the sub packages from the folders for this reason.

## Decision

1. **A fixed module.** Every symbol that sits in no namespace or module belongs to the module `(root)` (constant `ROOT_MODULE_NAME` in `codeskimr_domain::consts`, no separator in it). The name is the same for all languages and does not depend on the language of the user interface. Screens show it with the text `explorer-namespace-root` ("(Wurzel)" / "(root)"); the stored and exchanged name stays `(root)`.
2. **Where it counts.** `namespace_graph_with_files` puts such symbols into `(root)`, counts their types and files, and counts references between `(root)` and the other modules like any other edge. `NamespaceOwners::owner_of` answers `(root)` for a name without an enclosing module when the graph has the module. The matrix, the map, the bundled edges (ADR 0193), the cycles and coupling (ADR 0108), the places of an edge and the MCP tools (`graph.modules`, `get_dependencies`, `find_cycles`) get it through the graph, without own code. The module has no files of its own in the sense of a folder: its files are those that hold its types.
3. **Layers and rules (follow-up, done in the package of issue #1493).** Layers and architecture rules compare the qualified name of a symbol with the namespaces of a layer (`Layer::owns`, `is_within`). A symbol of the root has no namespace in its name, so a layer can not list `(root)` yet: the name alone does not tell a root symbol from a symbol of a namespace that no scan has seen. This ADR therefore changes nothing for layers and rules: a root symbol belongs to no layer, as before, and no rule is evaluated for it. A layer that lists `(root)` needs a lookup of the module of a symbol by its id (the graph holds it) in the layer check; it is a separate package (issue linked in the PR), with its own tests, and does not block this one. Layer suggestions (ADR 0109) work on the graph and may propose `(root)` as a module, which the layer editor then shows as not yet usable.
4. **The module appears only if it holds something.** As for every namespace, `(root)` is left out when it holds no type and has no edge. A project that has no namespaces at all (C) shows one module `(root)` and no edges.
5. **Names do not change.** Qualified names of symbols stay as they are (ADR 0119): `(root)` is a name of the graph, not a prefix. No full scan is needed; the graph is built from the stored symbols and kept per snapshot.
6. **The real package name stays out.** A name read from the SAP system or typed by hand is not part of this ADR. A later ADR may let the project file give the root a display name (`root_name` in `.codeskimr.toml`); it would be a label and would not replace the fixed name.

## Consequences

- The matrix of abap2xlsx shows the root package with its edges to `not_cloud`, `test` and `test.run`; the numbers of the other edges do not change.
- Projects of other languages get one more module where code lies outside every namespace. A C# project whose files have no namespace shows `(root)` too. Rust modules and Java packages are not affected: every file there has a module or package symbol.
- Cycles through the root become visible (a package that calls the root, which calls it back).
- Existing layers keep their meaning: a symbol in the root belonged to no layer before and still does (point 3).
- Documentation: blueprint 15 (namespace map), `docs/language-packs.md` (naming, root), the user manual (one sentence in the dependencies chapter, product description only), the MCP tool descriptions. Tests: a graph with root symbols, `owner_of`, the storage graph (`graphs_equal`), an MCP answer and the matrix with the corpus.

## Update: layers and rules (issue #1493)

A layer that lists `(root)` owns every symbol that has no enclosing namespace in the namespace graph of the snapshot (`NamespaceOwners::is_root`, `Layer::owns_in`). The layer rules (`rules`), the check CHK-103 and the layer graph of the snapshot use it; a layer without `(root)` behaves as before. Names that only display a layer (explorer grouping, symbol panels) still use the name alone; they are a separate package.
