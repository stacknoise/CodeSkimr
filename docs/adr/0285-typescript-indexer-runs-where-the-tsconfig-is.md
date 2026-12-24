# 0285 – The TypeScript indexer runs in the folders that hold a tsconfig.json, and a library namespace is a library

Status: proposed (follow-up of ADR 0100; found when the product owner reported 2,044 places that level 2 did not narrow down in the CodeSkimr project itself, 2026-12-24; waits for the acceptance of the product owner)

## Context

`scip-typescript` reads the compiler options of the project from its `tsconfig.json`. The TypeScript, TSX and JavaScript packs named no project file, so ADR 0100 gave one run at the project root with `--infer-tsconfig`. If the root holds no `tsconfig.json` (CodeSkimr keeps it in `web/`), the indexer writes an empty one (`{}`) and indexes every TypeScript file with the default options: no `jsx`, no `strict`, no `moduleResolution: bundler`, no `types`. The files compile, but names that depend on those options lose their type. In the UI code, a callback parameter of `<For each={rows()}>{(row) => …}` becomes `any`, and the use `row.left` has no occurrence in the index at all.

Measured on the CodeSkimr repository: the index of the root run holds 236 occurrences for `web/src/features/compare/FigureTable.tsx`, the index of a run in `web/` holds 278. Of the 2,166 places that stayed open after level 2, 1,092 were in TSX and TypeScript files that level 2 had checked, almost all of them field reads such as `x.code`, `x.id`, `x.path`, which level 1 gives to every field of that name in the project (up to 90 candidates).

## Options

1. Name `tsconfig.json` in `project_files` of the three packs. The scope page of the project would then mark every folder with a `tsconfig.json` as a project folder, and a project without any `tsconfig.json` would get no level 2 run at all (`RES-305` no project file), which is worse than today.
2. A second list in the pack, `[indexer] workspace_files`, that only the runner reads, and a fallback to the root run if no folder holds one of the files.
3. Leave it and tell the user to add a `tsconfig.json` at the root. A project cannot always do that (the web part is a sub folder of a Rust project).

## Decision

Option 2.

- `[indexer] workspace_files` names files whose folders are workspaces. It is read only for an indexer without `project_files`. If the project folder or a folder above it holds one of them, nothing changes: one run at the root. Otherwise the runner takes the outermost folders below the root that hold one and have a source file of the languages of the indexer, and runs the indexer in each (ADR 0100). If no folder holds one, there is one run at the root, as before.
- The TypeScript, TSX and JavaScript packs set `workspace_files = ["tsconfig.json"]`. They share one indexer, so they carry the same value.
- The scope page, the naming rules of a scan and the settings do not change: `workspace_files` is no `project_files`.

- **A namespace that no scanned file defines is a library.** The import took the use of such a symbol (`import path from "node:path"`, scip-typescript names the namespace `path/` of `@types/node`) for nothing at all and kept the level 1 guesses at that place, so every `path.join(…)` had up to 75 candidates, one per symbol of the project called `path`. It now treats it as any other library symbol (ADR 0277): the guess goes unless a namespace of the project of that name could stand for it.

## Consequences

- A project with a `tsconfig.json` only in a sub folder is indexed with the options of that file. Source files outside every `tsconfig.json` of such a project (scripts in `tools/`) are no longer part of the index: the empty configuration did not cover JavaScript either (`.mjs` and `.cjs` need `allowJs`), so they keep level 1 as before, and the run is shorter.
- A project with several top-level folders that each hold a `tsconfig.json` gets one run per folder, one after the other, each with its own limits (ADR 0100).
- JavaScript: unchanged at 735 open places before and after (see #2221). The namespace rule is measured on TypeScript and Rust only; C# and Java were not measured because their indexers are not installed in the measuring environment.
- Release notes: the level 2 check of TypeScript and TSX projects whose `tsconfig.json` is not at the root now checks many field reads that stayed unchecked; the count of places that cannot be narrowed down goes down.
