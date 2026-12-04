# 0180 – abaplint as the level 2 indexer for ABAP

Status: proposed (the product owner chose "Ja, ADR und Umsetzung" on 2026-12-04; the ADR itself waits for his card)

## Context

Level 1 resolves ABAP by names, receivers and declared types (ADR 0178, accepted by the product owner on 2026-12-04, its PR 1315 is not yet merged). It cannot know the types of everything: method return types, inferred types (`DATA(x) = ...`), includes, class hierarchies across files and the SAP standard classes that are not in the project. The product owner showed on 2026-12-04 that name matches still produce wrong hits.

abaplint (`@abaplint/core`, MIT, TypeScript, three small dependencies, 2.120.131 at the time of writing) is a parser and syntax checker for ABAP that knows the abapGit layout. Measured on abap2xlsx (379 files): reading and syntax analysis together take about 1.3 s; it reports about 38,000 references with kind and resolved target (4,861 method calls). `lcl_abap_zip_archive=>create` resolves to the local class, `cl_ixml=>create` stays "outside the project" (void) and is attributed to no project method.

## Options

1. Keep improving level 1 only. Cheap and without new tools, but it stays a heuristic.
2. **abaplint as a level 2 indexer** behind the existing mechanism of ADR 0033 (chosen).
3. Link abaplint into the program (embedding a JavaScript engine). Rejected: a large new dependency and a second runtime inside the process, against ADR 0057.

## Decision

1. **abaplint is a level 2 indexer for ABAP** (`[indexer]` table of `languages/abap/language.toml`). Level 1 stays the fallback and the only result without level 2 (ADR 0033).
2. **Adapter script.** abaplint writes no SCIP. CodeSkimr ships a small script (`tools/abaplint-scip/`, plain JavaScript, no dependencies of its own, reviewed in this repository) that reads the project folder with `@abaplint/core`, runs the syntax logic per object and writes a SCIP index: one occurrence per reference, the definition where abaplint resolved it, a symbol per class, interface, method, attribute, form and function module, named as level 1 names them. References abaplint calls void (outside the project) are written as no occurrence, so level 2 replaces a wrong level 1 hit by nothing.
3. **Installation stays with the user** (ADR 0033, decision 1; the decision of 2026-11-17 holds): the install hint is `npm install --global @abaplint/core` and Node.js 18 or newer. CodeSkimr installs and downloads nothing. The adapter script is part of the program; it is written to the data folder before a run (content-checked, never overwritten by anything from a project) and started with `node`.
   **How the script finds the package.** A global package is not on the search path of a script in the data folder. The tool check (ADR 0033, decision 8) therefore asks `npm root -g` for the global folder (the pack lists `npm` as a toolchain program besides `node`) and checks the installation with exactly the path the run uses: `node -e "require.resolve('@abaplint/core')"` with `NODE_PATH` set to that folder. The run sets the same `NODE_PATH` (the new `[indexer]` entry of the ABAP pack lists it in `env_allow`); the folder comes from the tool check, never from the project. If `npm` is missing or the package does not resolve, the state is "missing" with the install hint, and level 1 stays.
4. **Consent, sandbox and limits** are those of every level 2 run (ADR 0033, 0057, 0100): the owner confirms per project, time, memory and output are bounded, the working folder is the project, the pack asks for the network to be off (`network = "off"`, a new key of the `[indexer]` table; abaplint needs no package restore, so this is the first indexer for which ADR 0057 goal 3 can be used as it is). ADR 0057 can only switch the network on or off for the whole indexer: where the active mechanism enforces it (`bwrap` with a network namespace, the macOS and Windows mechanisms of ADR 0057 as far as they can) it is off, and where it cannot (Landlock below ABI 4, the container runner of ADR 0138 in its first version, which keeps the network on) the run still happens, because the script contains no network code, but the report says "network: not restricted" per goal 7 and the confirmation text does not claim otherwise. abaplint runs no code and no build tool of the project; it only reads files. The adapter reads only files of the snapshot below the project folder and ignores the project's own `abaplint.json` for everything except the SAP release (a project file cannot loosen limits).
5. **Version.** `min_version` is fixed in the pack; a newer abaplint is accepted after the corpus check ran with it. The version is part of the level 2 identity of an import, so an update of abaplint refreshes the references.
6. **Acceptance.** The corpus `abap2xlsx` gets a level 2 check: the share of level 1 references that level 2 confirms, the share it corrects (`create` cases of ADR 0178), unresolved calls left, and the run time (budget: below 10 s for abap2xlsx). Results go to `docs/acceptance/abapgit.md`.
7. **What level 2 does not do.** Dynamic calls (`CALL METHOD (name)`) and generic types stay level 1 `probable`; SAP standard objects are not in the project and stay "outside".

## Consequences

- ABAP gets certain, verified references for everyone who has Node.js and confirms level 2; everyone else keeps level 1.
- One more tool in the level 2 list and one script to maintain; abaplint releases can change the output, which the version check and the corpus run catch.
- Security review is needed (`security-sensitive`): a third-party package runs with the user's rights, mitigated by consent, sandbox, no network, reading only.
- Package split: (A) the adapter script and its tests; (B) the pack entry, install hint, tool check and import; (C) acceptance numbers and manual text.
