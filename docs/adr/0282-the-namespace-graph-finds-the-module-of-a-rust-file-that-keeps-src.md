# 0282 – The namespace graph finds the module of a Rust file that keeps `src`

Status: accepted (Anton, 23 December 2026, decision card, option "Annehmen"; proposed on 2026-12-23). Label `blueprint-change`: it refines ADR 0052 and ADR 0201 and the namespace level of blueprint 15.

## Context

ADR 0052 decides that the module symbol of a Rust file keeps the whole path of the file, `crates::adapters::parsing::src::test_code_tests`, while the symbols inside the file start with the shortened path, `crates::adapters::parsing::test_code_tests::marked`. The namespace graph (ADR 0201) puts a symbol into the longest enclosing name that is a namespace or module symbol. For a file that no `mod` declaration names, such as the `*_tests.rs` files that `#[path]` includes, no prefix of the shortened name is a symbol, so all its symbols fall into the module `(root)`. The self scan shows 63 files, 942 references in and 1247 out in `(root)`, in the only cycle of the project, and no layer owns them (issue #2180).

## Options

1. A second namespace symbol with the shortened name for each file module. It needs a full scan, a migration and more symbols for every Rust project.
2. The graph finds the module of the file by name (chosen).
3. Rename the module symbol without `src`. It breaks the unique path of a file (ADR 0052, decision 4) and the import lookup.

## Decision

1. **A symbol with no enclosing namespace is looked up once more with the source folder put back.** For every prefix of its name, longest first, the graph tries the same prefix with the segment `src` inserted at each separator; the first one that is a namespace or module name is the owner. Only symbols that were in `(root)` before can change; a name that has an enclosing namespace is not touched.
2. **All name based lookups use the same rule** (`NamespaceOwners::owner_of`, `NamespaceOwners::is_root`, `RootLookup`, the module report, the cycle rule and the file report), so the graph and the lookups agree.
3. **No new symbols and no full scan.** The names in the database stay; the graph is computed again on the next read.
4. **The segment is a constant** (`SOURCE_FOLDER_SEGMENT`). Only Rust sets `skip_path_segments`; another language that does later extends the rule through the pack key instead of the constant.

## Addendum, 24 December 2026

The first version left the root files out (`lib.rs`, `main.rs`, `mod.rs`), so on the self scan with rc.7 `(root)` still held 473 files, among them `lib.rs`, `consts.rs` and `tests/common/mod.rs`. The lookup now also tries the shortened prefix with a root file name behind it (`crates::x` finds `crates::x::src::lib`, `crates::mcp::tests::common` finds `crates::mcp::tests::common::mod`). The constant `ROOT_FILE_SEGMENTS` holds the three names (ADR 0052). The shortened prefix is also tried with `src` put behind it (`crates::x` finds `crates::x::src::lib`), because the crate root has no folder after it. A real namespace still wins: the longest prefix that is a known name is taken first, the second search only runs when there is none. Measured with a throwaway test (release build): 20 000 names without an owner, each with six segments, take about 0.22 s together, some 11 microseconds a name; names that have an owner do not pay it. Only names that had no owner are affected, as before.

## Consequences

- The Rust test files and the helpers `tests/common/mod.rs` leave `(root)` and show in the layer of their crate; the cycle through `(root)` and the layer counts of the self scan change accordingly. The numbers go into the release notes of the next candidate.
- A module that is not a Rust file module and is named `a::src::b` can now own symbols named `a::b::x` that had no owner. That is the intended reading.
- The rule reads every name with `::`, not only Rust names; the separator `.` is not touched. Another language with `::` and a module named `a::src::b` is read the same way (see above).
- Cost: the second search runs only for symbols that have no owner and builds one short text per prefix and separator. For the 63 files of the self scan (some thousand symbols with about six segments) that is far below a millisecond per symbol and below a tenth of a second for the whole graph.
- Layers need no change.
