<!-- Generated from errors/error-codes.toml by tools/codegen. Do not edit. -->

# Error code catalogue

Codes have the form `<PREFIX>-<C><NN>` (blueprint section 11). User-facing messages live in `locales/<lang>/errors.ftl` as `error-<id>`.

## APP – Application start and lifecycle

Owner: `codeskimr`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| APP-201 | `data_dir_unavailable` | error | no | 0.1.0 | The user data directory cannot be created or opened. |
| APP-202 | `launch_file_unavailable` | error | yes | 0.1.0 | The private file for starting the browser could not be created. |
| APP-301 | `instance_already_running` | error | no | 0.1.0 | Another CodeSkimr instance holds the workspace; connecting to it failed. (deprecated) |
| APP-901 | `unexpected_internal_error` | error | no | 0.1.0 | An unexpected internal error occurred (bug). |
| APP-601 | `browser_start_failed` | error | yes | 0.1.0 | The system did not start a browser for the launch file. |
| APP-602 | `language_packs_unavailable` | error | yes | 0.1.0 | The language packs built into the program could not be written to the data directory. |
| APP-603 | `tray_start_failed` | error | yes | 0.1.0 | The program could not start itself in the background or show its tray icon. |
| APP-604 | `confirm_window_failed` | error | yes | 0.9.0 | The console window for the level 2 confirmation could not be started; the screen shows the command instead. |
| APP-605 | `project_file_open_failed` | error | yes | 1.1.0 | The system did not start a program for the project file. |
| APP-606 | `log_folder_open_failed` | error | yes | 1.1.0 | The system did not open the folder of the log files. |
| APP-607 | `log_file_unavailable` | error | yes | 1.1.0 | The log file does not exist, cannot be read or cannot be emptied. |
| APP-608 | `autostart_failed` | error | yes | 2.0.0 | The start with the login of the user could not be switched on, switched off or read. |

## CFG – Configuration

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| CFG-101 | `config_invalid_value` | error | no | 0.1.0 | A configuration value is outside its allowed range or has the wrong type. |
| CFG-102 | `config_parse_failed` | error | no | 0.1.0 | A configuration file is not valid TOML. |
| CFG-103 | `config_unknown_key` | error | no | 0.1.0 | A configuration file or flag sets a key that does not exist. |
| CFG-104 | `project_file_not_writable` | error | no | 0.9.0 | The project file `.codeskimr.toml` could not be written. |
| CFG-105 | `level2_switch_off` | error | no | 0.9.0 | Level 2 is not enabled in the user configuration; the program does not enable it itself. |
| CFG-106 | `project_file_changed` | error | no | 1.1.0 | The project file `.codeskimr.toml` changed after the screen read it, so saving would overwrite that change. |
| CFG-107 | `bridge_rule_too_wide` | warning | no | 1.1.0 | A bridge rule of the project would link more places than `bridges.max_links` allows, so it links none; narrow its patterns (ADR 0126). |
| CFG-108 | `baseline_not_writable` | error | no | 1.1.0 | The baseline file `.codeskimr-conventions-baseline.toml` of the project could not be written (ADR 0142). |
| CFG-109 | `layers_not_replaceable` | error | no | 1.1.0 | The project file `.codeskimr.toml` writes `layers` as an inline array, which the layer editor cannot replace; write them as `[[layers]]` tables (issue 487). |
| CFG-110 | `architecture_write_not_allowed` | error | no | 1.1.0 | The setting `architecture.agent_write` of the project is `off`, so an agent may not change its layers and rules through MCP (ADR 0188). |
| CFG-111 | `architecture_weakening_not_allowed` | error | no | 1.1.0 | The change would loosen the layers or rules, and the setting `architecture.agent_write` of the project allows only changes that strengthen them (ADR 0188). |
| CFG-112 | `architecture_preview_mismatch` | error | no | 1.1.0 | The change was not applied: the digest does not belong to the preview of this change and the current file, so ask for a new preview first (ADR 0188). |
| CFG-113 | `architecture_too_many_writes` | error | no | 1.1.0 | Too many changes of the layers and rules by agents in the last minute (ADR 0188). |
| CFG-114 | `bridge_project_unknown` | error | no | 1.1.0 | A bridge rule of a main project names no sub project on one of its sides, or one that is no sub project of it (ADR 0256). |

