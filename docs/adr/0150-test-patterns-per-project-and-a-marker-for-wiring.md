# 0150 – Test patterns per project and a reasoned marker for wiring

Status: accepted (product owner, 2026-12-01, decision card "Alle drei annehmen"). Labelled `blueprint-change` (a new setting and a second exception marker) and `new-dependency` (`globset`, already used by the language packs, is now also used by the use case `codeskimr_application`). Follow-up of ADR 0070, ADR 0135 ("Not done": test patterns in the project file, an exception for composition roots).

## Context

The first run of rc.9 on a foreign TypeScript and Python project showed two gaps that ADR 0135 had left open on purpose:

- **Test files with an own name.** The project keeps helpers for tests in files such as `helpers.testing.ts`. The packs know `*.test.ts` and `*.spec.ts`, not this name, and `conventions.test_folders` only knows folders. So `CHK-106` was reported in a helper that is test code.
- **Wiring.** A function such as `build_services(...)` in the composition root builds all services and takes each as a parameter. A parameter object would only move the list. `CHK-102` has a reasoned marker (ADR 0070), `CHK-106` has none.

## Decision

1. **New setting `conventions.test_patterns`**, a list of globs, default empty. The globs are matched against the path relative to the project, with the rules of the `test_patterns` of a language pack (`*` stays inside one folder, `**` crosses folders, a pattern without a leading `**/` is anchored at the project root). A matching file is a test file for all convention checks: not checked, not counted in `files_checked`, never an original of a duplicate. Like `test_folders` it is set in the project file; the dialog "Parameter" edits numbers only, so it has no entry in `locales/*/parameters.ftl`. A value that is not a glob is refused (`CFG-101`). The statistics, the explorer and the scan are not changed: they keep reading the test patterns of the packs and `test_folders`.
2. **Marker `codeskimr: allow CHK-106 <reason>`**, with the rules of the marker of ADR 0070: a reason of at least 8 letters or digits, in the comment block right above the declaration, only for a function whose cognitive complexity is 0, and only where the pack counts it. It removes the `CHK-106` finding of this function and nothing else. The two markers do not excuse each other.
3. The limit `max_parameters` itself stays; a plain constructor stays exempt (ADR 0135).

## Consequences

- A project can keep its own test file names out of the checks without switching a rule off.
- A composition root is excused with a visible, reviewable reason; `rg "codeskimr: allow CHK-106"` lists all of them.
- New dependency for `codeskimr_application`: `globset` (workspace version, already a dependency of the pack adapter); no new crate in `Cargo.lock`.
- New codes: none (`CFG-101` for an invalid pattern).
