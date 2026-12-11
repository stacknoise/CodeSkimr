# 0207 – Go moves to the full tier, with scip-go as its level 2 indexer

Status: accepted (decision card of the product owner on 2026-12-10, option "Annehmen"). Label `blueprint-change` (blueprint 8.2 lists the full-tier languages, 17.2 names the corpora; ADR 0011 left Go for "after 1.0 when needed").

## Context

Go is a basic-tier pack (`languages/go/`, ADR 0011 and 0020): types, functions, methods with their receiver (ADR 0042), spans, lines, decision points and calls by name. It has no members (struct fields, interface methods, constants), no visibility, no documentation, no type uses, no imports and no corpus. The product owner asked on 2026-12-10 to bring Go to the full tier (blueprint 8.2) and to start Swift and R afterwards, each in its own ADR (0208 and 0209).

What is easy in Go: the grammar is small, there are no macros and no preprocessor, visibility follows the capital letter of the name, `gofmt` makes layout uniform, one folder is one package and `go.mod` names the module path. What is hard: interfaces are satisfied without a declaration (no `implements`), a method set depends on embedding, `x.f` means a field, a method or a package member depending on the type of `x` (needs types), and generics need instantiation to be exact. Level 1 cannot settle these; level 2 can.

Checked on 2026-12-10 in the cloud container (Go 1.24): `scip-go` 0.2.10 (Apache-2.0, the project moved to `github.com/scip-code/scip-go`, the old path no longer installs) indexed `spf13/cobra` (36 files) in 7 s and wrote 1.6 MB, including implementation relations. It is a Go program, so it runs wherever the Go toolchain runs, Windows included. The Windows run and the container run are not measured yet (see 8).

## Options

1. Stay basic. Cheap, but Go has no members, so a struct or an interface is a name without content.
2. **Full tier at level 1 plus scip-go at level 2** (chosen): the same shape as Java, C# and Rust.
3. Level 1 only, even if the full tier is reached. Rejected: without types the share of `probable` uses of methods and fields stays high, and interface implementations cannot be found at all.
4. Write an own resolver on `go/types`. Rejected: it would be a second tool chain to maintain next to `scip-go`, which already does it.

## Decision

1. **Scope of the full tier (level 1).**
   - Kinds (existing kinds only): `package` clause as `namespace`, `struct`, `interface`, `type_alias` (`type A = B` and defined types `type A B`), `function`, `method` (also the methods of an interface), `field` (also embedded fields, named after their type), `constant` (`const`, also in a group; `iota` groups of a named type may be `enum_member` if the corpus check shows it is worth it, to be decided in package 2). Package level `var` is no symbol, as `static` in Rust and C: there is no `variable` kind, and a new kind needs its own ADR. Local types and functions in function bodies are symbols of their enclosing function, as in Java.
   - Visibility: a name that starts with a capital letter is `public`, every other name `internal` (visible in the package, as package-private in Java), because Go has no keyword; the rule is one entry of the pack, not code.
   - Documentation: the comment lines directly above a declaration (`//` and `/* */`), the first sentence as summary.
   - References: `call`, `type_use` (declarations, conversions, composite literals, type assertions, generics arguments), `inherit` (embedding in a struct or an interface), `read` and `write` (assignments, `++`, `--`, `&x` is a read), `import` (see 3). `implement` has no syntax; it comes from level 2 only (7).
   - Tests: `*_test.go` files (as today) and the functions `Test…`, `Benchmark…`, `Fuzz…`, `Example…` inside them; `TestMain` is an entry point.
   - Metrics and flow: `metrics.scm` with cognitive complexity, nesting, parameters and Halstead counts, `flow.scm` for the code explanation (ADR 0158): `if`, `for`, `switch`, `select`, `defer`, `go`, `return`, `panic`.
   - `[patterns] judged = true` (ADR 0185) once inherit, implement and type-use edges exist and the golden tests of the rules pass.
