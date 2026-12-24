# 0290 – A release is a named snapshot that is kept and protected

Status: accepted (Anton, 2026-12-24, decision card, option "Annehmen, Umsetzung starten"). Anton asked for the feature the same day; the concept (mocks 146 a to c: the lists, the dialog, the head of the view "Change"; they are kept in the project files of the product owner, as the mocks of ADR 0278 are, and package 3 puts their pictures into `docs/screenshots/release-scans/`) was accepted by him on a decision card, and he chose that all five work packages come before 2.0. Label `blueprint-change`. The number 0290 was checked against main and the open pull requests on 2026-12-24.

## Context

Snapshots appear during development and are compared with each other (ADR 0097, ADR 0278). When a version is finished, the user wants to keep the whole state under a name such as `v2.3.0` and compare later work, or later releases, against it: release against release, snapshot against release, and several snapshots against one release.

Every snapshot already holds the whole state of the project (shared per-file rows, ADR 0272), so a release needs no new comparison logic. It needs a name, a place in the lists, protection against deleting by accident, and a way into the choice of snapshots.

## Options

1. **A separate kind of scan with its own tables.** Clear to read, but duplicates storage and every reader of snapshots.
2. **A named snapshot** (chosen): two optional columns on `snapshots`; a release is a snapshot with a name.
3. **Use Git tags only.** Works for Git projects, not for folders, and gives no stored state.

## Decision

1. A release is a snapshot with `release_name` (unique per project) and an optional `release_note`. A snapshot without a name is an ordinary snapshot. Nothing is copied.
2. A release is created in two ways: **a new full scan** that is given the name (default), or **naming an existing snapshot**, from the dialog "Create release scan" or the menu of the snapshot. The dialog warns when the chosen snapshot came from an incremental scan, because an incremental snapshot can differ from a full scan.
3. **Protection.** The deletion of ADR 0272 does not offer releases. A release is deleted only in the release list, after the user types its name; or its name is removed first, then it is an ordinary snapshot. Neither is an MCP tool; both need the permission `manage`. A new error code (area PRJ, number checked when built, entered in `errors/error-codes.toml` first) answers a delete of a release through the snapshot path. The newest snapshot rule of PRJ-120 stays.
4. **Comparison** (ADR 0278) is unchanged: the oldest chosen state is the base, the newer ones form the target. A release can be any of them, also when it is newer than the chosen snapshots: then the oldest snapshot is the base and the release the target. The selectors group "Releases" above "Snapshots", a release shows a flag, and the timeline of the view "Change" draws it as a diamond. The release list has a button "Compare" against the release before it. The snapshot list keeps its ticks for snapshots only; a release is chosen in the selectors of the view or with "Compare" in the release list, and ADR 0278 then applies to the chosen states as a whole.
5. **Name suggestion from Git.** If the snapshot knows its commit (`snapshots.commit_hash`), the field "Name" suggests the local tag on that commit, else the last tag before it. It is only a suggestion; folder projects leave the field empty.
6. CLI and MCP accept a release name wherever a snapshot number stands today (`--target`, `impact_of_diff` target and `since`). A release can be renamed and returned to an ordinary snapshot.

## Consequences

- One migration, two nullable columns and a unique index on `(project_id, release_name)`; no full scan is needed. Old snapshots are ordinary snapshots.
- The tool list of the MCP server is near its limit of 70 000 characters (`TOOL_LIST_MAX_CHARS` in `crates/mcp/tests/protocol.rs`): the descriptions of the changed parameters stay short.
- Work packages, each its own pull request: (1) this ADR, migration, storage and domain; (2) use cases (create, name, un-name, delete protection, tag suggestion, error codes); (3) REST and UI commands, release list, dialog, menu, texts in de and en; (4) comparison: grouped selectors, diamond in the timeline, names in CLI and MCP; (5) manual, manual images, tests.
- A release does not freeze anything else: layers, rules and annotations are read as for every snapshot.
