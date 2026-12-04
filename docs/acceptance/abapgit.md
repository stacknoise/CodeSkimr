# Acceptance: ABAP through abapGit folders (ADR 0113)

State of 2026-11-28, `main` with packages 1 to 3b merged (#820, #823, #830, #842). Verdict: **met for the basic tier**; the open points are listed at the end and have issues.

| Criterion | Verdict | Evidence |
| --- | --- | --- |
| The ABAP pack reads classes, interfaces, methods, functions and forms; names are folded to lower case | met | golden files and tests of the pack (`crates/adapters/parsing/tests/abap.rs`), highlight test |
| The pack is checked against a public repository | met | corpus `corpus/abap/corpus.toml` (abap2xlsx, pinned commit: 103 files, 101 classes, 11 interfaces, 1155 methods, 4 forms), counts checked against an independent count of the syntax tree. The source is fetched for the test only and never checked in or shipped (internal use) |
| An abapGit repository is recognised and its objects counted by type | met | `codeskimr_application::abapgit` (8 tests), `scope.get` field `abapgit`, console line of `scope` (tests in `ui_commands/scope_tests.rs`) |
| The project page shows what the repository holds | met | card on the tab Scope (`AbapGitCard`, two tests) |
| The explorer shows package, class and method | met | `explorer_tests.rs` (packages read from the qualified names, programs on the package, files in the starting folder), `outline` test of the store (module named after its file or after a package), `parsing/tests/abap_packages.rs` (ADR 0119) |
| Syntax highlighting of `.abap` files | met by tests only | `languages/abap/highlights.scm` with the highlight test of the parsing crate; the source column was not looked at with an ABAP project in this run |

Known limits (also in the ADR): no visibility; complexity counts decision keywords; references by name only in the first version (since ADR 0178 also type uses, base types, receivers, declared types, `CALL FUNCTION 'X'` and overrides, see below; still not `SUBMIT`, `INCLUDE`, events, the constructor behind `NEW`); three files of the corpus have grammar errors (`zcl_excel`, `zcl_excel_ranges`, `zcl_excel_worksheet`, at a variable called `ranges`); the package is the folder relative to the starting folder, and its description from `package.devc.xml` is shown only for folder projects, not for Git projects; a Git project whose `STARTING_FOLDER` is not `src` is not recognised as abapGit, and the tab "Scope" says so (`abapgit_unrecognised`).

Not done in this run: the screens were not clicked through by hand with a real SAP project (the end-to-end test `web/e2e/ui-abapgit.spec.ts` drives the real server with a small abapGit folder written for the test and writes the screenshots `docs/screenshots/abapgit/` in all three themes: window "New project" with its hint, card on the tab "Scope", package tree of the explorer). Mock 27 (`docs/mocks/AbapGit.html`) was drawn after the screens, from them; the original draft is not in the repository. Hint in the window "New project" (issue #843): built (`scope.inspect`, `AbapGitHint`), but only a repository with `.abapgit.xml` gets it. Open: none for the package names (#845, #846 done with ADR 0119, see below).

## ADR 0119: packages as namespaces

Verdict: **met**. A package is the folder of a file below the starting folder, its parts joined with `.`; the module graph, the layers, the rules and the explorer all use that name.

| Criterion | Verdict | Evidence |
| --- | --- | --- |
| Symbols are named `zfoo.zbar::zcl_box=>run`; the module of a file is named after its package | met | `parsing/tests/abap_packages.rs`, unit tests of `package.rs` |
| A changed `STARTING_FOLDER` leads to a full scan | met | naming-rules record ends with `starting_folder=...` (`scan.rs`, `abap_packages.rs`) |
| The module graph has one node per package | met | `namespace_graph.rs` (ABAP case) |
| A layer can own a package, the root package is not offered | met | `domain/tests/layer.rs`, `ui_commands/scope_tests.rs` |
| A rule names a package and finds the objects below it | met | `application/tests/rules.rs` |
| Nothing is lost against the earlier naming | met | corpus abap2xlsx scanned on `main` and with the change: 4630 of 4630 references identical, names 1376 to 1361 (the root-package files keep their path), 87 under `not_cloud::` |

Limits: the first scan after the update is a full scan for every project (the ABAP pack is new since 1.0); a file directly in the starting folder belongs to no package and keeps its path as module name; moving a file between packages renames its symbols. The explorer tree looks the same as before, so the screenshots of `docs/screenshots/abapgit/` were not regenerated.

## ADR 0178: resolution

Verdict: **met for classes, interfaces, methods, constants and function modules; open points have issues.** Measured on abap2xlsx with `tools/accuracy/abap_coverage.py` (2026-12-04), before and after:

| Measure | Before | After |
| --- | --- | --- |
| Class or interface written as `TYPE REF TO`, `name=>`, `INHERITING FROM`, `RAISING`, ... with a reference (1,974 places) | 0 % | 100 % |
| Calls `obj->m( )` of an object with one declared project class: the right method among the targets | 810 of 902 calls with a target | 932 of 935 |
| ... of them `certain` | 98 | 820 |
| ... pointing to other methods as well | 92 | 3 |
| Calls with a `certain` target in the whole corpus | 745 | 1,761 |
| Places that match several symbols (`RES-301`) | 576 | 195 |

The remaining `probable` calls are calls through an interface or through a base class with redefinitions, which is how the resolver reports a dispatch (ADR 0033). Limits: where a file declares one name with several types, the latest declaration is used; a structure component in front of `->` (`ls-ref->m( )`) is read as a receiver named after the component; the type of a method result is not known.