2. **Names.** The module of a file is its path as for the other full packs of its kind; the qualified name of a symbol starts with the package clause name (`cobra.Command.Execute`), `file_in_names = false` as Java (ADR 0036). Two folders with the same package name (`util` twice) stay apart by their module path; the id tells symbols apart.
3. **Imports.** `import "path"` is resolved with the module path of the nearest `go.mod` (and `go.work`, `replace` to a folder of the project) to the folder that holds the package; the use is a dependency on the module of every non-test file of that package. A path outside the project (standard library, other modules) is external and stays out. Generated code is scanned as other code.
4. **Corpus and accuracy.**
   - Corpus `corpus/go`: `spf13/cobra` (Apache-2.0, the commit `adbc8813901bba65827259daa8e22ff94ec1f30e` of 2026-12-10, 19 files without tests, in the packages `cobra` and `doc`), scanned without `_test.go` files (`skip_suffixes`). The product owner has no public Go repository (ADR 0011); cobra is well known, permissively licensed, small enough for CI and uses most language features (embedding, interfaces, closures, generics-free, build tags).
   - Independent check: a small Go program `tools/accuracy/truth_go/` (standard library `go/parser`, `go/types`, no third-party code) lists declarations and resolved uses per file. Symbols are compared by (kind group, file, name), like `truth_cpp.py`; references are compared with `types.Info.Uses`, like TruthJava for Java. The program is also the reference of level 2.
   - Target as blueprint 17.2: **symbols ≥ 99 %** against `go/types`; for references the recall of level 1 is stated, together with the share of `probable`; level 2 confirms or corrects them. **The switch of `tier` to `full` happens only if the symbol target is reached. If it is not, Go stays a basic-tier language with approximate results**, as Python, C# and Kotlin are stated in the accuracy document (the pack keeps what it gained, and the manual and `docs/accuracy.md` say it is an approximation).
