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
