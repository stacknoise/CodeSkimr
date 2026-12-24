# 0288 – C++ and Ruby names start at the namespace, not at the file

Status: accepted (Anton, 2026-12-24, decision card in the project thread "Namensräume statt Dateipfad im Explorer prüfen", option "Annehmen"; the switch is merged with package 4 of ADR 0287)

Amends ADR 0036 for C++ and Ruby: the pack key `file_in_names` becomes `false` for both.

## Context

ADR 0036 left `file_in_names = true` (the path of the file is the first part of every qualified name) for the languages whose module path is the file path. C++ and Ruby were never checked against that reason, so they kept the default. Both declare their own namespaces (`namespace shop {}`, `module Shop`), so the names carry the namespace twice and the explorer tree shows it that way. A file `src/shop/order.cpp` with `namespace shop { class Order {…} }` gives `src::shop::order::shop::Order`; the tree reads layer > src > shop > order > shop > Order. One namespace that is spread over many files falls apart into one branch per file, which is the problem ADR 0036 fixed for C#, Java and Kotlin.

Swift, Dart, Python, C and R are not part of this decision. Swift has no namespaces below the module of a target (types and `extension` do not change that), Dart's library is the file, C has no namespaces, and R's namespace is the package of `DESCRIPTION`, which needs a mechanism of its own. Python has a separate small finding (`pkg.__init__` is an entry of its own in the path) that `skip_path_segments` and `root_files` of ADR 0052 can fix without a new mechanism; it is not decided here.

## Decision

1. **`file_in_names = false` in `languages/cpp/language.toml` and `languages/ruby/language.toml`.** Names start at the first namespace or at the top-level declaration, as for C#: `shop::Order::total`, `Sinatra::Base`. The module symbol of a file keeps its full path with extension.
2. **Code outside any namespace stays under the path of the file** in the explorer tree, as for C# (`in_file_module`). A free function of a C++ file without a namespace has its own name as qualified name.
3. **No new mechanism.** The reader side exists since ADR 0036 (layers, namespace graph, explorer, SCIP match). The checklist of ADR 0036 is run again for the two languages in the implementation PR.
4. **The switch is merged together with the Rust names of ADR 0287** (package 4 of that work), so that one release holds one change of names, one migration of annotations, instructions and baselines, and one full scan. A release candidate never holds the new names of a language without the migration.
5. **Existing snapshots** follow ADR 0036, decision 5: the naming rules are recorded with the snapshot, so the first scan after the change is a full scan, and a comparison with an older snapshot says that names changed.
6. **Golden tests** of both packs and the layer examples in docs and tests are regenerated; `docs/language-packs.md` lists C++ and Ruby with `false`.

## Measurement

Measured with the extraction of the packs on public projects, the pack before and after the key (2026-12-24, no change committed):

- **C++, googletest at the commit of `corpus/cpp`** (4,491 symbols, 754 functions and methods in `.cc` files). The worry was a method that a `.cc` file defines outside its class (`ns::Class::f`): its name now depends on the namespace written in that file, not on the path of the header. Result: the methods whose enclosing type or namespace is no symbol of the project dropped from 320 to 2. Before, a method of a `.cc` file only matched the class of a header if both had the same stem and folder. After, 78 of the 754 functions in `.cc` files have the same qualified name as a symbol in another file, which is the pairing of a definition and its declaration; before it was 0 because `src/gtest.cc` and `include/gtest/gtest.h` have different paths. The two remaining ones are nested types of a class that is declared in a header the scan did not pair.
- **Ruby, sinatra (current default branch)**: 797 symbols, 156 classes and namespaces. `lib::sinatra::base::Sinatra::Base` becomes `Sinatra::Base`. Seven names now occur in more than one file (reopened modules and classes), which is the same behaviour as partial classes in C#; ids tell them apart.

Not measured: a C++ project that writes out-of-line definitions without the namespace block (`void shop::Order::total()` outside `namespace shop`). The pack takes the written owner only up to its last scope segment, so such a definition may stay without its namespace. The golden tests of the implementation PR add this case; a gap that shows up goes into `docs/accuracy.md`.

## Consequences

- The explorer tree for C++ and Ruby reads layer > namespace > type. Code without a namespace sits under its file path.
- Layers that name file paths of these languages (`src::shop::order`) own nothing after the change; layers named after namespaces work. The release notes say so, as for Rust.
- Annotations, instructions and baselines that point to a name of these languages need the migration of the Rust work (ADR 0287).
- Names are not keys (ADR 0036, decision 4). Equal names in several files stay several symbols.
- `.h` and `.cc` of the same stem no longer share a name by accident (`a/b.h` and `a/b.cc` both gave `a::b`); they share it when they declare the same namespace and type, which is what a developer expects.