5. **Level 2: scip-go.** `[indexer]` in `languages/go/language.toml`: program `scip-go`, arguments `--output {output}` (and `--module-root` where needed), tool check `scip-go --version`, toolchain `go` (the minimum from `go.mod` of scip-go, 1.24 at 0.2.10). Installation stays with the user (ADR 0033 and the decision of 2026-11-17): the hint is `go install github.com/scip-code/scip-go/cmd/scip-go@v0.2.10`, pinned to the version that passed the corpus check, and says that Go must be installed. CodeSkimr installs and downloads nothing. `env_allow` holds the variables that Go needs (`GOPATH`, `GOMODCACHE`, `GOCACHE`, `GOROOT`, `GOFLAGS`, `GOPROXY`, `GONOSUMDB`, `GOPRIVATE`, `GOTOOLCHAIN`) and `home_dirs` the folders of the module cache, as for Gradle.
6. **Sandbox and network.** scip-go loads the packages of the project through `go list`, which restores missing modules. The first version therefore asks for the network to be on (the key `network` of the indexer table, PR #1585, ADR 0057, 0138), as scip-java and scip-dotnet do, and the confirmation text and the report say so. A project with a `vendor` folder or a populated module cache needs no network; the offline mode is an option the report can name once the container runner supports it. Go build tags and `cgo` files of the project are not run: `go list` only reads; a `go:generate` directive is never executed.
7. **What level 2 adds.** Uses resolved by type (methods and fields through variables, embedding), `implement` edges between a struct and the interfaces it satisfies, generics, and references across packages of the module. Level 1 guesses that level 2 contradicts are dropped as in ADR 0182. Dynamic uses (`reflect`, interface values with unknown dynamic type) and cgo stay level 1 `probable`.
8. **Measurement still to do on the product owner's machine** (listed in the PR, not a condition for the tier): Windows run of scip-go on cobra (time, memory), the container path of ADR 0138 with the Go image, and the effect of `GOFLAGS=-mod=mod` on a project without a populated cache.

## Work packages (one PR each, in this order; package 1 is this ADR)

1. **ADR 0207** (this PR), plus the entry in the list of ADRs.
2. **Pack at level 1**: `symbols.scm`, `references.scm`, visibility, docs, golden tests, doc comments, test code, imports through the module path. `tier` stays `basic`.
3. **Metrics and flow**: `metrics.scm`, `flow.scm`, golden tests, bench check (100k lines under 1 s).
4. **Reference tool and corpus**: `tools/accuracy/truth_go/`, `corpus/go`, counts, `docs/accuracy.md`; the switch of `tier` (see 4) happens here if the target is reached.
5. **Level 2**: indexer entry, tool check, import of the SCIP index (`implement` edges), memory entry `scip-go` in `config/default.toml`, `docs/level2-import.md`, `docs/accuracy.md` numbers for level 2.
6. **Manual and notes**: the manual (languages, indexers, the install hint), the README tier table and the release notes hint. No internals and no ADR references in the manual.

## Consequences

- Go gets members, visibility, documentation, type uses, imports and, with scip-go, certain references and implementations, if the target is reached; otherwise a documented approximation.
- One more indexer in the list; it needs the Go toolchain and, for a project without a populated cache, the network. The sandbox statement of the report applies as for the other indexers.
- No new symbol kind, no new dependency of the program (`scip-go` is a tool of the user, the reference tool only uses the Go standard library). A new grammar is not needed: `tree-sitter-go` is already part of the pack.
- Blueprint 8.2 and 17.2, the README, `docs/language-packs.md` and ADR 0011 (its Go line) are amended in package 4 together with the switch of the tier.
- Swift (ADR 0208) and R (ADR 0209) follow the same shape and are decided separately.

## Amendment of 2026-12-11 (package 5, what the real run showed)

- **Typed ranges.** scip-go 0.2.10 writes `single_line_range` and `multi_line_range` (fields 8 and 9 of `Occurrence`, enclosing ranges 10 and 11) and no plain `range`. The decoder of `codeskimr_scip` refused such an index as corrupt (`RES-101`). It now reads both forms and lets the typed one win, as the schema says. This is the only change of the import; the mapping by the name of the last descriptor needed nothing for Go.
- **Version of `go`.** `go version` prints `go1.24.7`; the reader of tool versions drops the prefix `go`.
- **No network key.** The key `network` of point 6 is not merged yet. The indexer is therefore started as every other one, and the install hint tells the user to run `go mod download` in the project first (as for `composer install` with PHP); a project whose modules are missing is reported as a failed run and level 1 stays.
- **Arguments.** `scip-go index --output {output} --quiet` in the project folder. Implementation edges stay on (scip-go computes them over the packages of the module).
- **What stays unmapped.** The package symbol is the whole import path and package-level variables are no symbols of the pack (the `var` of point 1 is not listed); the uses of both keep their level 1 references (cobra: 3.2 % of the occurrences of project symbols). Numbers in `docs/accuracy.md`.
- **Toolchain and network (security review).** The environment of the indexer fixes `GOTOOLCHAIN=local` (Go never downloads and runs the toolchain that a `go.mod` names), `GOPROXY=off` and `GOFLAGS=-mod=readonly` (no module is loaded from the network); none of the three is passed through from the user's environment. A missing module or a too old Go is an error, not a download. The tool checks (`go version`, `scip-go --version`) run in a neutral folder, not in the project. The two folders `~/go` and `~/.cache/go-build` are the deliberate exception to the empty home (module and build cache); nothing else of the home is visible (`.netrc`, `.gitconfig`, `.ssh` stay out, so a private module fails instead of using credentials). A `go.work` can name folders outside the project; their source is read by Go, but only files below the project root reach the import. cgo runs C compilers and `pkg-config` with the rights of the user, which the manual says; level 2 stays a confirmation per project.
