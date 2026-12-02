# 0154 – Compare two symbols side by side

Status: accepted (the product owner accepted it on 2026-12-02 on a decision card; product owner's request of 2026-12-01; mock 66 variant C with marked differences and the jump from `CHK-102` approved by him the same day). Labelled `blueprint-change` (a new command and a new screen).

## Context

The product owner wants to compare two symbols: on a symbol there is a button "Compare", it opens the search, he picks a second symbol, and the contents of both are shown side by side (mock 66, project folder `codeskimr/symbol-vergleich/`). Variant C was chosen: key figures of both symbols on top, the code side by side below with the differences marked line by line. He also wants to jump into the comparison from the convention check when it reports a duplicate (`CHK-102`).

Today the pieces exist, but not the question. `find_similar_code` and `CHK-102` say *that* two functions resemble each other and by how many percent (one implementation). `explorer.source` returns the text of one symbol and `explorer.symbol` its figures (lines, complexity, uses, maintainability). Nothing answers "what is different between these two?", and the screen for it is missing.

Two properties of the starting points shape the decision:

1. A `CHK-102` finding names a *place* (file, lines of the function), not a stored symbol, because `check` runs on the folder without a scan (ADR 0116). The comparison therefore has to accept a place as well as a symbol.
2. Source text needs the permission `read_source` (blueprint 10.1). The comparison returns source text, so it needs it too.

## Options

1. **UI only.** Fetch both sources with `explorer.source` and compute the differences in the browser. Fast to build, but ADR 0092 says no function is only in the UI, a script or an agent cannot ask the question, and the line algorithm would exist twice (browser and later console).
2. **One registered command with a counterpart in the console and REST.** The core computes the comparison once; the UI, the CLI and REST show it. **Recommended.**
3. **Option 2 plus an MCP tool.** An agent could compare two functions directly. Useful, but a tool with source text for remote clients is a security question of its own (S-06, canary suite) and the agent can already read both symbols with `get_context`. Left for a later decision.

## Decision

Option 2.

1. **Command.** A registry command `symbols.compare`, read-only, permission `read_source`, with a title and a description key in `locales/` (de and en). Input: two *sides* and the options. A side is either a symbol (id or qualified name, as in ADR 0099) or a place (project, relative path, first and last line). The project is the same for both sides; comparing across projects is not part of this ADR (ADR 0095 keeps one database per project). Options: `ignore_whitespace` (default off).
2. **Answer.** Per side: qualified name or `path:line`, kind, language, path, lines, the code text, and the figures (code lines, cyclomatic and cognitive complexity, parameters, return type, uses, maintainability; a figure a place cannot have is empty). Then the `similarity_percent` of the two (the fingerprints of `CHK-102`, one implementation in `codeskimr_domain`), the rows of the difference and the counts *removed*, *added* and *changed*. Each row pairs a line of the left side with a line of the right side, or one of them with nothing, and says if it is equal, removed, added or changed. A run of removed lines directly followed by added lines is paired line by line as *changed*; the surplus stays removed or added.
3. **Algorithm.** A line-based longest-common-subsequence in `codeskimr_domain`, no new dependency. Whitespace-only differences are equal with `ignore_whitespace`. A side with more lines than `compare.max_lines` (new key in `config/default.toml`, default 2000) is not compared line by line: the answer has the code and the figures but no rows, and says so (`rows_skipped`), so a huge generated function cannot take the server down.
4. **Same source as everywhere.** Symbols come from the newest scan; a place is read from the project folder. The console wrapper adds `stale` like for the commands of ADR 0099; the command itself refuses a place whose file is not in the newest scan (SRC-201) or whose lines no longer exist (CMP-402), so a file the scan does not read can never be read through it. A project that is a Git source has no folder to read a place from; there only symbols compare.
5. **Errors.** An unknown symbol is `MCP-202`, an invalid argument `MCP-101`, an unknown project `PRJ-201`, a place whose file is missing or unreadable the code of the source adapter (family `SRC`). New in the family `CMP`: `CMP-401` "a symbol cannot be compared with itself" (both sides name the same symbol or the same lines) and `CMP-402` "a side has no code to compare" (for example a type without a body that has no source). Both are registered with texts in de and en; the title of the group `CMP` in `errors/error-codes.toml` becomes "Comparison of scans and of symbols (ADR 0097, ADR 0154)" (done with this ADR, the codes themselves come with the core package).
6. **CLI.** `codeskimr compare-symbols <a> <b> [--ignore-whitespace] [--project ID|FOLDER] [--json]` (`compare` is already the comparison of two scans, ADR 0097). A side is a symbol id, a qualified name or `path:first-last`. Text output: the figures of both, then the rows in two columns; `--json` is the answer of the command with `schema` and `stale`.
7. **REST.** The command comes with the registry (blueprint 10.1: the registry generates the REST endpoints, described by OpenAPI); nothing is added by hand. Like every command it answers a caller without the right exactly as it answers an unknown command (ADR 0044).
8. **UI** (mock 66 variant C, the new route is added to `app/consts.ts` with `MAIN_ROUTES` and `PROJECT_PATHS`):
   - The explorer shows the button "Compare" in the header of every symbol with code, next to "Usages" and "Graph". It is greyed out with a tooltip for symbols that have no code (a namespace) and while a scan runs (the rule that functions a running scan blocks are greyed out, issue #905).
   - The click opens the search as a dialog with the filters of the quick search; the dropdowns are sorted alphabetically. The symbol itself is greyed out with the reason. The click on a name opens it in the explorer, the button "Choose" takes it as the second side.
   - The screen "Compare" shows the figures table (columns sortable and resizable, values left aligned), the similarity, and below the two codes with syntax highlighting, a draggable divider, the switch "Mark differences" (on by default; off shows the plain side-by-side view), the switch "Ignore whitespace", "Previous" and "Next" difference and an overview strip. Buttons: swap sides, choose another symbol, close. The names of both symbols jump to the explorer.
   - The route carries both sides in the address, so a comparison can be bookmarked or sent.
9. **Jump from the convention check.** Every `CHK-102` finding in the screen "Conventions" has a button "Compare" that opens the screen with the place of the copy and the place of the original, which the finding already has (`Detail::Duplicate`, ADR 0070). The similarity shown is the one of the finding. For all other findings the button is greyed out with the tooltip "Only for duplicates (CHK-102)". The console counterpart of the jump is the same command with two places.
10. **Where the button does not exist.** No MCP tool (option 3 stays open), no write access, no comparison of more than two symbols and no comparison across projects.

## Consequences

- The blueprint gets the CLI line in 10.2 with this ADR, the command in 10.1 and the screen in the UI chapter with the packages that build them; `docs/cli.md`, the manual (de and en, with new screenshots) and the table of error codes follow with the work packages.
- One more setting (`compare.max_lines`) in the dialog "Parameter" like the other keys, with an explanation text.
- The convention check and the comparison use the same similarity; a finding of 91 % shows 91 % in both.
- Work packages, each its own PR, in this order: (1) this ADR with the mock files, the line for `compare-symbols` in blueprint 10.2, the title of the error group `CMP` and the row of mock 66 in `docs/mocks/README.md` (the rest of the blueprint, 10.1 and the UI chapter, follows with the packages that build it); (2) domain and application: line comparison, the figures, `symbols.compare`, the codes, tests with a restricted principal; (3) CLI and REST, `docs/cli.md`; (4) the screen with the button in the explorer, the search dialog and the route; (5) the jump from `CHK-102`; (6) the manual, the screenshots and the acceptance on a real project.