## PRJ – Projects and snapshots

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| PRJ-101 | `project_source_invalid` | error | no | 0.1.0 | The given source is neither an existing folder nor a valid Git URL. A command for an existing project also takes its id or its display name. |
| PRJ-102 | `project_name_invalid` | error | no | 1.0.0 | The display name of a project is empty, has control or invisible characters or is too long. |
| PRJ-103 | `project_scope_invalid` | error | no | 1.1.0 | The scope of a project names a folder that is not a folder inside the project (empty, absolute, with a drive, or leaving the project through ..), a language with an invalid name, or more entries than scan.max_scope_entries allows. |
| PRJ-105 | `project_recent_scans_invalid` | error | no | 1.1.0 | The number of last scans a project lists is 0 or above the limit (the larger of scans.recent_max and scans.recent_count). |
| PRJ-114 | `git_history_settings_invalid` | error | no | 1.1.0 | The settings of the Git history are not valid: the depth is 0 or above the limit, the display of authors is unknown, or names in exports were switched on without the confirmation of the owner (ADR 0263). |
| PRJ-115 | `git_history_off` | error | no | 1.1.0 | The Git history of the project is off, so it is not read. The owner switches it on in the settings first (ADR 0263). |
| PRJ-116 | `git_history_incomplete` | warning | yes | 1.1.0 | The Git history was read, but not to the end: a limit of time or number was hit, or an object of the repository may not be read. The older part is missing. What was read is stored (ADR 0263). |
| PRJ-117 | `git_history_path_invalid` | error | no | 1.1.0 | The path asked for in the Git history is empty, too long or holds a control character, so it cannot be a path of the repository (ADR 0263). |
| PRJ-118 | `git_history_ticket_invalid` | error | no | 1.1.0 | The ticket asked for in the Git history is empty, too long, or holds a blank or a control character, so it cannot be a ticket number of a commit subject (ADR 0263). |
| PRJ-119 | `git_ticket_settings_invalid` | error | no | 1.1.0 | The ticket patterns or the link template of the Git history are not valid: too many patterns, a pattern that is blank, too long, too big or does not compile, or a link template without a safe scheme or without the place for the ticket (ADR 0263). |
| PRJ-106 | `project_name_ambiguous` | error | no | 1.1.0 | The display name belongs to several registered projects; give the id of one from the project list (issue 1333). |
| PRJ-107 | `sub_path_invalid` | error | no | 1.1.0 | The sub path of a sub project is empty, absolute, names a drive, has a .. part or a control character, is too long, has a part that starts with - or is the folder of Git or a Windows device name, or is no folder inside the source of its main project (ADR 0256). |
| PRJ-108 | `sub_path_overlaps` | error | no | 1.1.0 | The sub path equals the sub path of another sub project of the same main project, or lies above or below it; sub paths never overlap (ADR 0256). |
| PRJ-109 | `sub_project_nesting` | error | no | 1.1.0 | A sub project cannot be a main project and a main project cannot be a sub project; only one level exists (ADR 0256). |
| PRJ-110 | `sub_project_source_unsupported` | error | no | 1.1.0 | The source of a sub project is not the source of its main project: a folder source needs a folder below the main folder, a Git source the same repository, branch and credential (ADR 0256). |
| PRJ-111 | `sub_project_name_taken` | error | no | 1.1.0 | The name of a new sub project is used by another project or twice in the same request; the name of a sub project is unique among all projects (ADR 0256). |
| PRJ-112 | `repo_file_not_adoptable` | error | no | 1.1.0 | The repository of a Git project has no `.codeskimr.toml` to take over, or the project has a local project file already (ADR 0255). Nothing is copied. |
| PRJ-113 | `sub_projects_choice_missing` | error | no | 1.1.0 | A main project with sub projects cannot be removed without saying what happens to them: remove them too, or keep them as projects without a main project (ADR 0256). |
| PRJ-120 | `project_newest_snapshot_kept` | error | no | 2.0.0 | The newest snapshot of a project cannot be deleted: the views and the next scan build on it (ADR 0272). Nothing is deleted. |
| PRJ-130 | `release_name_invalid` | error | no | 2.0.0 | The name or the note of a release is empty, longer than the limit or not on one line (ADR 0290). Nothing is changed. |
| PRJ-131 | `release_name_taken` | error | no | 2.0.0 | Another snapshot of the project already has this release name. Release names are unique within a project (ADR 0290). Nothing is changed. |
| PRJ-132 | `release_not_deletable_as_snapshot` | error | no | 2.0.0 | A release cannot be deleted like a snapshot: delete it in the list of releases and type its name, or take the name off first (ADR 0290). Nothing is deleted. |
| PRJ-133 | `release_name_not_confirmed` | error | no | 2.0.0 | The name that was typed to delete a release is not the name of the release (ADR 0290). Nothing is deleted. |
| PRJ-201 | `project_not_found` | error | no | 0.1.0 | No project with this id exists. |
| PRJ-301 | `project_already_registered` | error | no | 0.1.0 | A project with the same source is already registered. |
| PRJ-302 | `snapshot_in_progress` | error | no | 0.1.0 | A scan for this project is already running, in this or in another program. |
| PRJ-303 | `scan_cancelled` | info | yes | 0.1.0 | The scan was cancelled by the user; no snapshot was written. |
| PRJ-304 | `check_in_progress` | error | yes | 1.1.0 | A convention check for this project is already running. |
| PRJ-305 | `projects_not_all_removed` | error | no | 1.1.0 | Removing a main project together with its sub projects stopped in the middle: the projects deleted before stay deleted, the others stay, and the main project is deleted last. The list of projects shows which remain (ADR 0256). |
| PRJ-501 | `too_many_scans` | error | yes | 0.1.0 | As many scans run at the same time as the server allows; try again when one has ended. |
| PRJ-502 | `scan_report_not_stored` | warning | no | 0.9.0 | The report of the scan (its level and what level 2 did per language) could not be stored; the scan and its snapshot are stored. |
| PRJ-503 | `scan_memory_limit` | error | no | 1.0.0 | The scan added more memory than scan.max_memory_mb allows, or the program passed 70 % of the installed memory, and the scan was stopped before the machine ran out of memory; no snapshot was written (ADR 0087). |
| PRJ-504 | `level2_no_language` | error | no | 1.1.0 | Level 2 cannot be switched on for this project: none of its languages has a level 2 (ADR 0128). |

