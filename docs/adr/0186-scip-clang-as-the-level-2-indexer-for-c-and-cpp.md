# 0186 – scip-clang as the level 2 indexer for C and C++

Status: proposed (to be decided by the product owner)

## Context

C and C++ are full tier since ADR 0174 (amendments four and five): symbols and references by name, scope and declared type, counted against clang at 99 % (`docs/accuracy.md`). Level 1 cannot see what only the compiler knows: overload resolution, templates and their instances, `using` and ADL, the real target of a call through a macro, `#include` paths and the configuration of the `#if` branches (ADR 0174 section 2 lets all branches count and keeps uses through them `probable`). Level 2 (ADR 0033) is the mechanism for verified references. ADR 0174 left C and C++ without level 2 (they report `no_language`, ADR 0128) and named `scip-clang` as the candidate.

`scip-clang` (Sourcegraph, Apache-2.0, marked Beta by its authors) is a SCIP indexer for C and C++ built on clang. Facts from its README (read on 2026-12-05; nothing was run):

- Prebuilt binaries exist for **x86_64 Linux (glibc 2.16 or newer) and arm64 macOS**; the README names no Windows build. The product owner works on Windows and has no Mac.
- It needs a **compilation database** (`compile_commands.json`: CMake with `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON`, Meson, Bear for Make; no native Bazel support) and is run from the project root: `scip-clang --compdb-path=compile_commands.json`; the output is `index.scip`.
- Generated code and headers must exist before the run (the project has to be configured, often built in part); pre-compiled headers are not supported; GCC-only projects "should work" with less certainty. It wants about 2 GB of RAM and 2 MB of `/dev/shm` per core.

The hard part is not the SCIP import (the library `codeskimr_scip` and the mapping exist) but producing the compilation database: the configure step of CMake or Bear runs the build system of the scanned project, which is foreign code (ADR 0033 decision 11, ADR 0057, ADR 0138).

## Options

1. **Level 1 only for C and C++.** No new risk. The references through templates, overloads and macros stay `probable`.
2. **scip-clang behind the native runner, the project configured by the user.** The user runs CMake (or Bear) once and a `compile_commands.json` exists in the project (or in a configured path). CodeSkimr only runs `scip-clang` (no configure step), like the other indexers. Linux and macOS only.
3. **scip-clang inside the container runner (ADR 0138)**, with an image that holds clang, CMake and `scip-clang`; the configure step runs inside the container with the network filtered (ADR 0185 and the egress proxy). Works on Windows through the engine's VM, needs the engine and an image we publish.
4. **A clangd-based path** (clangd already reads `compile_commands.json` and answers references). Rejected for now: it is a language server, not an indexer; a batch run over every file is not its use, and a new protocol client would be needed.

## Proposal (to be decided)

Option 2 first, option 3 as the second package; option 1 stays the fallback for every project without a database.

1. **Pack entry.** `languages/c/language.toml` and `languages/cpp/language.toml` get an `[indexer]` table for `scip-clang` with the pinned version that passed the corpus check, `needs = ["compile_commands.json"]`, and the install hint (download of the release binary with its hash; no install by click, ADR 0033 decision 1).
2. **No configure step in the first package.** If no database is found (project root, `build/`, or the path of `level2.compile_commands` in `.codeskimr.toml`), level 2 reports "compilation database missing" with the hint how to make one; CodeSkimr never runs CMake or Bear itself in option 2.
3. **Platform.** The tool check reports "not available for Windows" with the reason; option 3 is the path for Windows.
4. **Consent, limits, identity.** As for every level 2 run (ADR 0033, 0057, 0100): consent per project, time, memory and output bounded; the tool version is part of the identity of an import. The memory limit counts the per-core appetite of `scip-clang` (the runner passes a core count).
5. **Acceptance.** Corpora `lua/lua` (C) and `google/googletest` (C++). googletest needs CMake with the compile commands exported; the corpus check records the share of level 1 references that level 2 confirms, the share it corrects, the unresolved ones and the run time. The threshold of ADR 0033 decision 14 (99 %) decides whether the languages show as "verified" or "approximation" in the UI.
6. **Security.** `scip-clang` and its compile commands run foreign compiler front ends over the project: the package is `security-sensitive` and needs the security review before merge. The container path (option 3) is the answer where the configure step must run.

## Work packages

(A) spike on Linux with the two corpora, no product code in `main`: build the database, run `scip-clang`, import with `tools/accuracy/import_scip`, measure the numbers of point 5 and the time; (B) pack entries, tool check, database lookup and the report text; (C) acceptance numbers and manual text; (D) container image and configure step (after ADR 0138 packages b and b2).

## Consequences

- Option 2 gives verified references to everyone on Linux or macOS who has configured the project; Windows users wait for (D).
- The manual says plainly that a database is required and that Windows needs the container.
- A new external tool in the tool list; releases of `scip-clang` can change the output, which the version pin and the corpus run catch.

## Open points for the product owner

- Go on with option 2 first, or wait for option 3 so that Windows works from the start?
- Accept the Beta state of `scip-clang` for an optional indexer (it is only used with consent)?
