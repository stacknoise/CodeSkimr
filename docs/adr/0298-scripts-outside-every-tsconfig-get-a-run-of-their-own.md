# 0298 – Files that no TypeScript run covered get a run of their own with a configuration for exactly these files

Status: accepted by the product owner on 2026-12-26 (decision card; follow-up of ADR 0285; the work package of the issues #2221 and #2223, found when the product owner reported 1,344 places that level 2 did not narrow down in the CodeSkimr project itself)

## Context

After ADR 0285, `scip-typescript` runs in the folders that hold a `tsconfig.json`, with the options of that file. A source file that no such file lists is not part of any index. Before ADR 0285 the inferred configuration (`--infer-tsconfig` writes `{}` as soon as the project holds a TypeScript file) did not list JavaScript files either (`allowJs` is set only for projects without TypeScript). So JavaScript files in a project that also holds TypeScript are never indexed: level 2 reports `checked` for the language with 0 files.

Measured on the CodeSkimr repository by the product owner (rc.8, full scan with level 2): of 1,344 open places, 746 (55 %) are in JavaScript, almost all in the Node scripts under `tools/` (`.mjs`, `.cjs`), 648 of them in code that is no test. 0 of 12,646 JavaScript references are verified. The same applies to `corpus/patterns/typescript` (25 certain references lost with ADR 0285, #2223).

A check by hand: `scip-typescript index --output x.scip <tsconfig>` with a configuration `{"compilerOptions":{"allowJs":true,…},"files":[…absolute paths…]}` that lies outside the project folder indexes exactly the listed files, in 5 seconds for the 30 scripts of the repository, and names the documents relative to the working folder.

## Options

1. Tell the user to add a `tsconfig.json` or `jsconfig.json` for the scripts. A project cannot always do that, and every user would have to know why.
2. Make the first run cover everything: an own configuration for the whole project with all files. This drops the options of the project (`jsx`, `strict`, `paths`) that ADR 0285 reads and brings the 1,000 misresolved names back.
3. One more run, after the runs of the folders, for the files that hold no reference verified by level 2, with a configuration that the runner writes for exactly these files.

## Decision

Option 3.

- A pack names the run as `[[indexer.second_run]]` with a `config` (the text of the configuration, in which `{files_json}` stands for the list of the files as a JSON array of absolute paths) and arguments that name `{config}`. A `second_run` without `config` is still a run for another operating system (ADR 0266); a `second_run` with `config` is the run for the rest. The TypeScript, TSX and JavaScript packs, which share one indexer, carry the same entry.
- The runner writes the configuration into the folder of the run (`input/tsconfig.json`, created new, never reused, as the other inputs of ADR 0180) from the files of the job and the project folder, and `{config}` stands for its path. The text of the pack sets `allowJs`, `jsx: preserve`, `moduleResolution: bundler`; it does not run the type check.
- After the runs of all workspaces of an indexer, and only if at least one of them ran through, the pass takes the files of the indexer's languages that hold no reference verified by level 2 (`ProjectRepository::verified_files`) and runs the indexer once at the project root over them. The import is an ordinary one: it replaces the references of exactly these files (ADR 0033, ADR 0182) and counts them in the report of their language. A file that a run covered but that holds no verified reference is read again, which costs a few seconds and changes nothing.
- A run for the rest that fails, finds nothing or is cancelled is logged (`level2_rest_run_failed`) and changes nothing else. No run for the rest starts if no run of a workspace ran through.

## Consequences

- JavaScript in a project with TypeScript, and TypeScript outside every `tsconfig.json`, get level 2. The count of places that cannot be narrowed down goes down by those places; what remains in them is real ambiguity.
- Each scan with level 2 costs seconds more for a project with such files (one more node run over the listed files); a project without them pays nothing.
- Packs of other languages are not touched; the key is general, but only the ECMAScript packs use it.
- Release notes: JavaScript files outside every `tsconfig.json` are now checked by level 2 (full scan needed).