## SRC – Sources: file system, Git, watcher

Owner: `codeskimr_source`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| SRC-201 | `source_path_not_found` | error | no | 0.1.0 | A source folder, a source file or a language pack folder does not exist or cannot be read. |
| SRC-202 | `git_branch_not_found` | error | no | 0.1.0 | The requested branch does not exist on the remote. |
| SRC-401 | `git_auth_required` | error | no | 0.1.0 | The remote requires authentication and no usable credential is available. |
| SRC-501 | `source_too_large` | error | no | 0.1.0 | The source exceeds the configured size limit. |
| SRC-601 | `git_fetch_failed` | error | yes | 0.1.0 | Fetching from the Git remote failed (network or remote error). |
| SRC-602 | `watcher_failed` | error | no | 0.1.0 | The file-system watcher could not be started or stopped unexpectedly. |

## PRS – Parsing and language packs

Owner: `codeskimr_parsing`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| PRS-101 | `file_encoding_unsupported` | error | no | 0.1.0 | A source file is not valid UTF-8/UTF-16 and was skipped. |
| PRS-102 | `file_unreadable` | error | yes | 1.0.0 | A source file could not be read during the scan (gone or locked) and was skipped. |
| PRS-103 | `file_syntax_errors` | warning | no | 1.1.0 | The parser read a source file with syntax errors; symbols and usages after the error may be missing. |
| PRS-104 | `tsconfig_unreadable` | warning | no | 1.1.0 | A tsconfig.json that decides what the imports of TypeScript files name could not be read or is invalid; its aliases are ignored and those imports stay plain names. |
| PRS-105 | `file_read_as_windows_1252` | warning | no | 1.1.0 | A source file is neither UTF-8 nor UTF-16 and was read as Windows-1252; columns of its places count the bytes of that decoded text. |
| PRS-201 | `language_pack_missing` | error | no | 0.1.0 | No language pack is installed for this file type. |
| PRS-301 | `language_pack_invalid` | error | no | 0.1.0 | A language pack's TOML or query files are invalid. |
| PRS-501 | `parse_timeout` | error | no | 0.1.0 | Parsing a single file exceeded the configured time limit. |

## RES – Reference resolution

Owner: `codeskimr_parsing, codeskimr_application, codeskimr_scip, codeskimr_indexer`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| RES-101 | `scip_index_invalid` | error | no | 0.1.0 | A SCIP index cannot be read, is corrupt or names a file outside the project; level 1 references stay. |
| RES-201 | `indexer_unavailable` | error | no | 0.1.0 | The indexer of a language or its toolchain is not installed or is older than the version the language pack requires; level 1 references stay. |
| RES-301 | `ambiguous_reference` | warning | no | 0.1.0 | A reference matches several symbols; it was stored as probable. |
| RES-302 | `scip_mapping_too_low` | error | no | 0.1.0 | Too few occurrences of a SCIP index map onto project symbols; level 1 references stay. |
| RES-303 | `scip_too_many_created_symbols` | error | no | 0.1.0 | A SCIP index wants level 2 to create more symbols than level2.max_created_symbols allows; the whole import is refused and level 1 stays. |
| RES-304 | `name_too_common` | warning | no | 1.0.0 | A name reaches more symbols than scan.max_candidates and no scope or type narrows it down; the place was given up (ADR 0084). |
| RES-305 | `scip_too_little_material` | warning | no | 1.1.0 | A SCIP index holds fewer uses of project symbols than level2.min_project_uses; level 2 gave no verdict for the language and level 1 references stay (ADR 0170). |
| RES-501 | `scip_index_too_large` | error | no | 0.1.0 | A SCIP index is larger than the configured limit and was refused; level 1 references stay. |
| RES-502 | `indexer_timeout` | error | no | 0.1.0 | An indexer ran longer than level2.timeout_seconds and was stopped with all its child processes; level 1 references stay. |
| RES-503 | `indexer_output_too_large` | error | no | 0.1.0 | An indexer wrote more than level2.max_output_bytes and was stopped; level 1 references stay. |
| RES-504 | `indexer_memory_limit` | error | no | 0.1.0 | An indexer used more memory than level2.max_memory_mb and was stopped; level 1 references stay. |
| RES-601 | `indexer_failed` | error | no | 0.1.0 | An indexer could not be started or ended with an error; level 1 references stay. |
| RES-602 | `indexer_compile_db_refused` | error | no | 1.1.0 | The compilation database of a C or C++ project is missing, too large, unreadable or refused by the check of its flags and paths, so no indexer is started; level 1 references stay. |

