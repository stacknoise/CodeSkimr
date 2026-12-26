# 0297 – Rust imports of a package of the workspace resolve to the symbol

Status: accepted (Anton, 2026-12-26, by card; merge only if the accuracy of the Rust usages does not get worse)

## Context

The layer map names, under the map, the imports that name a package of the cargo workspace and "no symbol of it, for example because the build generates it" (ADR 0136, `unresolved_uses`). On the own project, scanned with 2.0.0-rc.8, the note says 9,922 imports for 19 packages. A look at the code shows that this is almost every import across packages, and that the reason in the text is not the reason:

- The pack captures only the last name of an import (`ErrorCode` in `use codeskimr_codes::ErrorCode`) and, since ADR 0136, the first segment of the path as the receiver `root`.
- An import is looked up by exact qualified name (`lookup.rs`, `exact`). The names of Rust symbols are `package::module::Name` (ADR 0287, before it `crates::codes::src::Name`). A bare `ErrorCode` never equals one of them, so no import of a package of the workspace has ever resolved to a symbol. ADR 0136 already says so ("never resolved to a symbol before") and counts the import as a dependency on the root module of the package.
- The count is therefore not the generated code. `ErrorCode`, `Permission` and `Principal` are plain declarations the scan knows.

Consequences of the gap: an import edge ends at the package, not at the symbol; the file does not learn which names it imports (`learn_imports` has nothing), so a bare name in it is weighed against every symbol of that name that the package may reach; and the note under the layer map is wrong for nearly all of its imports.

## Decision (proposal)

1. **Resolve by package and last name.** For an import whose receiver `root` is the name of a package of the workspace that the importing file may use, the resolver looks for symbols of that last name whose qualified name starts with `<package>::`, that are no members (an `impl` function, an enum member) and that fit an import. This is done only if the exact qualified name found nothing.
2. **One answer or none.** If the candidates have exactly one qualified name, the import resolves to it (`certain`: the package is certain, the name is unique in it; a namespace declared in several files counts once). With several qualified names (`Error` in two modules) the import stays unresolved and keeps counting as a dependency on the package. The resolver never picks one of several.
3. **Re-exports need no extra rule.** `pub use errors::ErrorCode` in the root of the package makes `codeskimr_codes::ErrorCode` a path that is no declaration. Matching by package and last name finds the declaration anyway, with the same uniqueness rule. Groups (`use a::{B, C}`) and renames (`use a::B as D`) already give the last name `B` and the receiver `root`.
4. **The note keeps only what is left.** `unresolved_uses` counts the imports that still resolve to no symbol after rule 1 and 2: ambiguous names, enum members, macros and names that the build generates. The text names the real reasons (`graph-unresolved-uses`, de and en, manual, `docs/mcp.md`).
5. **No migration.** Files that were scanned before keep their imports until the next full scan; the release notes say that a Rust project needs a full scan to see the change.

## Not decided here

- Paths deeper than the three segments that `references.scm` reads for the receiver stay as they are.
- Own-package imports (`use crate::…`, `use super::…`) stay unresolved; they have no receiver and are no dependency between packages.
- A pass that follows `pub use` chains to pick one of several candidates (more certain, more code) is a later step if the remaining ambiguous names are many.

## Consequences

- The edges between layers do not change (the symbol lies in the layer of its package); the places of an import now point to the symbol, `find_usages` of a type lists its `use` lines, `impact_of_change` reaches the importing files.
- Bare names in a file that imports them are narrowed by the import, which is the same behaviour as for TypeScript and Python. The accuracy of the Rust usages is measured before and after (`tools/accuracy/measure.py rust --samples 150 --seed 1`) and the numbers go into the pull request; the change is only merged if neither precision nor recall of the usages gets worse.
- Cost: one name lookup per import, only when the exact name found nothing.
