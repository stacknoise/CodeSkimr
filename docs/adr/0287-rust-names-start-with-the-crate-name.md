# 0287 – The qualified names of Rust symbols start with the crate name, not with the folders

Status: accepted (Anton, 24 December 2026, decision card, option "Annehmen, Umsetzung starten"; he had chosen "yes, before 2.0" earlier that day, see issue #2214). Label `blueprint-change`. Amends ADR 0052.

## Context

ADR 0052 takes `src` and the root file names out of Rust names, but everything above `src` stays: `crates/domain/src/access.rs` gives `crates::domain::access::Permission`. A Rust developer says `codeskimr_domain::access::Permission`: `crates` is a folder and `codeskimr_domain` the package name of `crates/domain/Cargo.toml`. The explorer, the search, the layers and the MCP answers show the folder names, so for this repository every tree starts with the two rows `crates > domain` before any module appears (Anton, 24 December: the explorer should show layers and namespaces, not the folder structure; PR #2213 only joined code and tests under one row).

The scan already knows the packages of a cargo workspace (ADR 0136: `[workspace]` in `languages/rust/language.toml`, `FileAnalyzer::workspace_crates`).

## Options

1. Keep the names, hide the folders in the explorer only. Layers, search and MCP keep the long names; ADR 0036 and ADR 0052 rejected display-only fixes for that reason.
2. **Names start with the crate name** (chosen by Anton as the direction): the folders from the project root up to and including the folder of the package, and `src`, are replaced by the package name.
3. Names start with the folder of the package without `crates/` (`domain::access`). Not the name the compiler or rust-analyzer uses, and two packages in different folders may share it.

## Decision

1. **A file in a package** gets the names inside it from the package name (`name` of `[package]`, `-` written as `_`, as imports spell it) followed by the path of the file below the source folder, with the root files of ADR 0052 standing for their folder: `crates/domain/src/access.rs` gives `codeskimr_domain::access`, `crates/domain/src/lib.rs` gives `codeskimr_domain`, `crates/app/src/ui_commands/explorer.rs` gives `codeskimr::ui_commands::explorer`. Files of the package outside `src` are named by their path below the package folder, as ADR 0052 does for `tests/`: `crates/domain/tests/glob.rs` gives `codeskimr_domain::tests::glob`, `crates/domain/build.rs` gives `codeskimr_domain::build`, `examples/` and `benches/` likewise. A file outside every package (no manifest, ADR 0136, issue #2164) keeps the names of ADR 0052.
2. **The module symbol of a file keeps the whole path of the file** (ADR 0052, decision 4, unchanged), so it stays unique per file. The explorer already lists it under the shortened name (`member_scope`, #2213).
3. **Layers** name crate prefixes. `Layer::owns` stops at a separator, so `codeskimr` does not own `codeskimr_domain`: the layers of a project list their crates (`codeskimr_domain`, `codeskimr_application`, and each adapter crate for `driven adapters`). No glob is added.
4. **Existing snapshots** are read as before. The naming rules are recorded with the snapshot (ADR 0036, decision 5), so the first scan after the change is a full scan. A comparison with a snapshot of the old names is refused with `CMP-301`, which names the different naming rules, instead of showing every symbol as removed and added.
5. **Stored data keyed by name** is carried over (package 3): annotations (ADR 0068) and instructions about a module or a symbol are rewritten once, inside the write of the first scan whose naming rules list packages where the scan before listed none: an old name that starts with the folder path of a package (the deepest folder wins) gets the package name instead; the module symbol of a file keeps its name and so do annotations on it, and a rewrite that would clash with another row is skipped. The held state of the architecture rules (`.codeskimr-baseline.toml`, ADR 0104) is a file of the project and is not rewritten: it is read through the same mapping when the rules are judged, including the names inside the ids of `forbid` and `public_api` rules and the modules of a cycle, so a state held before keeps judging the same violations once the rules of the project file name the packages. The baseline of the convention checks needs nothing, because the check names the symbols of the files itself. Anything that does not map stays and is reported as before.
6. **Work packages**, each with its own pull request: (1) the pack rule and the parser (the package of a file reaches `shortened_path`), golden files, accuracy corpus; (2) the readers of names: namespace graph (ADR 0282 puts `src` back by name, it needs the package folder instead), imports (ADR 0146), SCIP name match (ADR 0033), `Layer::owns` callers, explorer, search; (3) the migration of decision 5 and the comparison hint of decision 4; (4) the layers of this repository in `.codeskimr.toml`, manual, release notes.

## Consequences

- Names of Rust symbols match what the compiler and rust-analyzer print, and the tree no longer starts with folders.
- Every Rust project needs a full scan after the update; the release notes say so.
- The layers of every Rust project that names folders (`crates::domain`) own nothing after the change and must be rewritten; `check_rules` and the layer screen show that as "no owner" for the names they used to own, so the release notes name it too.
- Annotations, instructions and baselines are kept by the migration only where the folder maps to one package; two packages in one folder cannot occur in cargo.
- The names `lib.rs` and `main.rs` of one package still share one name (ADR 0052, decision 3).
- Size: four packages, the second is the largest. The checklist of ADR 0052 (`Layer::owns`, namespace graph, `type_neighbours`, resolver lookup, SCIP match, explorer outline, `get_symbol`, golden files, accuracy corpus) applies again.
