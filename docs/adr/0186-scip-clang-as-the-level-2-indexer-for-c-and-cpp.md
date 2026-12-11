# 0186 – scip-clang as the level 2 indexer for C and C++

Status: accepted in direction (decision card of the product owner on 2026-12-11: the container path first, option 3; the Beta state of `scip-clang` is judged with the numbers of the spike, package A). Related: ADR 0033 (level 2), 0057 (sandbox), 0128 (`no_language` until this ADR is built), 0138 (container runner), 0174 (C and C++ full tier; an amendment records that they have level 2 once package B is merged), 0177 (tool check of pre-releases), 0182 (level 2 drops level 1 guesses it contradicts). Label `blueprint-change`: a new external tool and a new level 2 language.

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

## Decision

The product owner chose on 2026-12-11 to start with the container path (option 3), so that Windows works from the start. Option 1 stays the fallback for every project without a database; option 2 (native runner, database made by the user) is not built first and may follow later for Linux and macOS users who do not want an engine. The points below that speak of the native runner apply to the container runner in the same way (the flag check, the root check of the database, consent, identity, acceptance); the container runner of ADR 0138 supplies the sandbox and the filtered network, and the image holds clang, CMake, Bear and `scip-clang` at pinned versions (digest, ADR 0138). The configure step may then run inside the container (no network except the allowed hosts of the package) instead of being left to the user; a database that already exists is still preferred.

1. **Pack entry.** `languages/c/language.toml` and `languages/cpp/language.toml` get an `[indexer]` table for `scip-clang` with the pinned version that passed the corpus check, `needs = ["compile_commands.json"]`, and what goes where: **in the pack** are the indexer entry, the pinned version, the expected hash of the release binary and the name of the image; **in the image** (container path, the main path since the decision of 2026-12-11) are clang, CMake, Bear and `scip-clang` themselves, put there by our image build at the pinned version and hash, so the user installs nothing; **only for the native path** (option 2, later) there is an install hint, and then the user downloads the release binary, CodeSkimr names the source and the expected hash, checks the hash of the file it finds and refuses a version that the pack does not pin (ADR 0033 decision 1 and ADR 0177); there is no install by click.
2. **Level 2 confirms or corrects, never removes what it did not see.** `scip-clang` sees only the files of the database in one configuration; ADR 0174 lets the code of every `#if` branch count. ADR 0182 (level 2 drops level 1 guesses it contradicts) applies to C and C++ only to places inside a translated file that the index covers and only where level 2 names another symbol at that place. Level 1 results in files that are not in the database, and in branches the configuration did not compile, stay as they are (`probable`). The acceptance (point 6) records the share of level 1 results in untranslated files that stay.
3. **The database is foreign input too.** Before the start the runner reads `compile_commands.json` and refuses it, with a message, if an entry has a flag that loads code or reads arbitrary files (`-fplugin=…`, `-Xclang -load`, `-Xclang -plugin…`, `-fpass-plugin`, `@response-file`, and every flag that a positive list of the package does not name; a positive list is the aim, a block list the fallback). Entries whose `directory` or `file` lies outside the project root are not read. The run uses the sandbox of the level 2 tools (ADR 0057), without network, with read rights on the project only.
4. **No configure step in the first package.** If no database is found (project root, `build/`, or the path of `level2.compile_commands` in `.codeskimr.toml`), level 2 reports "compilation database missing" with the hint how to make one; CodeSkimr never runs CMake or Bear itself in option 2.
5. **Platform.** The tool check reports "not available for Windows" with the reason; option 3 is the path for Windows.
6. **Consent, limits, identity.** As for every level 2 run (ADR 0033, 0057, 0100): consent per project, time, memory and output bounded; the tool version is part of the identity of an import. The memory limit counts the per-core appetite of `scip-clang` (the runner passes a core count).
7. **Acceptance.** Corpora `lua/lua` (C) and `google/googletest` (C++). googletest needs CMake with the compile commands exported; the corpus check records the share of level 1 references that level 2 confirms, the share it corrects, the unresolved ones and the run time. The threshold of ADR 0033 decision 14 (99 %) decides whether the languages show as "verified" or "approximation" in the UI.
8. **Security.** `scip-clang` and its compile commands run foreign compiler front ends over the project: the package is `security-sensitive` and needs the security review before merge. The container path (option 3) is the answer where the configure step must run.

## Work packages

(A) spike on Linux with the two corpora, no product code in `main`: build the database, run `scip-clang`, import with `tools/accuracy/import_scip`, measure the numbers of point 7 and the time; (B) pack entries, tool check, database lookup, the flag check, the report text, and the setting `level2.compile_commands` in `config/default.toml` with its explanation and in the settings of the UI (ADR 0103; what the console can do the UI can do); (C) acceptance numbers and manual text; (D) container image and configure step; with the decision of 2026-12-11 this is the main path and follows package A directly (the container runner of ADR 0138 is built).

Where the spike runs: in the cloud container (Linux, network for the release binary and the corpora), because the product owner has neither a Mac nor `scip-clang` on Windows; the source and the hash of the binary are part of package A. Packages B and C are not merged without the measurement of A. Option 2 can be tried by the product owner only through the cloud or CI; that is one reason to approve the spike first.

In the container path (option 3) the absolute paths of the database fit only if the project is mounted at the same path, or the runner rewrites the database; `/dev/shm` and the core count are those of the engine's VM, not of the host.

## Consequences

- Option 2 gives verified references to everyone on Linux or macOS who has configured the project; Windows users wait for (D).
- The manual says plainly that a database is required and that Windows needs the container.
- A new external tool in the tool list; releases of `scip-clang` can change the output, which the version pin and the corpus run catch.

## Open points for the product owner

- Approve only package A (the spike, measurement without product code) now and choose the variant afterwards with numbers?
- Answered on 2026-12-11: container first.
- Accept the Beta state of `scip-clang` for an optional indexer (it is only used with consent)?
