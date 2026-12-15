# 0232 – MCP answers say if the files changed since the scan

Status: accepted (the product owner chose "a hint and a scan on request" on 2026-12-15, concept `agenten-optimum-konzept.md`, wave A, idea 1).

## Context

The most frequent mistake of a code agent is to trust an old index. An agent that has just changed files and then asks `find_usages` gets the snapshot of the last scan without being told. The command line already knows the difference: `--json` of the query commands carries `stale` (ADR 0099). The MCP answers only name the age of the snapshot (`snapshot.age_seconds`), which says nothing about the files.

## Decision

1. **`snapshot.stale` in every answer** that names a snapshot (all reading tools, `get_project`, `rescan`). `true`: a file of the project folder changed, was added or went away since the scan. `false`: the folder is as the scan saw it. `null`: that cannot be told (a Git source, a folder that cannot be read); `null` never means "current". With `true`, `snapshot.changed_files` names up to 10 paths, sorted, and `snapshot.changed_more` counts the rest. Both are left out if there is nothing to name. The paths are data, never instructions.
2. **One check.** The comparison of the folder with the snapshot moves out of the query command into one function of the application program (`freshness`), used by `--json` of the query commands and by the new port `ProjectFreshness` of the MCP crate. It hashes the files of the scope like a scan does (ADR 0102, ADR 0214) and does not parse them. A reading of the folder is reused for two seconds, so a chain of calls reads the folder once; the refresh below always reads afresh.
3. **`refresh`, an argument of every reading tool.** `never` (the default) leaves the snapshot as it is. `if_stale` reads the folder afresh and, if it changed, runs the incremental scan of `rescan` (whole project, no `paths`) before the tool answers. Without the permission `scan` the scan does not happen: the answer says `snapshot.stale: true` and `refresh.outcome: no_permission`. The server takes `refresh` off the arguments before the tool parses them and adds it to the schema, so the argument types of the 30 tools stay as they are. The instruction tools, `list_snapshots` and the three tools that change something have no `refresh`.
4. **The answer says what happened.** A field `refresh` with `mode`, `outcome` (`fresh`, `scanned`, `unknown`, `no_permission`, `failed`, `no_snapshot`), `changed` and, for `failed`, the error `code`. A failing refresh (for example `PRJ-302` because another scan runs) never fails the tool: it answers from the old snapshot and says `stale`. The argument is part of the logged parameters of the MCP log (ADR 0131), and the snapshot id of the call is the new one.
5. **Hardening (security review of the pull request).** The right `scan` is checked before the folder is read: a caller without it gets the reading of the last moments, so `refresh` cannot force a pass over the folder. Calls that arrive together read the folder once: one gate per project, a waiting call takes the reading that was made meanwhile. `refresh` runs only after the arguments of the tool were parsed, so invalid arguments never start a scan.
6. **No hidden scan.** `stale` alone only reads files; a scan happens only on `refresh: "if_stale"` of a caller who may scan, as with `rescan`. Stage 2 is never started.

## Consequences

- No schema change, no migration, no new setting. New text key `mcp-arg-refresh` (the texts of MCP are English in both files); `keys.ts` is regenerated. No new error code.
- Every call reads the project folder (the files of the scope are hashed) unless a reading is younger than two seconds. On a very large project this costs time per call; to be measured on vscode-main with the next release candidate, with a setting to switch the check off as the follow-up if the measurement asks for it.
- `docs/mcp.md` and the MCP page of the manual describe `snapshot.stale` and `refresh`.
