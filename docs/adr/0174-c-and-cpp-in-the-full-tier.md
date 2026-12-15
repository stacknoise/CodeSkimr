# 0174 – C and C++ move to the full tier

Status: accepted (the product owner chose on 2026-12-03 the two open points: the definition wins over the declaration; corpora Lua and googletest). Label `blueprint-change` (blueprint 8.2 lists the full-tier languages; 17.2 names the corpora).

## Context

C and C++ are basic-tier packs since 1.0 (ADR 0020): types, functions, methods, spans, metrics and calls by name. The product owner asked on 2026-12-03 for both to reach the full tier (blueprint 8.2: symbols including members, doc comments, references with scope-aware resolution, all metrics). Today the packs have no member symbols (fields, enum members, member declarations, constants), no visibility, no doc comments, and `references.scm` knows only calls. A prototype or a method declared in a class body without a body is not a symbol at all, so a header-only API is invisible.

The two languages share the family `c` (resolver), the extension `.h` belongs to C, C++ headers use `hpp`, `hh`, `hxx`.

## What is hard in C and C++ (decides the design)

1. **Declaration and definition live in different files.** The public surface is the header, the code is in the `.c` or `.cpp` file.
2. **The preprocessor.** Tree-sitter reads the text before expansion. Macros that generate declarations, `#ifdef` branches and macro-wrapped function heads are not seen as the compiler sees them.
3. **No type information at level 1.** Overloads, templates, ADL, `using` and member lookup through a variable need types. Level 1 keeps every match and marks it unchecked, as for the other languages (ADR 0033).
4. **Level 2 is hard.** `scip-clang` needs a `compile_commands.json`, so the project must be configured (CMake, Bear) first, and the tool is published for Linux and macOS only (to be re-checked before the level 2 package; the product owner works on Windows without a Mac). Level 2 for C/C++ is therefore not part of "full tier" here.

## Decision

### 1. Scope of the full tier

- **Symbol kinds** (existing kinds only, no new kind): C: function, struct, union, enum, enum_member, field, type_alias (`typedef`), constant (`const` and `static const` objects, `#define` object-like constants). Non-const objects at file scope are no symbols (as for Rust `static`); there is no `variable` kind. C++: additionally class, namespace, method, constructor, destructor (kind `method`, name `~X`), operator (kind `method`), field, type_alias (`using`, `typedef`), enum_member, template (the template is the symbol of the thing it declares).
- **Declarations.** A member declaration in a class body (`void f();`, pure virtual, `static`, `= default`, `= delete`) is a symbol. A free prototype is a symbol only if no definition of the same qualified name exists in the scanned files (decided 2026-12-03: the definition wins, the declaration is only a symbol while it stands alone).
- **Visibility.** C++: `public`, `protected`, `private` from the access specifier (default `private` in `class`, `public` in `struct`/`union`). C: `static` at file scope is `private`, everything else `public`. Names in an anonymous namespace are `private`.
- **Doc comments.** Doxygen: `///`, `//!`, `/** */`, `/*! */` directly above the declaration (trailing `///<` after a member too).
- **Metrics.** The basic metrics stay; the full set (cognitive complexity, nesting, Halstead counts through `metrics.scm`, flow through `flow.scm`) is added like in Java.
- **References** (level 1, names only, the resolver decides): `call`, `type_use` (declarations, casts, `sizeof`, template arguments, `new`), `inherit` (base classes; no `implement`, C++ has no interfaces), `override` (the `override` specifier), `read` and `write` (assignments, `++`, `--`, address-of is a read), `import` (`#include "x"` is resolved to a file of the project by relative path and the folders named in the pack; `#include <x>` is external and stays out).
- **Namespaces and owners.** `namespace a::b`, nested and `inline` namespaces, `Class::method` out of line (already, ADR 0042), `using namespace` and using-declarations are read by the resolver as imports of a scope.
- **Tests inside source files** stay as in ADR 0141 (GoogleTest, Boost.Test); Catch2 and doctest cases are checked again.

### 2. What the full tier does not promise (said honestly in the UI and in `docs/accuracy.md`)

- Code that a macro generates, and code in `#if` branches that the text reads in both ways. Every use found through such code stays `probable`.
- Overloads are not told apart; templates are not instantiated.
- Both claims are measured and stated per corpus, not hidden.

### 3. Corpus and accuracy

