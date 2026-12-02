# Reference resolution, level 1 (WP-30)

Blueprint 9.2. The resolver turns the names that the analysis found (`PendingReference`) into `Reference` rows with a confidence. It lives in `crates/application/src/resolve/` (`ScopedResolver`, wired in `crates/app/src/wiring.rs`) and sees only the global symbol table and the pending names, never a syntax tree (ADR 0013).

## What the parsing adapter adds

`references.scm` also reports facts that only the tree knows (`crates/adapters/parsing/src/references.rs`, `scopes.rs`):

- **Locals and parameters** (step 1). A bare name that a local variable or parameter of the enclosing scope hides, declared before the use, is not a reference to a symbol and is dropped.
- **Receiver** (step 3). For `receiver.name` the pending name carries a `Receiver`: `Typed` (a variable with a declared type in the file, or an initializer that names the type: `new Foo()`, `(Foo)x`, `x as Foo`), `Named` (a name as written, often a type for static access), `Own` (`this`), `Base`, or `Unknown` (there is a receiver but its type is not written: `var x = make()`, a call result, a chain). Fields and properties declared in the same file give the type of a receiver, but a use of them stays a reference.

- **The file an import names** (ADR 0146, `crates/adapters/parsing/src/modules.rs`). A pack with the table `[module_paths]` (`config`, `extensions`, `index`; see `docs/language-packs.md`) captures the module of a named import with `@module`. The adapter turns it into a file of the project: a relative specifier (`./x`, `../x`) from the folder of the importing file, any other from the `paths` and `baseUrl` of the nearest `tsconfig.json` above the file (`extends` is followed up to 5 files deep; comments and trailing commas are allowed; nothing in it is run). The extension may be left out (`./x.js` also finds `x.ts`), a folder stands for its `index` file, and a file whose real place lies outside the project folder is never taken. When a file is found, the import occurrence names the module of that file (the path with the separator of the pack, `src.config.settings`), exactly as an import of a namespace does: the resolver widens what the importing file sees by that module, so a name that two files declare is `certain` when only one of them is imported, and the layer edges (blueprint 6.1, #464) find the dependency without level 2. A specifier that names no file (a package, a file that is not there, a path that leaves the project) keeps the plain name as before. The line of the import itself then points to the file (the module symbol), not to the name: `find_usages` of a symbol shows it among the users of that file. Default imports (`import x from`) and namespace imports (`import * as x from`) are not read by their path yet, and neither are re-exports.

## Order of the resolver

Three passes, because later ones need what earlier ones found: imports, then inheritance (base lists), then everything else.

1. A receiver gives the types in which the member is searched, with their base types (nearest type first). A receiver of a type outside the project finds nothing: its members are never mistaken for project symbols of the same name. This holds for a declared type, and for a receiver name that no project symbol bears (`Console.WriteLine`). A receiver of unknown type (`Unknown`, or a name that is a variable or member of unknown type) tells nothing, and the member falls back to the last resort: the name alone, never more than `probable`, and the enclosing type is not searched for it. If that name belongs to members of types that have nothing to do with each other, all of them are reported as `probable`: level 1 never drops a candidate (ADR 0033, which reversed the ambiguity rule of PR #133), because a missing usage spoils an impact analysis. The reference is stored with `verified = false`; the callers (usages, impact, UI, MCP) show it as unchecked and count it apart. A receiver type that itself was found only by the last resort still gives a `certain` member if the member is found in it.
2. Without usable receiver: the enclosing symbols from the inside out (members of the enclosing type and its bases, enclosing namespaces including their parent namespaces), then the namespaces the file imports.
3. Last resort: the name alone.

Which kinds a name can point to depends on the kind of occurrence (`resolve/kinds.rs`); a name in a value position that is a type is reported as `type_use`, a base type that is an interface as `implement`.

## Confidence

`certain`: one candidate found in steps 1 to 4. `probable`: several candidates (all are stored), the last resort, a member of an interface or trait (the implementation is unknown), or a dispatch: if the target is a method, property or event that subtypes replace or implement, the members of those subtypes are added as candidates (a call through an interface or base class can end up in any of them). `RES-301` is not reported yet. A reference that is resolved again in an incremental scan keeps its earlier confidence, and the kept base lists are resolved again so that the hierarchy is complete (`docs/incremental-scan.md`).

## Uses in test files

A call, read, write or type use in a test file is reported with the kind `test` (issue #406). The test files of a language are the `test_patterns` of its pack (globs on the path relative to the project, `**` crosses folders). Imports, base types and overrides keep their kind, because they decide what a file sees and what a type inherits. A use from a symbol that the pack marked as a test (ADR 0141: `#[test]`, `#[cfg(test)]`, `@Test`, `[Fact]`, a `unittest.TestCase` class; see `[test_code]` in docs/language-packs.md) gets the kind `test` as well, wherever its file lies, and so does every use inside such a symbol. A symbol that lies in a test file, or that is marked as a test, is no target of a name written in code that is no test (issue #469): test helpers do not ship, so a library call of the same name (`request.headers()`) is not taken for the helper, which showed as a false edge on the dependency map. A test file may use the helpers of other test files. `find_usages` leaves `test` references out unless `include_tests` is set, and neither do coupling, the usage counts and the layer graph (issue #430). The resolve stage asks the analysis port (`FileAnalyzer::is_test_file`) for every file of the scan, changed or kept, so a full scan and an incremental scan give the same kinds.

## Known limits (follow-up work)

- The type of a method result (`var x = svc.Make()`) is not known: the pack does not report return types. A call on `x` is `probable`, for every type that has the name.
- Overloads are not told apart (no argument counts), so a call of an overloaded method is `probable`.
- Extension methods, `using static`, generic type parameters and members reached through a chain (`a.b.c()`) fall back to the last resort or to nothing.
- A change of `test_patterns` (or an upgrade that brings other patterns) changes the recorded rules of the packs, so the next scan is a full scan and re-resolves every reference (issue #429). Level 2 does not know the test files yet: a use that level 2 has verified in a test file keeps the kind of the index (`call`, `read`, `type_use`), not `test`.
- Resolution is sequential; ids are handed out in a fixed order.

## Level 2 (ADR 0033)

Level 2 references come from SCIP indexes of the language tooling and replace the level 1 references at the places where they answer; they are `certain` and `verified`. Level 1 references of a covered file where level 2 found nothing stay, unchecked. The import (decoder, mapping, replacing per file) is `crates/adapters/scip`, see `docs/level2-import.md`. It is not wired into the scan yet.

## Ambiguous references (`RES-301`)

A place in the code that matches several symbols and that level 2 has not checked is stored with all its targets as `probable`. A scan counts these places and reports **one** warning `RES-301` with the number, not one message per reference: the summary of `codeskimr scan` shows the line, `--json` has it under `warnings`, and the log has the event `scan_warning`. The count covers all references of the snapshot, kept and changed ones, so a full and an incremental scan report the same number. A call through an interface, a trait or a base type that may end in an override counts too, because its place has several targets, not only a tie between equal candidates. The kind of the reference does not matter: one place whose targets differ in kind (a call and a type use) is still one place. It is counted after level 1; the references that level 2 verifies later are not part of it. The summary of `codeskimr scan` adds a second line to it: the share of these places among all places that refer to a symbol, and the five names that are ambiguous most often (ADR 0163). The names are only known to the scan that ran; the snapshot keeps the count. A scan that keeps the count of untouched files does not read those places and shows the count only.
