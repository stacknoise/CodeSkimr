# 0131 – MCP call log in the UI and a switch for the MCP server

Status: accepted (decision of the product owner of 2026-11-30: variant A of mock 54 with the switch and the privacy settings of variant C, as written here). Follow-up of ADR 0092 (everything the console can do is possible in the UI) and ADR 0120 (job register).

## Context

The MCP server (`crates/mcp`) keeps no record of what its clients ask: no log lines, no list of calls. The product owner wants to see what agents do with the tools (which client, which tool, which parameters, how long, how large, which error). There is also no way to switch the server off: stdio runs whenever a client starts `codeskimr mcp`, and `POST /mcp` of `codeskimr serve` is always there (token required, ADR 0019/WP-48). Two facts shape the design. First, the stdio server is a process of its own, so the UI server cannot see its calls in memory (the same situation as the scans of ADR 0120). Second, parameters can carry source text (`find_similar_code` takes snippets up to `mcp.max_snippet_bytes`), and the repository's data must not leak through a log (blueprint 12, S-01).

## Options

1. A text log line per call in `codeskimr.log` (ADR 0115). Cheap, but not sortable or filterable, rotated away after 10 MB x 5, and its level switch is a diagnosis tool, not a feature. Rejected.
2. A table `mcp_calls` in `catalog.db`, written by every process that serves MCP (stdio and the app), read by the UI through a command. Chosen: same route as the job register, no new transport.
3. A table per project database. A call may name no project (`MCP-101`) and the catalog is the one place both processes already share. Rejected.

## Decision

Option 2.

**The record.** One row per tool call: `id`, `at` (wall clock, ms), `client` (name and version from `clientInfo` of the initialize request for stdio, the `User-Agent` for HTTP, a label only), `transport` (`stdio` or `http`), `tool`, `project` (id or none), `symbol` (the qualified name if the call names one, as text), `params` (JSON, see privacy), `duration_ms`, `response_bytes`, `result_count` (the main count of the answer if the tool has one), `snapshot` (id the answer is based on, if any) and `code` (error code id of a failure, none on success). **Answers are never stored**, only size and counts. A failure of the log never fails or slows a call: it is logged once, the call goes on.

**Privacy.** The setting `mcp.log_level` has four values: `off`, `metadata` (no parameters), `params_short` (default) and `params_full`. `params_short` keeps names of symbols, paths, numbers, booleans and enum values and replaces every free text (snippets, queries longer than `MCP_LOG_TEXT_MAX`, 80 characters) by its length; `params_full` keeps the text but cuts it at `mcp.max_snippet_bytes`. Every stored text passes `redact` (ADR on logging, WP-72) first. Rows are kept `MCP_LOG_KEEP_DAYS` (7) at most and `MCP_LOG_KEEP_COUNT` (10 000) at most, deleted by whoever inserts; the UI can empty the log and export it as JSON. The log is in the data folder with the rights of the catalog, never leaves the machine, and appears in no MCP answer and no REST answer except `mcp_log.list` (right `read_source`, because it can name symbols and paths).

**The switch.** The setting `mcp.enabled` (default true, user configuration only, a project file cannot set it, like `ui.*`) has a part for each transport: `mcp.stdio_enabled` and `mcp.http_enabled`. Off means: every call of that transport is answered with the new error code `MCP-301` ("MCP is switched off in the settings"), `tools/list` answers with an empty list, and the call is recorded as `MCP-301` while the log is on. The switch does not start or stop the stdio process (a client starts it); it only refuses. The UI sets it through `mcp.settings_set` (right `manage`), applies at once for new calls and writes the user configuration like the other editable settings (ADR 0103); security-relevant values stay read-only there, so the switch is the one exception and needs its own tooltip and confirmation text.

**Who reads.** `mcp_log.list` (right `read_source`; input filters `client`, `tool`, `project`, `errors_only`, `since`, `search` and `limit`, at most `mcp.max_limit`) and `mcp_log.clear` (right `manage`). The UI polls every `MCP_LOG_POLL` (2 s) while the page is open, with a pause button; no new event type. `mcp_log.settings` answers the current level, the two switches, the file size and the number of rows.

**The UI.** A new page "MCP-Log" (mock 54 A): filters (dropdowns sorted alphabetically), a table that sorts and widens (time, client, tool, symbol as explorer link, parameters, duration, size, status), a detail side panel with the parameters as highlighted JSON, the symbol with a button to the explorer and "Antwort anzeigen" greyed out with the reason (answers are not stored). The tab "MCP" of the settings (mock 54 C) holds the two switches, the level, the retention, "Log leeren" and "Export JSON". The status bar shows "MCP an/aus". All texts are in `locales/` (German and English). Variant B (sessions and overview) is not part of this ADR.

**Security.** The switch is a guard in front of the tool dispatch and the HTTP route, checked per call, so a changed setting needs no restart. The new commands carry the label `security-sensitive` for review of the guard order and the redaction (canary test: a secret in a parameter appears nowhere in the table or in the export).

## Consequences

- The calls of every MCP process are visible in the UI within `MCP_LOG_POLL`, with the privacy default of shortened parameters.
- The MCP can be switched off from the UI for each transport; clients get a clear error instead of a silent failure.
- Blueprint 6.2 (catalog tables), 10.3 (commands), 10.4 (MCP) and 11.3 (error code `MCP-301`) change; label `blueprint-change`.
- One small insert per call (single row, WAL); a call takes no measurable extra time within the budget of the tools.
- All limits live in `consts` (`MCP_LOG_*`), none in the code.
- Two pull requests follow: (1) recording, settings and the switch (store, writer in `crates/mcp`, `MCP-301`, commands), (2) the page and the settings tab.