## IDX – Search and read models

Owner: `codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| IDX-301 | `read_model_stale` | info | no | 0.1.0 | A read model is older than the current snapshot and is being rebuilt. (deprecated) |

## STO – Persistence

Owner: `codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| STO-301 | `schema_migration_failed` | error | no | 0.1.0 | Applying a database migration failed. |
| STO-302 | `transaction_conflict` | error | yes | 0.1.0 | A concurrent write conflicted; the operation can be retried. |
| STO-303 | `snapshot_written_by_newer_version` | error | no | 2.0.0 | The newest scan of the project was made by a newer version of the program; an older version does not write over it. |
| STO-501 | `disk_full` | error | no | 0.1.0 | Not enough disk space to persist the snapshot. |
| STO-502 | `not_enough_space_to_compact` | error | no | 1.1.0 | Not enough free disk space to shrink the project file; the file is unchanged. |
| STO-601 | `database_failed` | error | no | 0.1.0 | The database reported an error that is not covered by a more specific code. |
| STO-901 | `stored_data_invalid` | error | no | 0.1.0 | Data read from the database violates the domain model; this is a bug or a damaged database. |

## SEC – Credentials and security

Owner: `codeskimr_secrets, codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| SEC-201 | `credential_not_found` | error | no | 0.1.0 | The referenced credential does not exist in the keystore. |
| SEC-202 | `credential_damaged` | error | no | 0.1.0 | The keystore entry of the credential cannot be read; delete it and create the credential again. |
| SEC-301 | `indexer_not_confirmed` | error | no | 0.1.0 | Level 2 is not enabled in the user configuration (`[level2] enabled`) or not confirmed for this project, so no indexer is started. |
| SEC-401 | `credential_rejected` | error | no | 0.1.0 | The platform rejected the credential. |
| SEC-402 | `keystore_access_denied` | error | no | 0.1.0 | The OS keystore denied access. |
| SEC-403 | `indexer_not_permitted` | error | no | 0.1.0 | The caller may not confirm or start indexers; only the local owner may (ADR 0033, decision 10). |
| SEC-601 | `keystore_unavailable` | error | no | 0.1.0 | The OS keystore service is not available. |
| SEC-901 | `memory_lock_failed` | error | no | 0.1.0 | Locking secret memory against swapping failed. |

## NET – Network and platforms (GitHub, GitLab ...)

Owner: `codeskimr_source`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| NET-501 | `request_timeout` | error | yes | 0.1.0 | A request to an external platform timed out. (deprecated) |
| NET-502 | `rate_limited` | error | yes | 0.1.0 | The external platform rate-limited the request. (deprecated) |
| NET-601 | `oauth_flow_failed` | error | no | 0.1.0 | The OAuth device flow did not complete. |

## AUTH – Caller identity and permissions

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| AUTH-401 | `permission_denied` | error | no | 0.1.0 | The caller lacks the permission this action needs. |

## API – REST and WebSocket

Owner: `codeskimr_server`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| API-101 | `request_invalid` | error | no | 0.1.0 | The REST request failed validation. |
| API-102 | `bind_address_not_local` | error | no | 0.1.0 | The server was asked to listen on an address that is not a loopback address. |
| API-201 | `command_not_found` | error | no | 0.1.0 | The request names a command, tool or route that does not exist. |
| API-301 | `server_bind_failed` | error | no | 0.1.0 | The server could not listen on its address, for example because the port is taken. |
| API-401 | `token_missing_or_invalid` | error | no | 0.1.0 | The request lacks a valid installation token. |
| API-402 | `host_or_origin_rejected` | error | no | 0.1.0 | The Host or Origin header of the request is not one of this server. |
| API-403 | `launch_code_invalid` | error | no | 0.1.0 | The one-time launch code is wrong, already used or expired. |
| API-501 | `request_too_large` | error | no | 0.1.0 | The request body is larger than the server accepts. |
| API-502 | `server_busy` | error | yes | 0.1.0 | The server already serves as many event streams as it allows. |
| API-503 | `request_timed_out` | error | yes | 0.1.0 | The request took longer than the server waits for it. |
| API-504 | `confirm_window_rate_limited` | error | yes | 0.9.0 | A confirmation window was opened a moment ago; try again after the pause. |
| API-601 | `server_not_reachable` | error | yes | 0.1.0 | The command needs a running local server and could not reach it. |

## MCP – MCP server

Owner: `codeskimr_mcp`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| MCP-101 | `tool_arguments_invalid` | error | no | 0.1.0 | MCP tool arguments failed validation. |
| MCP-201 | `project_not_registered` | error | no | 0.1.0 | The requested project is not registered. |
| MCP-202 | `symbol_not_found` | error | no | 0.1.0 | No symbol with this id or qualified name exists in the newest snapshot, or a short name fits several symbols (params.candidates lists them). params.not_indexed names a file type (css, scss, less) that is not indexed: the symbol is named like such a file, and its classes are no symbols. |
| MCP-203 | `project_not_scanned` | error | yes | 0.1.0 | The project has no snapshot yet; scan it first. |
| MCP-204 | `mcp_switched_off` | error | no | 1.1.0 | MCP is switched off in the settings; no tool runs until it is switched on again. |
| MCP-501 | `response_limit_exceeded` | info | no | 0.1.0 | The result was truncated to the configured limit: its size, or for usages the requested depth (parameter depth). Where the answer has `next_offset`, the rest is read with it as `offset`. |

## CLI – Command line

Owner: `codeskimr_cli`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| CLI-101 | `cli_arguments_invalid` | error | no | 0.1.0 | Command-line arguments are invalid. |
| CLI-102 | `watch_needs_folder` | error | no | 0.1.0 | Watch mode needs a local folder; a Git URL cannot be watched. |
| CLI-103 | `secret_input_invalid` | error | no | 0.1.0 | No secret could be read from the terminal or standard input, or it was empty. |

## I18N – Translations

Owner: `codeskimr_i18n`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| I18N-201 | `message_key_missing` | error | no | 0.1.0 | A message key is missing for the active language (falls back to English). |

## EXP – Export

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| EXP-201 | `export_bundle_missing` | error | no | 0.1.0 | The built export page of the UI is missing or unusable. |
| EXP-501 | `export_running` | error | yes | 1.0.0 | An export of the same project is already running; try again when it has ended (ADR 0090). |
| EXP-502 | `export_too_large` | error | no | 1.0.0 | The project has more references than export.max_references allows, so the export page would be too large for a browser (ADR 0090). |
| EXP-601 | `export_write_failed` | error | no | 0.1.0 | The export file could not be written. |

## ANN – Annotations and alerts (ADR 0068)

Owner: `codeskimr_application, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| ANN-101 | `annotation_target_not_found` | error | no | 0.1.0 | The symbol an annotation is meant for is not in the newest snapshot of the project. |
| ANN-102 | `annotation_text_too_long` | error | no | 0.1.0 | The text or the title of an annotation is longer than the configured limit. |
| ANN-103 | `annotation_invalid` | error | no | 0.1.0 | The fields of an annotation do not fit its kind (for example a due date on a note), or a required text or title is missing or empty. |
| ANN-104 | `annotation_assignee_too_long` | error | no | 0.1.0 | The assignee of a task is longer than the configured limit. |
| ANN-105 | `annotation_target_too_long` | error | no | 0.1.0 | The qualified name or a parameter type of the symbol of an annotation is longer than the configured limit, or the symbol has more parameter types than allowed. |
| ANN-201 | `annotation_not_found` | error | no | 0.1.0 | No annotation with this id exists. |
| ANN-202 | `alert_not_found` | error | no | 0.1.0 | No alert with this id exists. |
| ANN-301 | `critical_already_marked` | error | no | 0.1.0 | The symbol already has a critical mark; a symbol has at most one. |

