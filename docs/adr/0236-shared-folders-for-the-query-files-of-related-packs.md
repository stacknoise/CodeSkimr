# 0236 – Shared folders for the query files of related packs

Status: accepted (issue #439; the product owner chose "ADR, shared folder" on a decision card on 2026-12-15). Label `blueprint-change`: it extends the pack format (ADR 0056).

## Context

ADR 0056 lets a pack take query files over from one other pack. `typescript` was the base, `tsx` took all three files and `javascript` took `metrics.scm`. The base must compile in the grammar of every pack that takes it, so a pattern that only the TypeScript grammar knows cannot stand in the base: `javascript` would not load. A function value behind `as`, `satisfies` or `!` (`run(function () {...} as Handler)`) and a literal behind them were therefore counted by `tsx`, through its own file, and not by `typescript` (issue #439, from #418). The base also was a pack with its own tests, so "common" and "TypeScript only" could not be told apart.

## Options

1. **Leave it** (rare case, low severity): the same count differs between two packs of one language.
2. **Copy the patterns** into the own `metrics.scm` of `typescript` and `tsx`: no format change, but a change of a rule has to be made twice (what ADR 0056 removed).
3. **Shared folders and several sources**: a folder that is no pack holds query files that several packs take; a pack may name more than one source. Every pack then adds only what is its own.

## Decision

Option 3.

1. A folder below `languages/` whose name starts with `_` is a **shared folder**. It holds query files (`symbols.scm`, `references.scm`, `metrics.scm`) and no `language.toml`; the loader of packs ignores it (it already ignores folders without manifest) and the program embeds it with the packs.
2. `[queries] from` is a folder name or a **list** of folder names. The text of the listed files comes from the folders in the order of the list, the file of the pack itself follows last (ADR 0056, point 2, for several sources). A folder that lacks a listed file adds nothing.
3. Rules as before: plain folder names, not the pack itself, `files` names only the three query files, a pack named in `from` takes no files itself. A shared folder takes none either (it has no manifest), and a name that starts with `_` that is not there is `PRS-301`.
4. Layout: `_ecmascript/metrics.scm` is what TypeScript, TSX and JavaScript share (the former `typescript/metrics.scm`). `_typescript/` holds what only the TypeScript grammars know: `symbols.scm`, `references.scm` (the former files of `typescript`) and a new `metrics.scm` with the cast patterns that `tsx` had on its own. `typescript` and `tsx` take both folders, `javascript` takes `_ecmascript/metrics.scm`. `tsx` keeps its own JSX patterns, `javascript` its own `symbols.scm` and `references.scm`.

## Consequences

- The bare function value and the literal behind `as`, `satisfies` or `!` are counted in TypeScript as in TSX (a literal there is a new finding of the rule of no literals; the cognitive complexity of such a callback rises by the nesting once).
- A change of a rule of TypeScript is made once; a shared pattern must compile in every grammar that takes its folder, as before.
- Packs of other languages may use the same mechanism (for example C and C++).
- No change of the data model, the storage or the wire formats. The golden files of all packs stay except the two TypeScript cases that gained a cast.
