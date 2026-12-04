# 0146 – TypeScript imports resolve to the file they name, with the path aliases of the tsconfig

Status: accepted (issue #1057; the product owner chose "both" on 2026-12-01: resolve the aliases, and name dependencies that are only probable apart; he accepted the ADR on 2026-12-01)

## Context

Issue #1057: on a TypeScript project whose imports use a path alias (for example `import { settings } from "@/config/settings"` with `"@/*": ["src/*"]` in `paths`) `get_architecture` shows the layers and an empty `dependencies`. The edges between layers count only `certain` references (#464). The pack of TypeScript captures an import by the *imported names* (`import_clause`, `import_specifier`, `namespace_import` in `languages/typescript/references.scm`), never by the module it comes from. The resolver therefore cannot tell which file `settings` comes from: it finds every symbol of that name, and a name with more than one candidate, or only a global one, is stored as `probable` (`RES-301`). Between folders all references end as `probable`, so no edge is `certain` and the answer reads like "no dependencies". Level 2 (`scip-typescript`) would fix it, but it is off by default (ADR 0033, 0076).

The same gap exists for relative imports (`../data/site`): the path is not read either. The aliases of a `tsconfig.json` (`paths`, `baseUrl`) only make it visible, because in a project that uses them nearly every import across folders is written that way.

## Decision

1. **The import knows its module.** For the packs of TypeScript, TSX and JavaScript, an import occurrence carries the text of the module specifier (`from "…"`, also `import "…"` and `require` is left out). `PendingReference` gets an optional `module`; a language without it is not changed. The capture lives in `references.scm` of the pack, so no language is named in code (blueprint 4.2).
2. **The specifier becomes a file.** Relative specifiers (`./`, `../`) are resolved against the folder of the importing file. Other specifiers are matched against the aliases of the nearest `tsconfig.json` above the importing file (`compilerOptions.paths` with one `*`, relative to `baseUrl` or to the file, and `baseUrl` itself), following `extends` inside the project, at most `scan.max_tsconfig_depth` (default 5) files deep. The target is tried with the extensions `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs`, then as a folder with `index.` and the same extensions. The first existing file of the scan wins (aliases with several targets are tried in the order written). A specifier that matches nothing (`react`, a package) stays a library import: nothing changes for it.
3. **A resolved import is certain, if the name is there.** When the specifier names a scanned file and exactly one symbol of the imported name is declared in that file (for `import { a as b }` the name before `as`, for `import a from` the default export, which is the symbol that `export default` names, and for `import * as ns` the file as a namespace, so `ns.a` resolves to the symbol `a` of that file), the import reference and the uses of that name in the importing file resolve to it as `certain` (the `imports` map of the resolver then holds the file, not only a namespace). If the file has no such symbol (a re-export, a generated name), the reference is resolved as today; nothing is made `certain` that the file does not declare. Re-exports (`export { x } from`, `export * from`) are not followed in this decision.
4. **The tsconfig is read, not run.** The file is parsed as JSON with comments and trailing commas; nothing in it is executed or fetched. Only files inside the project folder count: a path that leaves it, and a link (symlink) to a place outside it, is never opened (as for the paths of the MCP tools, S-05). A file that cannot be read or is invalid gives no aliases for that part of the project and one entry in the `left_out` list of the scan report (`path`, a new code `tsconfig_unreadable`, `kept: true`; ADR 0085), no error. The tsconfig files are already `manifest_files` of the pack; a change of one makes the next scan a full scan (ADR 0086).
5. **The other half of the choice.** `get_architecture` and the layer view name the dependencies between layers that are only `probable` apart from the certain ones (the same way as `unresolved_uses`, ADR 0136), so an empty `dependencies` is never read as "none" when only probable ones exist. This is a separate work package, issue #1061, and does not wait for the resolution above.
6. **Tests are synthetic.** The tests of this decision use small invented projects (a `tsconfig.json` with `paths`, three files); no code of a real project goes into the repository (ADR 0017).

## Not decided here

- Following re-exports and barrel files (`index.ts` that does `export * from`).
- `package.json` fields `imports` and `exports`, and aliases of bundlers (Vite, webpack, SvelteKit `$lib`) that no tsconfig names.
- The same step for other languages; Python and Java already read the path of an import.

## Implementation status

The first implementation (#1076) covers named, default and namespace imports (`import { x }`, `import x`, `import * as x`; the latter two since #1077), relative paths and the aliases of the tsconfig, with a fixed `extends` depth of 5. Parts of this ADR follow in issue #1077: the `left_out` entry `tsconfig_unreadable`, the setting `scan.max_tsconfig_depth`, and the full scan after a change of a tsconfig or of a file it extends (the `manifest_files` of a pack only decide the project roots today; no scan mode follows from them). A tsconfig larger than 1 MiB counts as unreadable. What an import names depends on which files exist, so an incremental scan that sees a file come or go in such a language analyses all files of that language again (port `resolves_imports_by_file`). This is correct but costs time on large TypeScript projects whenever a file is created or deleted; analysing only the files whose imports could name the file is a refinement in #1077. Until then an unreadable tsconfig gives no aliases and the imports stay plain names.

## Consequences

- A TypeScript project with aliases gets edges between its layers without level 2, and `certain` replaces `probable` for the names it imports, which also raises the precision of `usages`, `impact` and `unused` for them.
- The scan reads one more file per tsconfig and resolves one specifier per import; the budget "scan 100k lines under 1 s" stays and is checked with the benchmark of the TypeScript corpus.
- The accuracy of TypeScript (`docs/accuracy.md`, at least 99 % for level 1 as stated there) is measured again after the change and the table is updated; a worse result stops the change.
- `docs/languages.md`, `docs/accuracy.md` and the TypeScript pack documentation say what is resolved and what is not.