## CMP – Comparison of scans and of symbols (ADR 0097, ADR 0154)

Owner: `codeskimr_application, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| CMP-101 | `comparison_order_invalid` | error | no | 1.1.0 | The base of a comparison is not an older snapshot than its target; the base is the older snapshot, the target the newer one (ADR 0097). |
| CMP-201 | `snapshot_not_found` | error | no | 1.1.0 | A snapshot of the comparison does not exist or retention has removed it; only the retained snapshots of the project can be compared, and a project with one snapshot has nothing to compare (ADR 0097). |
| CMP-301 | `naming_rules_differ` | error | yes | 1.1.0 | The two snapshots were scanned with different naming rules, so their symbols cannot be matched by name; a full scan of the project writes a snapshot with the current rules and the comparison can be repeated (ADR 0097). |
| CMP-401 | `symbol_compared_with_itself` | error | no | 1.1.0 | Both sides of the comparison of two symbols name the same symbol or the same lines; choose a second one (ADR 0154). |
| CMP-402 | `no_code_to_compare` | error | no | 1.1.0 | A side of the comparison of two symbols has no code that can be shown: the project is a Git source and not a folder on this machine, or the lines do not exist (ADR 0154). |
| CMP-403 | `base_not_found` | error | no | 1.1.0 | No retained scan of the project has the tag, branch, commit or release that was chosen as the base of the change; scan that state first or choose a snapshot (ADR 0263, ADR 0290). |
| CMP-404 | `base_ambiguous` | error | no | 1.1.0 | The start of a commit hash that was chosen as the base fits several commits of the scans; give more characters of the hash (ADR 0263). |
| CMP-405 | `base_work_failed` | error | no | 2.0.0 | The tree of the commit chosen as the base cannot be written into the work folder of a base scan: it is over a limit (files, bytes, depth or time), the free disk space is too small, the work folder cannot be made, or the clone has no history for the commit (ADR 0305). |
| CMP-406 | `base_scan_rate_limited` | error | yes | 2.0.0 | The project has started as many base scans in the last hour as compare.base_scan_per_hour allows; wait, or choose a base that was scanned already (ADR 0305). |
| CMP-407 | `base_fetch_over_limit` | error | no | 2.0.0 | Fetching the missing commit of a base took longer or loaded more data than compare.base_fetch_seconds and compare.base_fetch_max_bytes allow (ADR 0305). |

## UI – Frontend

Owner: `web`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| UI-201 | `api_unreachable` | error | no | 0.1.0 | The UI cannot reach the local server. |
| UI-901 | `unexpected_ui_error` | error | no | 0.1.0 | An uncaught exception was converted at a feature boundary (bug). |

## CHK – Convention-check findings (not failures)

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| CHK-101 | `literal_found` | error | no | 0.1.0 | A literal outside the allowed exceptions was found. |
| CHK-102 | `duplicate_block` | error | no | 0.1.0 | A code block duplicates existing code. |
| CHK-103 | `layer_violation` | error | no | 0.1.0 | A dependency points against the allowed direction. |
| CHK-104 | `function_too_long` | error | no | 0.1.0 | A function exceeds the configured length. |
| CHK-105 | `complexity_too_high` | error | no | 0.1.0 | A function exceeds the configured cognitive complexity. |
| CHK-106 | `too_many_parameters` | error | no | 0.9.0 | A function has more parameters than the configured maximum. |
| CHK-107 | `rule_violation` | error | no | 1.1.0 | Code breaks an architecture rule of the project. |

## JOB – Job register: scans of other processes (ADR 0120)

Owner: `codeskimr_application, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| JOB-101 | `job_not_cancellable` | error | no | 1.1.0 | There is no such job, it has ended already or its program cannot be stopped from here. |
| JOB-102 | `job_cancelled` | info | yes | 1.1.0 | A statistics query, an export or a look into a folder for sub projects was cancelled; nothing was returned (ADR 0123). |