- One C and one C++ corpus under `corpus/c` and `corpus/cpp`, pinned by commit, public, permissive licence, scanned without tests and vendored code. Counts are checked against an independent parser (as with `syn` for Rust and `com.sun.source` for Java): here **libclang** (`clang -Xclang -ast-dump=json` or `clang.cindex`), which is independent of Tree-sitter.
- Proposal (commits are pinned in the pack PR after checking out the repositories; this session has no access to them): C: **lua/lua** (MIT, about 30k lines of plain C99, few macros that generate declarations); C++: **google/googletest** (decided 2026-12-03). The product owner has no public C or C++ repository of his own as far as the notes say (ADR 0011 prefers his own).
- Targets as blueprint 17.2: symbols ≥ 99 % against libclang on the counting rule of the corpus file (groups types/functions/methods/fields/enum members/constants); references: recall not lower than the basic pack, share of `probable` reported; the reference tool `tools/accuracy/truth_cpp.py` (libclang, compile flags from `compile_commands.json` that CMake writes) measures 150 sampled symbols per corpus.
- Budget: 100k lines under 1 s stays. The new `references.scm` and `symbols.scm` are measured by `tools/bench` before merge. Preprocessor-heavy files are not preprocessed (no `cpp` call, no process start).

### 4. Level 2

