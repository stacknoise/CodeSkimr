# 0213 – Move the UI commands out of the composition root

Status: proposed (finding AR-1 of the code review of 2026-12-10; the product owner chose "write the ADR only"). Label `blueprint-change`. Touches blueprint 4.2 (layout and allowed dependencies); the blueprint is changed only when this ADR is accepted.

## Context

Blueprint 4.2 says the `app` crate is the composition root: "the only place where adapters are wired". The review of main `489f7e0` found that it has become the place where the screens' logic lives:

- `crates/app` has about 59,850 lines with tests (about 39,400 without), more than `crates/application` (about 44,200 with tests). `crates/app/src/ui_commands/` alone has 88 files and about 33,300 lines with tests; without tests it grew from about 6,600 to about 24,500 lines.
- The commands are the logic of the pages: Hotspots (`hotspots.rs`), Statistics (`stats.rs`), graph, compare, patterns, conventions, explorer, instructions, bridges and more. Each is a `Command` of the registry (`codeskimr_application::registry`) with its input, its output, its rights check and its read of ports.
- Measured by imports (non-test files of `ui_commands/`): **75 of 88 files import no adapter crate at all**. They work through ports of `application` already (`hotspots.rs` uses `ProjectRepository`, `FileHistory`, `CodeMapRead`). Only 13 files reach an adapter: `codeskimr_storage` (6 files), `source` (4), `secrets` (3), `explain_ai` (2), `parsing` (1); the rest of the matches are `i18n`, `cli`, `mcp`, `server`.
- `cli` modules of `app` (`query_cli`, `scope_cli`, `instructions_cli`, `annotations_cli`) import from `ui_commands` (9 files), so the console already reuses these commands, but only from inside `app`; the `cli` and `mcp` crates cannot.

Consequences today: the crate rule of 4.2 (R-04) cannot tell a screen that wrongly reaches an adapter from one that does not, because everything in `app` may use everything. New pages are added in `app` by default, the crate compiles as one unit of 60,000 lines, and the tests of a page need the whole wiring (`ui_commands/tests.rs`, `Fixture` over `SqliteStore`).

## Options

1. **A crate of its own among the driving adapters** (for example `crates/ui_commands`, `codeskimr_ui_commands`). The files move as they are; the crate may use `application`, `domain`, `codes`, `i18n`. Blueprint 4.2 gets one row. Cheap for the 75 files. Weak points: use cases would sit in an adapter layer, `cli` and `mcp` may not depend on another driving adapter, so the reuse stays blocked (or a second exception row is needed), and the 13 adapter-bound files still need ports first.
2. **Into `application`** (a module `screens/` next to `registry/`, one sub-module per page). No new row: `application` is where use cases and the registry already are, so `cli`, `mcp` and `server` can reuse a command directly. Cost: `application` grows by about 24,500 lines (to about 70,000 with tests); a long single crate, so compile time must be measured.
3. **A new inner crate** (for example `codeskimr_screens`) that may use `application`, `domain`, `codes` only. The same reuse as option 2 with the crate size kept apart; one row in 4.2 and one more crate to keep in the dependency check.
4. **Leave it in `app`** and only add a limit in CI. No move, so the cause stays; only the growth stops.

## Decision (proposal)

The product owner decides on the decision card; the recommendation is **option 2**, in these steps:

1. **Where.** The logic of every page moves to `crates/application/src/screens/<page>.rs` (module per page, tests beside it as today). A command keeps its name, its id, its input and output types and its `CommandDescriptor`, so REST, console, MCP, the generated API description and the web client do not change.
2. **What stays in `app`.** Only wiring: creating the adapters, building the port structs of a page (`HotspotPorts` and the like) and handing them to the page. A file that needs an adapter type (`SqliteStore`, the credential store, the file system) gets a port in `application/src/ports` first (a small trait that the adapter implements); the page then uses the port. Such pages move last. If a page turns out to hold only wiring (for example choosing a file in the operating system), it stays in `app` and is named in the ADR log of its pull request.
3. **Page by page.** One pull request per page, in this order: Hotspots and Statistics first (both use ports only, `hotspots.rs` 247 and `stats.rs` 835 lines, and the review named them), then code map and graph, compare and scans, patterns, conventions and baseline, explorer and symbol tools, instructions, bridges and annotations; last the 13 files that reach adapters (projects, credentials, level 2, explain-AI settings, jobs, retention). Each pull request moves one page, keeps all its tests green and changes no output.
4. **Tests.** Unit tests of a moved page run in `application` with fakes of the ports (no adapter, because `application` may not depend on one, not even as a dev-dependency). The tests that go through the real stores stay in `app` as wiring tests (`ui_commands/tests.rs` with its `Fixture`); they shrink as pages move.
5. **A limit in CI against growth.** A check in `tools/ci` counts the lines without tests of `crates/app/src` and fails when the count is above the number in a file `tools/ci/app-size-ceiling.toml`. The first number is the value measured on the day of acceptance. A pull request that moves a page lowers the number in the same pull request; a pull request may never raise it (a raise needs a new ADR; CLAUDE.md rule 5 applies). A second rule fails a new file in `crates/app/src/ui_commands/` that is not listed in the file as "wiring" once the first page has moved. When `ui_commands/` is empty, the ceiling is replaced by a fixed one for the whole `app` crate.
6. **Dependency check.** `tools/ci` already checks crate directions and module cycles (R-04). With the move it also fails when `crates/app/src` outside the wiring modules imports a type of a `screens` module through a path other than the registry (so wiring does not grow its own copies of page logic). The exact list is part of package 1 of the move.
7. **Agreement with the registration list (review package 4, D-2).** The functions `register_*` in `ui_commands/mod.rs` repeat the same steps for each page. Package 4 turns them into a list. Both packages share one rule: a page exports its own list of registrations (`screens::<page>::commands(ports) -> Vec<…>`), and `app` only concatenates the lists. To avoid doing it twice, package 4 defines the type of the list entry in `application::registry` first (a small pull request), and the move of each page then brings its list along. If package 4 is not done when the first page moves, the first page defines the entry type, and package 4 uses it.
8. **Blueprint.** On acceptance, 4.2 is updated: the `screens/` module is added to the `application` line of the layout, and the sentence on `app` reads "wires adapters and builds the ports of the pages; no page logic". The `.codeskimr.toml` layer lists need no change (option 2 adds no crate).

## Consequences

- The crate rule of 4.2 then tells wiring from logic: a page in `application` cannot reach an adapter at all.
- `cli`, `mcp` and `server` can call a screen's command without going through `app`; the console modules of `app` shrink to argument handling.
- `app` falls from about 39,400 to a few thousand lines without tests over the course of the packages; the ceiling makes each step stick.
- `application` becomes a larger crate. Package 1 of the move measures a clean build and an incremental build of `application` before and after; if the clean build time rises by more than 20 % on the CI runner, the follow-up is option 3 (the same files move on into a crate of their own), not a rework.
- Risk: the move is large but mechanical for 75 of 88 files; the 13 adapter files need ports and are the part with real design work. Public API, error codes, texts and web client do not change, so the existing tests of the contract (command tests, REST, console, MCP) serve as the check.
- Documentation: `BLUEPRINT.md` 4.2 and `docs/architecture` text on acceptance; `docs/ui.md` names where a new page's commands go (`application/src/screens/`).
- Not decided here: splitting `ui_commands/consts.rs` (1,275 lines) and `mod.rs` (2,007 lines); they follow their pages.