## INS – Instructions for agents (ADR 0153)

Owner: `codeskimr_application, codeskimr_storage, codeskimr_mcp`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| INS-101 | `instruction_scope_unknown` | error | no | 1.1.0 | The scope of an instruction is unknown: its kind is not project, folder, module or symbol, or its name does not fit the kind. |
| INS-102 | `instruction_text_too_large` | error | no | 1.1.0 | The title, the text or the reason of an instruction is longer than the limit. |
| INS-103 | `instruction_invalid` | error | no | 1.1.0 | The title or the text of an instruction is empty, or a field does not fit the document. |
| INS-104 | `instruction_path_not_allowed` | error | no | 1.1.0 | A file of an import or an export is not allowed: it is outside the project folder, a link, not a regular text file, not one of the names that may be written, the project has no folder on this machine, or the file could not be read or written. |
| INS-105 | `instruction_export_empty` | error | no | 1.1.0 | The export holds no approved instruction for all agents, so no file is written; an existing file is kept. |
| INS-106 | `instruction_no_main_project` | error | no | 1.1.0 | An instruction for all sub projects was written from a project that has no main project, or in a form that cannot be inherited (not for all agents, or not for the whole project). |
| INS-201 | `instruction_not_found` | error | no | 1.1.0 | No instruction with this id exists, or the caller may not see it. |
| INS-301 | `instruction_conflict` | error | no | 1.1.0 | The revision does not match: the text was changed since it was read, or since the proposal was reviewed. Nothing was saved. |
| INS-401 | `instruction_not_allowed` | error | no | 1.1.0 | Agents may not write instructions: the setting instructions.agent_write is off. |
| INS-501 | `instruction_too_many` | error | no | 1.1.0 | The project holds the most instructions or open proposals that are allowed. |
| INS-502 | `instruction_too_many_writes` | error | yes | 1.1.0 | Too many instruction writes in the last minute; try again later. |