Not in this ADR. After the full tier a second ADR decides on `scip-clang` (Linux and macOS, needs `compile_commands.json`, runs the build system's configure step: sandbox, ADR 0057 and 0138) or on a clangd-based path. Until then C and C++ report `no_language` for level 2 as today (ADR 0128).

## Work packages (bundled, one PR each, in this order)

1. **ADR 0174** (this PR).
2. **C pack to full**: symbols with members, visibility, docs, constants, references (call, type_use, read, write, import for includes), golden tests, `corpus/c`, libclang counting script. Resolver: includes as file imports.
3. **C++ pack to full**: classes with members and declarations, access, namespaces, inherit and override, templates, `using`, golden tests, `corpus/cpp`. Resolver: scopes of namespaces and `using`.
4. **Metrics and flow**: `metrics.scm` and `flow.scm` for both, code explanation (ADR 0158), complexity charts.
5. **Reference tool and acceptance**: `truth_cpp.py`, measurement per corpus, `docs/accuracy.md`, `docs/language-packs.md`, blueprint 8.2 and 17.2, README tier table, manual pages (the manual is brought up to date before every RC).

## Consequences

- **Binary.** Full-tier grammars are compiled in always (blueprint 8.2), so `tree-sitter-c` and `tree-sitter-cpp` leave the feature `basic-grammars` and are dependencies of `codeskimr_parsing` without a feature (ADR 0020 amended for these two). The slim build (`--no-default-features`) then still contains C and C++ and grows by their grammars; the size of both builds is measured in packages 2 and 3 against the budget of blueprint 16 (< 60 MB with the full-tier languages) and written into the PR, the release build keeps checking it.

- Blueprint 8.2 and 17.2, README, `docs/language-packs.md` and the manual name C and C++ as full tier after package 5; until then they stay basic in the UI (the tier is a field of the pack, `tier = "full"` is switched in the last PR of each language).
- No new dependency, no new symbol kind (a `const` global as `constant`, a destructor and an operator as `method`). If the corpus work shows that a kind is missing (for example `macro`), that is a new ADR.
- Packs may need the generic pack features of other full packs (`kind_defaults`, `name_rules`, doc prefixes); gaps found are tracked as issues, not worked around.

## Amendment of 2026-12-04: the clang check is not done for the first baseline

The corpora are Lua (`lua/lua`, MIT) and googletest (`google/googletest`, BSD-3-Clause), pinned in `corpus/c` and `corpus/cpp`. The counts were measured on the product owner's machine with the packs. The independent check against clang (decision 3) did not run: no clang is installed there, and the product owner decided on 2026-12-04 to go on without it. The corpus files say so. `tools/accuracy/truth_cpp.py` exists and agrees with the packs on their golden files; running it on the corpora, and the accuracy targets of blueprint 17.2, stay open and are a condition for the switch of `tier` to `full` in the last package. A `.h` header belongs to the C pack when files are routed by extension, so a C++ project with `.h` headers is read as C; the corpus names the language, a scan does not. This needs its own decision (by project context) before the switch.

## Amendment of 2026-12-04 (second): `.h` by the content of the project

The product owner decided on 2026-12-04: a scan reads `.h` as C++ if the project has C++ files (`cpp`, `cc`, `cxx`, `hpp`, `hh`, `hxx`) and no C files (`c`), and as C otherwise; a setting in `.codeskimr.toml` is to override it. Done: the pack key `shared_extensions` (C++ takes `h`, C owns it), `LanguageMap::insert_shared` and `settle`, the settling after the walk in `WalkDiscovery` and in the file listing. The setting is `scan.header_language` (`auto`, `c`, `cpp`; key in `config/default.toml`, project file, and a dropdown in the parameter dialog of the UI, issue 1299).


## Amendment of 2026-12-04 (third): the clang check ran; source preparation of the C family

The clang check of decision 3 ran in the cloud environment (clang 18; `tools/accuracy/truth_cpp.py`, by name and file). The result is in `docs/accuracy.md`: C (Lua) about 99 % of the places clang sees, C++ (googletest) 96.5 %. The 99 % target of blueprint 17.2 is reached for C and not yet for C++, so `tier` stays `basic` until the remaining gaps are closed or the product owner accepts the number as an approximation (as for Python, C# and Kotlin).

The check showed that the Tree-sitter grammars of C and C++ lose whole regions of real code at a single construct: a class with an export macro is read as a function, a macro call without a semicolon swallows the next namespace, an annotation macro behind a signature hides the function name, and the content of `#if` blocks is no direct child of its scope. Following ADR 0094 and 0137, the pack key `blank.c_family` lists four steps that replace such text by spaces of the same width before parsing (no offset, line or column moves; no process is started, so the budget of decision 3 holds): `conditional_directives` (the lines of `#if`, `#ifdef`, `#ifndef`, `#elif`, `#else`, `#endif`), `export_macro` (`class API_MACRO Name`, also before an attribute), `macro_line` (a line of only `NAME(...)` without a semicolon, and such a call in the first column with one) and `annotation_macro` (`void f() LOCKS_EXCLUDED(mu) { … }`).

**Code in inactive `#if` branches counts.** With the directive lines blanked, the code of all branches of a conditional stands side by side and every branch yields symbols, so a function that exists once per platform shows once per platform. This is the reading of section 2 ("code in `#if` branches that the text reads in both ways"): such code is code of the project, and uses found through it stay `probable`. The comparison with clang shows these places as extra symbols of the pack; that is no precision figure.


## Amendment of 2026-12-05 (fourth): C moves to the full tier, C++ stays basic

C reaches the 99 % of blueprint 17.2 against clang; C++ is at 96.5 % (`docs/accuracy.md`). The product owner decided on 2026-12-05 to switch only C now: `tier = "full"` for `c`, blueprint 8.2 (scope and tier table), the README and the manual name C as full tier. C++ keeps `tier = "basic"` until its gaps (conversion operators, nested namespaces, fields that macros declare) are closed. Level 2 stays out of this ADR (decision 4).

## Amendment of 2026-12-05 (fifth): C++ moves to the full tier

The gaps that kept C++ at 96.5 % are closed and `tier = "full"` is set for `cpp` (blueprint 8.2 scope and tier table, README, manual, `docs/language-packs.md`, `docs/accuracy.md`). Measured with clang 18 on googletest by name, kind group and file (`tools/accuracy/truth_cpp.py --names`): 99.3 % of the 2,627 names clang sees, 99.7 % of those that no macro declares (blueprint 17.2: 99 %); the pack before this package finds 97.7 % by the same measure (the 96.5 % above counted places, not names). The remaining 18 are listed in `docs/accuracy.md`.

- **Pack (`symbols.scm`).** Conversion operators are methods named `operator <type>`; `namespace a::b` is one namespace symbol named `a::b` (its members are qualified `a::b::member`; clang sees two places, `a` and `a::b`, so `a` has no symbol of its own); free `operator==` and `operator<<` are functions; `extern "C" inline` functions; `struct Outer::Inner {…}` and `Outer::Inner::name() {…}` belong to their class; constants defined outside their class (`const int Outer::kName = 3;`); function-pointer members, pointer members with a default value, `Type const name;`; `typedef struct _stat Name;` and aliases of function types.
- **Engine.** The name of a conversion operator is the text before its declarator (`name_text`, no new capture). The blanking step `function_export_macro` (only in the pack of C++, so that C keeps its counts) blanks a macro in capitals with `API` or `EXPORT` as a part of its name that starts a line and is followed by a word (`GTEST_API_ std::string Name()`); `export_macro` also reads `class [[nodiscard]] MACRO Name`; `macro_line` also reads `NAME(…);  // NOLINT`, which the grammar had taken for a function that swallowed the declarations after it (it hid the names of a whole header).
- **Counts.** The counts of `corpus/cpp` change (more methods, functions, fields, aliases and types); the counts of `corpus/c` do not.
- **Not done.** Names that a macro builds or declares, and a header that holds two function heads for one body in different `#if` branches stay as they are. Level 2 for C and C++ (`scip-clang`) is a package of its own and needs its own ADR.

