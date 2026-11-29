# 0128 – Level 2 cannot be switched on for a project without a language that has one

Status: accepted (product owner, 2026-11-29, thread "Stufe 2 sperren, wenn keine Sprache sie kann": if a project has no way to run a level 2 scan, the option must not be available)

## Context

ADR 0071 added the level 2 switch and the "Switch on" button to the project page. Both stayed active for a project such as an ABAP-only one, where no language has an indexer: the owner confirmed build tools that never run, and the page promised an exact check that cannot happen.

## Decision

1. **A new state `no_language`** next to `on`, `off`, `not_enabled` and `locked` in `level2.status`. It is reported for a project that was scanned and whose newest tool check lists no language with tools (`ToolReport::languages()` is empty). A project that was never scanned has no languages yet, so it is not locked.
2. **The switch and "Switch on" are greyed out** with a tooltip that says why (principle: a function that is not available is shown, disabled, with the reason).
3. **Console, REST and the window refuse too,** with the new error code `PRJ-504` (`level2_no_language`, HTTP 409): `codeskimr level2 confirm` fails before it asks anything, and `POST /api/v1/level2/confirm-window` before it opens a window. Revoking stays possible. MCP has no way to confirm (ADR 0033), so it needs no change; `get_project` already shows `level2_ready` per language.
4. **One check for all:** the port `Level2Coverage` answers it, so the screen, the route and the console cannot disagree.
5. **The report title of the last scan** says "Stage 2 did not run in it" if every language was only skipped for the missing confirmation, instead of "Last run of stage 2".

6. **A confirmation that exists stays visible.** If a new scan leaves a confirmed project without a language, the state stays `on` (or `not_enabled`), so the switch can still be turned off. `no_language` is only reported for a project that is not confirmed.
7. **A missing tool is not a missing language.** A language counts as having a level 2 if the language pack names an indexer, also when the tool is not installed on this computer (it can be installed later, ADR 0033). Only a language without any indexer does not count.

## Consequences

Blueprint 10.2 and Appendix A name the new state and code. The check follows the stored tool report; a language pack that gains an indexer unlocks the switch at the next scan.