## XPL – Explanation of code (ADR 0158)

Owner: `codeskimr`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| XPL-201 | `symbol_has_no_body` | error | no | 1.1.0 | The symbol has no code of a kind that this view explains: the flow diagram, the sequence and the pseudocode need a function, method or constructor (ADR 0158, ADR 0228). |
| XPL-203 | `source_not_on_machine` | error | no | 1.1.0 | The project is a Git source that has no clone on this machine yet, so its code cannot be read to explain it (ADR 0158, ADR 0255). |
| XPL-202 | `language_not_covered` | error | no | 1.1.0 | The language pack of the symbol has no flow.scm, or the code cannot be read into a flow, so the flow diagram is not offered for it (ADR 0158). |
| XPL-501 | `file_too_long_to_explain` | error | no | 1.1.0 | The file of the symbol has more lines than the explanation reads, so its flow diagram is not offered (ADR 0158). |
| XPL-204 | `review_not_in_memory` | error | no | 1.1.0 | The result of this AI code review is not in memory any more: the program was restarted since, or the result was dropped because newer ones took its place. Reviews are never stored on disk (ADR 0257). |
| XPL-301 | `file_changed_since_scan` | error | yes | 1.1.0 | The file of the symbol changed since the newest scan and its lines no longer fit the symbol, so no flow diagram can be drawn; a new scan makes the symbol match the file again (ADR 0158). |
| XPL-401 | `ai_explanation_switched_off` | error | no | 1.1.0 | The AI explanation is switched off in the settings, so no source text is sent (ADR 0187). |
| XPL-403 | `code_holds_a_secret` | error | no | 1.1.0 | The source text of the symbol looks like it holds a secret (a key, a token, a password), so it is never sent to an AI provider (ADR 0187). |
| XPL-402 | `ai_provider_not_set_up` | error | no | 1.1.0 | The AI explanation is on, but no provider is chosen, or the provider needs an API key that is not stored yet (ADR 0187). |
| XPL-404 | `ai_preview_not_confirmed` | error | no | 1.1.0 | The text was asked to be sent without the preview that names it, or the text changed since the preview, so nothing was sent (ADR 0187). |
| XPL-502 | `symbol_too_long_to_send` | error | no | 1.1.0 | The source text of the symbol is longer than explain.ai.max_chars, so it is refused and not cut (ADR 0187). |
| XPL-503 | `review_too_long_to_send` | error | no | 1.1.0 | The text of the AI code review is longer than explain.ai.review_max_chars, so it is refused and not cut; deselect files to make it smaller (ADR 0257). |
| XPL-601 | `ai_provider_unreachable` | error | yes | 1.1.0 | The AI provider did not answer: the connection failed or timed out (ADR 0187). |
| XPL-602 | `ai_provider_refused` | error | no | 1.1.0 | The AI provider refused the request or answered with something that is not an explanation, for example a wrong API key or an unknown model (ADR 0187). |
| XPL-603 | `ai_answer_cut_off` | error | no | 1.1.0 | The model used up explain.ai.max_output_tokens before it wrote an answer, as a reasoning model does with its thoughts. Raise the limit (ADR 0187). |
| XPL-604 | `ai_too_many_requests` | error | yes | 1.1.0 | More requests to the AI provider run at the same time than the program allows; a new one is not started (ADR 0199). |
| XPL-302 | `agent_explanation_stale` | error | no | 2.0.0 | The text of an agent was written for another state of the symbol than the one of the newest scan (its content hash differs), so it is not stored. Scan again, read the list again and write for the new state (ADR 0292). |
| XPL-101 | `agent_explanation_text_not_allowed` | error | no | 2.0.0 | The text, the change note or the revision of an agent is empty, longer than allowed, or holds a control or invisible character, or a write call carries more entries than allowed (ADR 0292). |
| XPL-504 | `too_many_agent_explanations` | error | no | 2.0.0 | The project holds the most explanations of agents that it may keep; a new one is not stored (ADR 0292). |
| XPL-205 | `symbol_cannot_be_explained` | error | no | 2.0.0 | The symbol is not in the newest snapshot or is of a kind that no explanation is kept for (ADR 0292). |
| XPL-405 | `agent_explanations_not_allowed` | error | no | 2.0.0 | The project does not let agents write explanations: the setting is off (ADR 0292). |
| XPL-505 | `too_many_agent_explanation_writes` | error | yes | 2.0.0 | Too many calls that write explanations in the last minute; try again later (ADR 0292). |

## EDT – Editor extension: keys and pairing (ADR 0261)

