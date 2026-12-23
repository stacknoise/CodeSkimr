# 0272 – Snapshots are kept until the user deletes them

Status: accepted (Anton, 2026-12-22, in the thread "Mehrere Scans in einem Snapshot sammeln"); amended 2026-12-23 (Anton): no number at all, see the amendment at the end

The list also lets a person tick any number of snapshots (not only two): exactly two enable the comparison, any number can be deleted.

## Context

Blueprint 6 keeps the newest N snapshots of a project (`snapshots.retention_count`, default 5, a project may choose up to `snapshots.retention_max` = 20, ADR 0133). An agent that rescans after each edit produces many snapshots. Comparing the start of a feature with its end (ADR 0097) then fails, because the start was deleted once more than N newer snapshots existed. A scan without a change writes no snapshot (ADR 0093), so the count grows only with real changes.

The rows are shared (schema 4, `docs/storage.md`): symbols, metrics and references are stored once per file and are deleted only when no other snapshot contains the file. A snapshot owns only its file rows, coupling values, statistics, search index, layer graph and the references of re-resolved files. Its size grows with the size of the project, not with the size of the change. For the very large `vscode-main` that was about 4.5 GB per full snapshot (ADR 0133 measurement); a small project needs very much less.

## Options

1. **Raise the limit** (`retention_max`). No new code, but the start of a long feature can still vanish and the file grows without anybody noticing.
2. **Merge scans into one snapshot.** Start and end stay, but the history, the comparison and the incremental scan (which reads the previous snapshot) change.
3. **No limit; the user deletes snapshots by choice and is warned when the file is large.**

## Decision

Option 3 (Anton, 2026-12-22).

- The default of `snapshots.retention_count` is **unlimited**. A project can still choose a number from 1 to `retention_max`; the number is then kept as today. Existing projects keep the number they chose or, without a choice, move to unlimited.
- The user marks snapshots in the list "Stored snapshots" and deletes them. Deleting asks first, never offers the newest snapshot and uses the existing two steps: the snapshots are hidden (`expired`), the sweep deletes their rows in slices (ADR 0179). The shared rows stay as long as another snapshot contains the file; a test deletes a snapshot from the middle and checks both neighbours.
- **Deleting is for people.** `snapshots.delete` is reachable through the UI and REST with the permission `manage`, like `retention.set`; it is not an MCP tool and is not in the tool list, so an agent working through MCP cannot remove the starting point of a feature. A caller with a `manage` token can call it over REST. The command is `snapshots.delete` (REST and UI, permission manage). A console command is not part of this decision.
- The list shows the size of the project file and an estimate per snapshot. A warning appears when the file passes `snapshots.warn_size_mb` (setting, default 2048, a project may set its own). The warning names the list and offers "Shrink file" (ADR 0133) after deleting.
- The three lists of the tab "Scan" show at most five rows and scroll themselves with a fixed head.

## Consequences

- Other places that hold a snapshot number (an open comparison, the choice of "Change since") answer a deleted snapshot with `CMP-201`; the list of snapshots is read again after a deletion.
- Existing projects that chose a number keep it; every project without a number now keeps all snapshots. The release notes say so: snapshots are no longer deleted automatically, the file grows, and from 2 GB the tab "Scan" warns.
- Blueprint 6 (Retention), the configuration list and the manual change; the new error code PRJ-120 (the newest snapshot cannot be deleted) is registered in `errors/error-codes.toml`; a snapshot that is not kept is CMP-201.
- Work packages: (1) storage and application: unlimited setting, delete by choice, tests; (2) UI: marking and deleting in the list; (3) size display and warning.
- The file of a project can grow without bound until the user acts; the warning is the only guard.

## Amendment 2026-12-23: no number at all

Anton (2026-12-23): "Ich dachte, die User löschen Snapshots nur mehr per Hand?" The first version of this decision kept an optional number ("Snapshots behalten"), and a number stored earlier (for example 20) still deleted snapshots after a scan. That contradicts the decision. The number is removed.

- `snapshots.retention_count` and `snapshots.retention_max` are retired (`RETIRED_KEYS`): an old user, project or environment layer that still sets them loads without an error and the values have no effect. `config/default.toml` only keeps `snapshots.warn_size_mb`.
- The number of a project (key `retention_count` of `project_settings`, ADR 0133) is not read any more; the row may stay in old files and deletes nothing. The application opens the store with the largest possible number, so a scan never prunes snapshots.
- The command `retention.set`, the error `PRJ-104`, `codeskimr retention --set`, `--default` and `--yes`, the field `keep` of `scans.list` and the fields `count`, `own`, `default`, `max` and `kept` of `retention.get` are gone. `retention.get` and `retention.set_recent` keep the number of last scans (ADR 0155) and answer `warn_size_mb`.
- The settings window of the tab "Scan" is called "Last scans and snapshots": it has only the field for the last scans and says that only a person deletes snapshots. The warning at `snapshots.warn_size_mb` and "Delete selected" in the list stay.
- Release notes: an old number (such as 20) stays in the file but is ignored; nothing is deleted after the update.
