# 0136 – Dependencies on code that the build generates

Status: accepted (option 3, in two steps, chosen by the product owner on 2026-11-30; step 1 and step 2 are separate work packages). Follow-up of ADR 0054, ADR 0104 and issue #972.

## Context

Level 1 sees only what stands in the source files. `ErrorCode` and the i18n keys of this repository are generated in `crates/codes/build.rs` and enter the crate by `include!(concat!(env!("OUT_DIR"), …))`. `get_architecture` therefore shows no dependency of the layer `application` on `codes` although 44 files of it write `use codeskimr_codes::…`, and `driving adapters → codes` has 7 places instead of dozens. `check_rules` and the layer screen are blind for such uses: a forbidden dependency on generated code would pass as "no violation".

The same holds for any generated code (protobuf, OpenAPI clients, `build.rs` output, derive macros that create types).

## Options

1. **Say it.** The answers of `get_architecture`, `check_rules` and the layer screen name how many uses of a crate of the workspace (or any import whose path starts with a known crate) could not be resolved to a symbol, per crate and per layer. Nothing is counted as a dependency; the reader knows the picture is incomplete.
2. **Count the import as a dependency on the crate.** For Rust, an import whose first path segment is a package of the workspace (the `name` of its `Cargo.toml`, `-` read as `_`) and whose imported name is not found becomes a reference of kind `import`, `probable`, from the importing symbol to the module symbol of the root file of that crate (`lib.rs` or `main.rs`). Layers, rules, the module graph and `impact_of_change` then see the edge. It needs the package names of the workspace at resolution time: a new, small port (`WorkspaceCrates`) filled from the `manifest_files` of the pack, which the scan already collects.
3. **Both.** Option 2 for Rust, option 1 for every language that has no such rule (TypeScript path aliases, C# project references), so the gap is always visible.

## Recommendation

Option 3, in two steps: option 1 first (no new port, no change of what a reference is, can ship in one package), option 2 afterwards in its own package. Option 2 alone would hide the gap in the other languages; option 1 alone leaves `check_rules` blind for Rust.

## Consequences (of the recommendation)

- Step 1 adds a field `unresolved` (per crate: `name`, `places`) to the answers and a line on the layer screen; texts in `locales/` (de, en), no new error code.
- Step 2 adds the port `WorkspaceCrates`, a rule in `languages/rust/language.toml` (which manifest key names the package) and a `probable` import reference; the benchmarks of the resolver must stay within budget (one hash lookup per import).
- Verified references of level 2 are unaffected.

## Realisation (both steps in one package)

The product owner preferred one pull request for both steps. What the code does, where it differs from the text above:

- **Packages.** The pack names how to find them in `[workspace]` of its `language.toml` (manifest file, source folder, root files, the key of the name, the tables of dependencies). `FileAnalyzer::workspace_crates` reads the manifests next to the root files of the scanned paths; the port is this method with an empty default, not a trait of its own, because the adapter that knows the packs is the analyzer.
- **The edge is certain, not probable.** The layer graph, the rules and the module graph count certain references only (issue #464). That a file imports from a package is certain; only the symbol is unknown. The reference is an `import` from the importing symbol to the module symbol of the root file, which Rust files have anyway. Names of a package such as `use codeskimr_codes::ErrorCode` never resolved to a symbol before (an import names the last segment, the qualified names of Rust are path-based), so an import that resolves to a symbol gets no second edge.
- **The package of an import** is the capture `@receiver.root` (the first segment of the path, `Receiver::Root`); the resolver ignores it.
- **Which names a name reaches.** A file of a package reaches the symbols of its own package, of the packages it lists as dependencies and of theirs; a file or symbol outside every package reaches everything. This takes the same-name hits of crates that do not know each other away (the case of `finish`, #980).
- **The hint.** The scan stores the root module of each package (`crate_roots`, migration 33). The imports that point to such a module are counted per package: `unresolved_uses` of `get_architecture` and `check_rules` (with the layer that holds the package) and a note under the layer map. Other languages have no `[workspace]`, so they give no hint yet (TypeScript path aliases, C# project references).