Owner: `codeskimr_server, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| EDT-101 | `editor_path_invalid` | error | no | 1.1.0 | The path of an editor call is not a plain relative path: it is empty, absolute, names a drive, has a .. or empty part, a backslash or a control character, or is too long. Nothing was read (ADR 0261, S-05). |
| EDT-201 | `editor_pairing_paused` | error | yes | 1.1.0 | Too many wrong pairing codes were sent, so pairing is paused for a while; the answer says in Retry-After how long. Start a new pairing in the app after the pause (ADR 0261). |
| EDT-202 | `editor_not_found` | error | no | 1.1.0 | No connected editor has this id, or its key was disconnected already (ADR 0261). |
| EDT-203 | `editor_file_not_found` | error | no | 1.1.0 | The newest scan of the project holds no file with this path: it was not scanned (left out, new since the scan) or lies outside the sub path of the sub project (ADR 0261). |
| EDT-401 | `editor_pairing_code_invalid` | error | no | 1.1.0 | The pairing code is wrong, used, expired or voided; the answer does not say which. Start a new pairing in the app (ADR 0261). |
| EDT-501 | `too_many_editor_keys` | error | no | 1.1.0 | 16 editors are connected already, which is the most. Disconnect one in the settings, then pair again (ADR 0261). |

## RVW – Reviews of a change (ADR 0291)

Owner: `codeskimr_application, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| RVW-101 | `review_scope_invalid` | error | no | 2.0.0 | A review needs a base snapshot and at least one target snapshot that is newer than the base (ADR 0291). Nothing is changed. |
| RVW-201 | `review_not_found` | error | no | 2.0.0 | No review with this id exists in the project (ADR 0291). |
| RVW-202 | `review_item_not_found` | error | no | 2.0.0 | The review has no item for this symbol or file (ADR 0291). |
| RVW-301 | `review_name_taken` | error | no | 2.0.0 | Another review of the project already has this name. Review names are unique within a project (ADR 0291). Nothing is changed. |

## WRK – Pieces of work that an agent does (ADR 0315)

Owner: `codeskimr_application, codeskimr_storage`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| WRK-201 | `work_not_found` | error | no | 2.0.0 | No piece of work with this id exists in the project (ADR 0315). |
| WRK-301 | `work_fetch_over_limit` | error | no | 2.0.0 | The fetch of the tip of a followed branch ran into a limit (seconds, bytes or number of refs) and was stopped. Nothing of it is kept (ADR 0315). |
| WRK-302 | `work_branch_not_on_remote` | error | no | 2.0.0 | The remote has no branch of this name any more, or the name cannot be fetched (ADR 0315). |
| WRK-101 | `work_plan_invalid` | error | no | 2.0.0 | The plan of an agent is empty or longer than work.plan_chars, or the branch name it gave is empty or longer than 200 characters. Nothing is stored (ADR 0317). |
| WRK-202 | `work_for_branch_not_found` | error | no | 2.0.0 | The project has no followed work for this branch, or no branch was given and the project does not have exactly one followed work in the phase plan (ADR 0317). |
| WRK-203 | `work_plan_not_found` | error | no | 2.0.0 | The work has no plan yet, so there is nothing to decide on (ADR 0317). |
| WRK-303 | `work_plan_changed` | error | no | 2.0.0 | The plan changed after the person was shown it: the decision was made for another version and is refused. Read the plan again and decide anew (ADR 0317). |
| WRK-401 | `work_not_followed` | error | no | 2.0.0 | The project does not follow its branches (ADR 0316), so an agent may not hand in a plan. A person switches following on in the area Work in progress (ADR 0317). |
| WRK-505 | `work_plan_writes_over_limit` | error | no | 2.0.0 | An agent handed in more plans for one work in the last hour than work.plan_writes_per_hour allows. Nothing is stored (ADR 0317). |

## TRC – Stack traces mapped to the code (ADR 0311)

Owner: `codeskimr_application`

| Code | Name | Severity | Retryable | Since | Description |
|---|---|---|---|---|---|
| TRC-101 | `stack_trace_language_unknown` | error | no | 2.0.0 | The pasted text reads as no stack trace of a language CodeSkimr knows (ADR 0311). Nothing is stored; name the language to read it as that language. |
| TRC-102 | `stack_trace_without_frames` | error | no | 2.0.0 | The pasted text holds no frame in the language that was named (ADR 0311). Nothing is stored. |
| TRC-103 | `stack_trace_input_unreadable` | error | no | 2.0.0 | The file or the standard input that should hold the stack trace could not be read (ADR 0311). |
| TRC-501 | `stack_trace_budget_exceeded` | error | yes | 2.0.0 | Mapping the frames of a stack trace to the code took longer than the time budget of a request (ADR 0311); the request ended without a partial answer. Try fewer frames. |

## Details

A code may carry named details that its message uses as variables (ADR 0296).

| Code | Details |
|---|---|
| CFG-101 | `namespace`, `layer`, `other_layer` |
| INS-501 | `limit`, `held` |
