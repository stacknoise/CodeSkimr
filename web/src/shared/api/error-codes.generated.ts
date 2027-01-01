// Generated from errors/error-codes.toml by tools/codegen. Do not edit.

/** Id of a registered error code, e.g. `SRC-201`. */
export type ErrorCode =
  | "APP-201"
  | "APP-202"
  | "APP-301"
  | "APP-901"
  | "APP-601"
  | "APP-602"
  | "APP-603"
  | "APP-604"
  | "APP-605"
  | "APP-606"
  | "APP-607"
  | "APP-608"
  | "CFG-101"
  | "CFG-102"
  | "CFG-103"
  | "CFG-104"
  | "CFG-105"
  | "CFG-106"
  | "CFG-107"
  | "CFG-108"
  | "CFG-109"
  | "CFG-110"
  | "CFG-111"
  | "CFG-112"
  | "CFG-113"
  | "CFG-114"
  | "PRJ-101"
  | "PRJ-102"
  | "PRJ-103"
  | "PRJ-105"
  | "PRJ-114"
  | "PRJ-115"
  | "PRJ-116"
  | "PRJ-117"
  | "PRJ-118"
  | "PRJ-119"
  | "PRJ-106"
  | "PRJ-107"
  | "PRJ-108"
  | "PRJ-109"
  | "PRJ-110"
  | "PRJ-111"
  | "PRJ-112"
  | "PRJ-113"
  | "PRJ-120"
  | "PRJ-130"
  | "PRJ-131"
  | "PRJ-132"
  | "PRJ-133"
  | "PRJ-201"
  | "PRJ-301"
  | "PRJ-302"
  | "PRJ-303"
  | "PRJ-304"
  | "PRJ-305"
  | "PRJ-501"
  | "PRJ-502"
  | "PRJ-503"
  | "PRJ-504"
  | "SRC-201"
  | "SRC-202"
  | "SRC-401"
  | "SRC-501"
  | "SRC-601"
  | "SRC-602"
  | "PRS-101"
  | "PRS-102"
  | "PRS-103"
  | "PRS-104"
  | "PRS-105"
  | "PRS-201"
  | "PRS-301"
  | "PRS-501"
  | "RES-101"
  | "RES-201"
  | "RES-301"
  | "RES-302"
  | "RES-303"
  | "RES-304"
  | "RES-305"
  | "RES-501"
  | "RES-502"
  | "RES-503"
  | "RES-504"
  | "RES-601"
  | "RES-602"
  | "IDX-301"
  | "STO-301"
  | "STO-302"
  | "STO-303"
  | "STO-501"
  | "STO-502"
  | "STO-601"
  | "STO-901"
  | "SEC-201"
  | "SEC-202"
  | "SEC-301"
  | "SEC-401"
  | "SEC-402"
  | "SEC-403"
  | "SEC-601"
  | "SEC-901"
  | "NET-501"
  | "NET-502"
  | "NET-601"
  | "AUTH-401"
  | "API-101"
  | "API-102"
  | "API-201"
  | "API-301"
  | "API-401"
  | "API-402"
  | "API-403"
  | "API-501"
  | "API-502"
  | "API-503"
  | "API-504"
  | "API-601"
  | "MCP-101"
  | "MCP-201"
  | "MCP-202"
  | "MCP-203"
  | "MCP-204"
  | "MCP-501"
  | "CLI-101"
  | "CLI-102"
  | "CLI-103"
  | "I18N-201"
  | "EXP-201"
  | "EXP-501"
  | "EXP-502"
  | "EXP-601"
  | "ANN-101"
  | "ANN-102"
  | "ANN-103"
  | "ANN-104"
  | "ANN-105"
  | "ANN-201"
  | "ANN-202"
  | "ANN-301"
  | "CMP-101"
  | "CMP-201"
  | "CMP-301"
  | "CMP-401"
  | "CMP-402"
  | "CMP-403"
  | "CMP-404"
  | "CMP-405"
  | "CMP-406"
  | "CMP-407"
  | "UI-201"
  | "UI-901"
  | "CHK-101"
  | "CHK-102"
  | "CHK-103"
  | "CHK-104"
  | "CHK-105"
  | "CHK-106"
  | "CHK-107"
  | "JOB-101"
  | "JOB-102"
  | "INS-101"
  | "INS-102"
  | "INS-103"
  | "INS-104"
  | "INS-105"
  | "INS-106"
  | "INS-201"
  | "INS-301"
  | "INS-401"
  | "INS-501"
  | "INS-502"
  | "XPL-201"
  | "XPL-203"
  | "XPL-202"
  | "XPL-501"
  | "XPL-204"
  | "XPL-301"
  | "XPL-401"
  | "XPL-403"
  | "XPL-402"
  | "XPL-404"
  | "XPL-502"
  | "XPL-503"
  | "XPL-601"
  | "XPL-602"
  | "XPL-603"
  | "XPL-604"
  | "EDT-101"
  | "EDT-201"
  | "EDT-202"
  | "EDT-203"
  | "EDT-401"
  | "EDT-501"
  | "RVW-101"
  | "RVW-201"
  | "RVW-202"
  | "RVW-301"
  | "WRK-201"
  | "WRK-301"
  | "WRK-302"
  | "WRK-101"
  | "WRK-202"
  | "WRK-203"
  | "WRK-303"
  | "WRK-401"
  | "WRK-505"
  | "XPL-302"
  | "XPL-101"
  | "XPL-504"
  | "XPL-205"
  | "XPL-405"
  | "XPL-505"
  | "TRC-101"
  | "TRC-102"
  | "TRC-103"
  | "TRC-501"
;

/** Static data of one error code. */
export interface ErrorCodeInfo {
  id: ErrorCode;
  name: string;
  group: string;
  class: string;
  severity: "error" | "warning" | "info";
  retryable: boolean;
  description: string;
  since: string;
  deprecated: boolean;
  messageKey: string;
}

/** All registered error codes by id. */
export const ERROR_CODES: Record<ErrorCode, ErrorCodeInfo> = {
  "APP-201": { id: "APP-201", name: "data_dir_unavailable", group: "APP", class: "not_found", severity: "error", retryable: false, description: "The user data directory cannot be created or opened.", since: "0.1.0", deprecated: false, messageKey: "error-APP-201" },
  "APP-202": { id: "APP-202", name: "launch_file_unavailable", group: "APP", class: "not_found", severity: "error", retryable: true, description: "The private file for starting the browser could not be created.", since: "0.1.0", deprecated: false, messageKey: "error-APP-202" },
  "APP-301": { id: "APP-301", name: "instance_already_running", group: "APP", class: "conflict", severity: "error", retryable: false, description: "Another CodeSkimr instance holds the workspace; connecting to it failed.", since: "0.1.0", deprecated: true, messageKey: "error-APP-301" },
  "APP-901": { id: "APP-901", name: "unexpected_internal_error", group: "APP", class: "internal", severity: "error", retryable: false, description: "An unexpected internal error occurred (bug).", since: "0.1.0", deprecated: false, messageKey: "error-APP-901" },
  "APP-601": { id: "APP-601", name: "browser_start_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The system did not start a browser for the launch file.", since: "0.1.0", deprecated: false, messageKey: "error-APP-601" },
  "APP-602": { id: "APP-602", name: "language_packs_unavailable", group: "APP", class: "external", severity: "error", retryable: true, description: "The language packs built into the program could not be written to the data directory.", since: "0.1.0", deprecated: false, messageKey: "error-APP-602" },
  "APP-603": { id: "APP-603", name: "tray_start_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The program could not start itself in the background or show its tray icon.", since: "0.1.0", deprecated: false, messageKey: "error-APP-603" },
  "APP-604": { id: "APP-604", name: "confirm_window_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The console window for the level 2 confirmation could not be started; the screen shows the command instead.", since: "0.9.0", deprecated: false, messageKey: "error-APP-604" },
  "APP-605": { id: "APP-605", name: "project_file_open_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The system did not start a program for the project file.", since: "1.1.0", deprecated: false, messageKey: "error-APP-605" },
  "APP-606": { id: "APP-606", name: "log_folder_open_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The system did not open the folder of the log files.", since: "1.1.0", deprecated: false, messageKey: "error-APP-606" },
  "APP-607": { id: "APP-607", name: "log_file_unavailable", group: "APP", class: "external", severity: "error", retryable: true, description: "The log file does not exist, cannot be read or cannot be emptied.", since: "1.1.0", deprecated: false, messageKey: "error-APP-607" },
  "APP-608": { id: "APP-608", name: "autostart_failed", group: "APP", class: "external", severity: "error", retryable: true, description: "The start with the login of the user could not be switched on, switched off or read.", since: "2.0.0", deprecated: false, messageKey: "error-APP-608" },
  "CFG-101": { id: "CFG-101", name: "config_invalid_value", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "A configuration value is outside its allowed range or has the wrong type.", since: "0.1.0", deprecated: false, messageKey: "error-CFG-101" },
  "CFG-102": { id: "CFG-102", name: "config_parse_failed", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "A configuration file is not valid TOML.", since: "0.1.0", deprecated: false, messageKey: "error-CFG-102" },
  "CFG-103": { id: "CFG-103", name: "config_unknown_key", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "A configuration file or flag sets a key that does not exist.", since: "0.1.0", deprecated: false, messageKey: "error-CFG-103" },
  "CFG-104": { id: "CFG-104", name: "project_file_not_writable", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The project file `.codeskimr.toml` could not be written.", since: "0.9.0", deprecated: false, messageKey: "error-CFG-104" },
  "CFG-105": { id: "CFG-105", name: "level2_switch_off", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "Level 2 is not enabled in the user configuration; the program does not enable it itself.", since: "0.9.0", deprecated: false, messageKey: "error-CFG-105" },
  "CFG-106": { id: "CFG-106", name: "project_file_changed", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The project file `.codeskimr.toml` changed after the screen read it, so saving would overwrite that change.", since: "1.1.0", deprecated: false, messageKey: "error-CFG-106" },
  "CFG-107": { id: "CFG-107", name: "bridge_rule_too_wide", group: "CFG", class: "invalid_input", severity: "warning", retryable: false, description: "A bridge rule of the project would link more places than `bridges.max_links` allows, so it links none; narrow its patterns (ADR 0126).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-107" },
  "CFG-108": { id: "CFG-108", name: "baseline_not_writable", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The baseline file `.codeskimr-conventions-baseline.toml` of the project could not be written (ADR 0142).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-108" },
  "CFG-109": { id: "CFG-109", name: "layers_not_replaceable", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The project file `.codeskimr.toml` writes `layers` as an inline array, which the layer editor cannot replace; write them as `[[layers]]` tables (issue 487).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-109" },
  "CFG-110": { id: "CFG-110", name: "architecture_write_not_allowed", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The setting `architecture.agent_write` of the project is `off`, so an agent may not change its layers and rules through MCP (ADR 0188).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-110" },
  "CFG-111": { id: "CFG-111", name: "architecture_weakening_not_allowed", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The change would loosen the layers or rules, and the setting `architecture.agent_write` of the project allows only changes that strengthen them (ADR 0188).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-111" },
  "CFG-112": { id: "CFG-112", name: "architecture_preview_mismatch", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "The change was not applied: the digest does not belong to the preview of this change and the current file, so ask for a new preview first (ADR 0188).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-112" },
  "CFG-113": { id: "CFG-113", name: "architecture_too_many_writes", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "Too many changes of the layers and rules by agents in the last minute (ADR 0188).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-113" },
  "CFG-114": { id: "CFG-114", name: "bridge_project_unknown", group: "CFG", class: "invalid_input", severity: "error", retryable: false, description: "A bridge rule of a main project names no sub project on one of its sides, or one that is no sub project of it (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-CFG-114" },
  "PRJ-101": { id: "PRJ-101", name: "project_source_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The given source is neither an existing folder nor a valid Git URL. A command for an existing project also takes its id or its display name.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-101" },
  "PRJ-102": { id: "PRJ-102", name: "project_name_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The display name of a project is empty, has control or invisible characters or is too long.", since: "1.0.0", deprecated: false, messageKey: "error-PRJ-102" },
  "PRJ-103": { id: "PRJ-103", name: "project_scope_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The scope of a project names a folder that is not a folder inside the project (empty, absolute, with a drive, or leaving the project through ..), a language with an invalid name, or more entries than scan.max_scope_entries allows.", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-103" },
  "PRJ-105": { id: "PRJ-105", name: "project_recent_scans_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The number of last scans a project lists is 0 or above the limit (the larger of scans.recent_max and scans.recent_count).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-105" },
  "PRJ-114": { id: "PRJ-114", name: "git_history_settings_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The settings of the Git history are not valid: the depth is 0 or above the limit, the display of authors is unknown, or names in exports were switched on without the confirmation of the owner (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-114" },
  "PRJ-115": { id: "PRJ-115", name: "git_history_off", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The Git history of the project is off, so it is not read. The owner switches it on in the settings first (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-115" },
  "PRJ-116": { id: "PRJ-116", name: "git_history_incomplete", group: "PRJ", class: "invalid_input", severity: "warning", retryable: true, description: "The Git history was read, but not to the end: a limit of time or number was hit, or an object of the repository may not be read. The older part is missing. What was read is stored (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-116" },
  "PRJ-117": { id: "PRJ-117", name: "git_history_path_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The path asked for in the Git history is empty, too long or holds a control character, so it cannot be a path of the repository (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-117" },
  "PRJ-118": { id: "PRJ-118", name: "git_history_ticket_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The ticket asked for in the Git history is empty, too long, or holds a blank or a control character, so it cannot be a ticket number of a commit subject (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-118" },
  "PRJ-119": { id: "PRJ-119", name: "git_ticket_settings_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The ticket patterns or the link template of the Git history are not valid: too many patterns, a pattern that is blank, too long, too big or does not compile, or a link template without a safe scheme or without the place for the ticket (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-119" },
  "PRJ-106": { id: "PRJ-106", name: "project_name_ambiguous", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The display name belongs to several registered projects; give the id of one from the project list (issue 1333).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-106" },
  "PRJ-107": { id: "PRJ-107", name: "sub_path_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The sub path of a sub project is empty, absolute, names a drive, has a .. part or a control character, is too long, has a part that starts with - or is the folder of Git or a Windows device name, or is no folder inside the source of its main project (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-107" },
  "PRJ-108": { id: "PRJ-108", name: "sub_path_overlaps", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The sub path equals the sub path of another sub project of the same main project, or lies above or below it; sub paths never overlap (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-108" },
  "PRJ-109": { id: "PRJ-109", name: "sub_project_nesting", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "A sub project cannot be a main project and a main project cannot be a sub project; only one level exists (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-109" },
  "PRJ-110": { id: "PRJ-110", name: "sub_project_source_unsupported", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The source of a sub project is not the source of its main project: a folder source needs a folder below the main folder, a Git source the same repository, branch and credential (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-110" },
  "PRJ-111": { id: "PRJ-111", name: "sub_project_name_taken", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The name of a new sub project is used by another project or twice in the same request; the name of a sub project is unique among all projects (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-111" },
  "PRJ-112": { id: "PRJ-112", name: "repo_file_not_adoptable", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The repository of a Git project has no `.codeskimr.toml` to take over, or the project has a local project file already (ADR 0255). Nothing is copied.", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-112" },
  "PRJ-113": { id: "PRJ-113", name: "sub_projects_choice_missing", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "A main project with sub projects cannot be removed without saying what happens to them: remove them too, or keep them as projects without a main project (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-113" },
  "PRJ-120": { id: "PRJ-120", name: "project_newest_snapshot_kept", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The newest snapshot of a project cannot be deleted: the views and the next scan build on it (ADR 0272). Nothing is deleted.", since: "2.0.0", deprecated: false, messageKey: "error-PRJ-120" },
  "PRJ-130": { id: "PRJ-130", name: "release_name_invalid", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The name or the note of a release is empty, longer than the limit or not on one line (ADR 0290). Nothing is changed.", since: "2.0.0", deprecated: false, messageKey: "error-PRJ-130" },
  "PRJ-131": { id: "PRJ-131", name: "release_name_taken", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "Another snapshot of the project already has this release name. Release names are unique within a project (ADR 0290). Nothing is changed.", since: "2.0.0", deprecated: false, messageKey: "error-PRJ-131" },
  "PRJ-132": { id: "PRJ-132", name: "release_not_deletable_as_snapshot", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "A release cannot be deleted like a snapshot: delete it in the list of releases and type its name, or take the name off first (ADR 0290). Nothing is deleted.", since: "2.0.0", deprecated: false, messageKey: "error-PRJ-132" },
  "PRJ-133": { id: "PRJ-133", name: "release_name_not_confirmed", group: "PRJ", class: "invalid_input", severity: "error", retryable: false, description: "The name that was typed to delete a release is not the name of the release (ADR 0290). Nothing is deleted.", since: "2.0.0", deprecated: false, messageKey: "error-PRJ-133" },
  "PRJ-201": { id: "PRJ-201", name: "project_not_found", group: "PRJ", class: "not_found", severity: "error", retryable: false, description: "No project with this id exists.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-201" },
  "PRJ-301": { id: "PRJ-301", name: "project_already_registered", group: "PRJ", class: "conflict", severity: "error", retryable: false, description: "A project with the same source is already registered.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-301" },
  "PRJ-302": { id: "PRJ-302", name: "snapshot_in_progress", group: "PRJ", class: "conflict", severity: "error", retryable: false, description: "A scan for this project is already running, in this or in another program.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-302" },
  "PRJ-303": { id: "PRJ-303", name: "scan_cancelled", group: "PRJ", class: "conflict", severity: "info", retryable: true, description: "The scan was cancelled by the user; no snapshot was written.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-303" },
  "PRJ-304": { id: "PRJ-304", name: "check_in_progress", group: "PRJ", class: "conflict", severity: "error", retryable: true, description: "A convention check for this project is already running.", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-304" },
  "PRJ-305": { id: "PRJ-305", name: "projects_not_all_removed", group: "PRJ", class: "conflict", severity: "error", retryable: false, description: "Removing a main project together with its sub projects stopped in the middle: the projects deleted before stay deleted, the others stay, and the main project is deleted last. The list of projects shows which remain (ADR 0256).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-305" },
  "PRJ-501": { id: "PRJ-501", name: "too_many_scans", group: "PRJ", class: "limit", severity: "error", retryable: true, description: "As many scans run at the same time as the server allows; try again when one has ended.", since: "0.1.0", deprecated: false, messageKey: "error-PRJ-501" },
  "PRJ-502": { id: "PRJ-502", name: "scan_report_not_stored", group: "PRJ", class: "limit", severity: "warning", retryable: false, description: "The report of the scan (its level and what level 2 did per language) could not be stored; the scan and its snapshot are stored.", since: "0.9.0", deprecated: false, messageKey: "error-PRJ-502" },
  "PRJ-503": { id: "PRJ-503", name: "scan_memory_limit", group: "PRJ", class: "limit", severity: "error", retryable: false, description: "The scan added more memory than scan.max_memory_mb allows, or the program passed 70 % of the installed memory, and the scan was stopped before the machine ran out of memory; no snapshot was written (ADR 0087).", since: "1.0.0", deprecated: false, messageKey: "error-PRJ-503" },
  "PRJ-504": { id: "PRJ-504", name: "level2_no_language", group: "PRJ", class: "limit", severity: "error", retryable: false, description: "Level 2 cannot be switched on for this project: none of its languages has a level 2 (ADR 0128).", since: "1.1.0", deprecated: false, messageKey: "error-PRJ-504" },
  "SRC-201": { id: "SRC-201", name: "source_path_not_found", group: "SRC", class: "not_found", severity: "error", retryable: false, description: "A source folder, a source file or a language pack folder does not exist or cannot be read.", since: "0.1.0", deprecated: false, messageKey: "error-SRC-201" },
  "SRC-202": { id: "SRC-202", name: "git_branch_not_found", group: "SRC", class: "not_found", severity: "error", retryable: false, description: "The requested branch does not exist on the remote.", since: "0.1.0", deprecated: false, messageKey: "error-SRC-202" },
  "SRC-401": { id: "SRC-401", name: "git_auth_required", group: "SRC", class: "permission", severity: "error", retryable: false, description: "The remote requires authentication and no usable credential is available.", since: "0.1.0", deprecated: false, messageKey: "error-SRC-401" },
  "SRC-501": { id: "SRC-501", name: "source_too_large", group: "SRC", class: "limit", severity: "error", retryable: false, description: "The source exceeds the configured size limit.", since: "0.1.0", deprecated: false, messageKey: "error-SRC-501" },
  "SRC-601": { id: "SRC-601", name: "git_fetch_failed", group: "SRC", class: "external", severity: "error", retryable: true, description: "Fetching from the Git remote failed (network or remote error).", since: "0.1.0", deprecated: false, messageKey: "error-SRC-601" },
  "SRC-602": { id: "SRC-602", name: "watcher_failed", group: "SRC", class: "external", severity: "error", retryable: false, description: "The file-system watcher could not be started or stopped unexpectedly.", since: "0.1.0", deprecated: false, messageKey: "error-SRC-602" },
  "PRS-101": { id: "PRS-101", name: "file_encoding_unsupported", group: "PRS", class: "invalid_input", severity: "error", retryable: false, description: "A source file is not valid UTF-8/UTF-16 and was skipped.", since: "0.1.0", deprecated: false, messageKey: "error-PRS-101" },
  "PRS-102": { id: "PRS-102", name: "file_unreadable", group: "PRS", class: "invalid_input", severity: "error", retryable: true, description: "A source file could not be read during the scan (gone or locked) and was skipped.", since: "1.0.0", deprecated: false, messageKey: "error-PRS-102" },
  "PRS-103": { id: "PRS-103", name: "file_syntax_errors", group: "PRS", class: "invalid_input", severity: "warning", retryable: false, description: "The parser read a source file with syntax errors; symbols and usages after the error may be missing.", since: "1.1.0", deprecated: false, messageKey: "error-PRS-103" },
  "PRS-104": { id: "PRS-104", name: "tsconfig_unreadable", group: "PRS", class: "invalid_input", severity: "warning", retryable: false, description: "A tsconfig.json that decides what the imports of TypeScript files name could not be read or is invalid; its aliases are ignored and those imports stay plain names.", since: "1.1.0", deprecated: false, messageKey: "error-PRS-104" },
  "PRS-105": { id: "PRS-105", name: "file_read_as_windows_1252", group: "PRS", class: "invalid_input", severity: "warning", retryable: false, description: "A source file is neither UTF-8 nor UTF-16 and was read as Windows-1252; columns of its places count the bytes of that decoded text.", since: "1.1.0", deprecated: false, messageKey: "error-PRS-105" },
  "PRS-201": { id: "PRS-201", name: "language_pack_missing", group: "PRS", class: "not_found", severity: "error", retryable: false, description: "No language pack is installed for this file type.", since: "0.1.0", deprecated: false, messageKey: "error-PRS-201" },
  "PRS-301": { id: "PRS-301", name: "language_pack_invalid", group: "PRS", class: "conflict", severity: "error", retryable: false, description: "A language pack's TOML or query files are invalid.", since: "0.1.0", deprecated: false, messageKey: "error-PRS-301" },
  "PRS-501": { id: "PRS-501", name: "parse_timeout", group: "PRS", class: "limit", severity: "error", retryable: false, description: "Parsing a single file exceeded the configured time limit.", since: "0.1.0", deprecated: false, messageKey: "error-PRS-501" },
  "RES-101": { id: "RES-101", name: "scip_index_invalid", group: "RES", class: "invalid_input", severity: "error", retryable: false, description: "A SCIP index cannot be read, is corrupt or names a file outside the project; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-101" },
  "RES-201": { id: "RES-201", name: "indexer_unavailable", group: "RES", class: "not_found", severity: "error", retryable: false, description: "The indexer of a language or its toolchain is not installed or is older than the version the language pack requires; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-201" },
  "RES-301": { id: "RES-301", name: "ambiguous_reference", group: "RES", class: "conflict", severity: "warning", retryable: false, description: "A reference matches several symbols; it was stored as probable.", since: "0.1.0", deprecated: false, messageKey: "error-RES-301" },
  "RES-302": { id: "RES-302", name: "scip_mapping_too_low", group: "RES", class: "conflict", severity: "error", retryable: false, description: "Too few occurrences of a SCIP index map onto project symbols; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-302" },
  "RES-303": { id: "RES-303", name: "scip_too_many_created_symbols", group: "RES", class: "conflict", severity: "error", retryable: false, description: "A SCIP index wants level 2 to create more symbols than level2.max_created_symbols allows; the whole import is refused and level 1 stays.", since: "0.1.0", deprecated: false, messageKey: "error-RES-303" },
  "RES-304": { id: "RES-304", name: "name_too_common", group: "RES", class: "conflict", severity: "warning", retryable: false, description: "A name reaches more symbols than scan.max_candidates and no scope or type narrows it down; the place was given up (ADR 0084).", since: "1.0.0", deprecated: false, messageKey: "error-RES-304" },
  "RES-305": { id: "RES-305", name: "scip_too_little_material", group: "RES", class: "conflict", severity: "warning", retryable: false, description: "A SCIP index holds fewer uses of project symbols than level2.min_project_uses; level 2 gave no verdict for the language and level 1 references stay (ADR 0170).", since: "1.1.0", deprecated: false, messageKey: "error-RES-305" },
  "RES-501": { id: "RES-501", name: "scip_index_too_large", group: "RES", class: "limit", severity: "error", retryable: false, description: "A SCIP index is larger than the configured limit and was refused; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-501" },
  "RES-502": { id: "RES-502", name: "indexer_timeout", group: "RES", class: "limit", severity: "error", retryable: false, description: "An indexer ran longer than level2.timeout_seconds and was stopped with all its child processes; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-502" },
  "RES-503": { id: "RES-503", name: "indexer_output_too_large", group: "RES", class: "limit", severity: "error", retryable: false, description: "An indexer wrote more than level2.max_output_bytes and was stopped; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-503" },
  "RES-504": { id: "RES-504", name: "indexer_memory_limit", group: "RES", class: "limit", severity: "error", retryable: false, description: "An indexer used more memory than level2.max_memory_mb and was stopped; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-504" },
  "RES-601": { id: "RES-601", name: "indexer_failed", group: "RES", class: "external", severity: "error", retryable: false, description: "An indexer could not be started or ended with an error; level 1 references stay.", since: "0.1.0", deprecated: false, messageKey: "error-RES-601" },
  "RES-602": { id: "RES-602", name: "indexer_compile_db_refused", group: "RES", class: "external", severity: "error", retryable: false, description: "The compilation database of a C or C++ project is missing, too large, unreadable or refused by the check of its flags and paths, so no indexer is started; level 1 references stay.", since: "1.1.0", deprecated: false, messageKey: "error-RES-602" },
  "IDX-301": { id: "IDX-301", name: "read_model_stale", group: "IDX", class: "conflict", severity: "info", retryable: false, description: "A read model is older than the current snapshot and is being rebuilt.", since: "0.1.0", deprecated: true, messageKey: "error-IDX-301" },
  "STO-301": { id: "STO-301", name: "schema_migration_failed", group: "STO", class: "conflict", severity: "error", retryable: false, description: "Applying a database migration failed.", since: "0.1.0", deprecated: false, messageKey: "error-STO-301" },
  "STO-302": { id: "STO-302", name: "transaction_conflict", group: "STO", class: "conflict", severity: "error", retryable: true, description: "A concurrent write conflicted; the operation can be retried.", since: "0.1.0", deprecated: false, messageKey: "error-STO-302" },
  "STO-303": { id: "STO-303", name: "snapshot_written_by_newer_version", group: "STO", class: "conflict", severity: "error", retryable: false, description: "The newest scan of the project was made by a newer version of the program; an older version does not write over it.", since: "2.0.0", deprecated: false, messageKey: "error-STO-303" },
  "STO-501": { id: "STO-501", name: "disk_full", group: "STO", class: "limit", severity: "error", retryable: false, description: "Not enough disk space to persist the snapshot.", since: "0.1.0", deprecated: false, messageKey: "error-STO-501" },
  "STO-502": { id: "STO-502", name: "not_enough_space_to_compact", group: "STO", class: "limit", severity: "error", retryable: false, description: "Not enough free disk space to shrink the project file; the file is unchanged.", since: "1.1.0", deprecated: false, messageKey: "error-STO-502" },
  "STO-601": { id: "STO-601", name: "database_failed", group: "STO", class: "external", severity: "error", retryable: false, description: "The database reported an error that is not covered by a more specific code.", since: "0.1.0", deprecated: false, messageKey: "error-STO-601" },
  "STO-901": { id: "STO-901", name: "stored_data_invalid", group: "STO", class: "internal", severity: "error", retryable: false, description: "Data read from the database violates the domain model; this is a bug or a damaged database.", since: "0.1.0", deprecated: false, messageKey: "error-STO-901" },
  "SEC-201": { id: "SEC-201", name: "credential_not_found", group: "SEC", class: "not_found", severity: "error", retryable: false, description: "The referenced credential does not exist in the keystore.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-201" },
  "SEC-202": { id: "SEC-202", name: "credential_damaged", group: "SEC", class: "not_found", severity: "error", retryable: false, description: "The keystore entry of the credential cannot be read; delete it and create the credential again.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-202" },
  "SEC-301": { id: "SEC-301", name: "indexer_not_confirmed", group: "SEC", class: "conflict", severity: "error", retryable: false, description: "Level 2 is not enabled in the user configuration (`[level2] enabled`) or not confirmed for this project, so no indexer is started.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-301" },
  "SEC-401": { id: "SEC-401", name: "credential_rejected", group: "SEC", class: "permission", severity: "error", retryable: false, description: "The platform rejected the credential.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-401" },
  "SEC-402": { id: "SEC-402", name: "keystore_access_denied", group: "SEC", class: "permission", severity: "error", retryable: false, description: "The OS keystore denied access.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-402" },
  "SEC-403": { id: "SEC-403", name: "indexer_not_permitted", group: "SEC", class: "permission", severity: "error", retryable: false, description: "The caller may not confirm or start indexers; only the local owner may (ADR 0033, decision 10).", since: "0.1.0", deprecated: false, messageKey: "error-SEC-403" },
  "SEC-601": { id: "SEC-601", name: "keystore_unavailable", group: "SEC", class: "external", severity: "error", retryable: false, description: "The OS keystore service is not available.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-601" },
  "SEC-901": { id: "SEC-901", name: "memory_lock_failed", group: "SEC", class: "internal", severity: "error", retryable: false, description: "Locking secret memory against swapping failed.", since: "0.1.0", deprecated: false, messageKey: "error-SEC-901" },
  "NET-501": { id: "NET-501", name: "request_timeout", group: "NET", class: "limit", severity: "error", retryable: true, description: "A request to an external platform timed out.", since: "0.1.0", deprecated: true, messageKey: "error-NET-501" },
  "NET-502": { id: "NET-502", name: "rate_limited", group: "NET", class: "limit", severity: "error", retryable: true, description: "The external platform rate-limited the request.", since: "0.1.0", deprecated: true, messageKey: "error-NET-502" },
  "NET-601": { id: "NET-601", name: "oauth_flow_failed", group: "NET", class: "external", severity: "error", retryable: false, description: "The OAuth device flow did not complete.", since: "0.1.0", deprecated: false, messageKey: "error-NET-601" },
  "AUTH-401": { id: "AUTH-401", name: "permission_denied", group: "AUTH", class: "permission", severity: "error", retryable: false, description: "The caller lacks the permission this action needs.", since: "0.1.0", deprecated: false, messageKey: "error-AUTH-401" },
  "API-101": { id: "API-101", name: "request_invalid", group: "API", class: "invalid_input", severity: "error", retryable: false, description: "The REST request failed validation.", since: "0.1.0", deprecated: false, messageKey: "error-API-101" },
  "API-102": { id: "API-102", name: "bind_address_not_local", group: "API", class: "invalid_input", severity: "error", retryable: false, description: "The server was asked to listen on an address that is not a loopback address.", since: "0.1.0", deprecated: false, messageKey: "error-API-102" },
  "API-201": { id: "API-201", name: "command_not_found", group: "API", class: "not_found", severity: "error", retryable: false, description: "The request names a command, tool or route that does not exist.", since: "0.1.0", deprecated: false, messageKey: "error-API-201" },
  "API-301": { id: "API-301", name: "server_bind_failed", group: "API", class: "conflict", severity: "error", retryable: false, description: "The server could not listen on its address, for example because the port is taken.", since: "0.1.0", deprecated: false, messageKey: "error-API-301" },
  "API-401": { id: "API-401", name: "token_missing_or_invalid", group: "API", class: "permission", severity: "error", retryable: false, description: "The request lacks a valid installation token.", since: "0.1.0", deprecated: false, messageKey: "error-API-401" },
  "API-402": { id: "API-402", name: "host_or_origin_rejected", group: "API", class: "permission", severity: "error", retryable: false, description: "The Host or Origin header of the request is not one of this server.", since: "0.1.0", deprecated: false, messageKey: "error-API-402" },
  "API-403": { id: "API-403", name: "launch_code_invalid", group: "API", class: "permission", severity: "error", retryable: false, description: "The one-time launch code is wrong, already used or expired.", since: "0.1.0", deprecated: false, messageKey: "error-API-403" },
  "API-501": { id: "API-501", name: "request_too_large", group: "API", class: "limit", severity: "error", retryable: false, description: "The request body is larger than the server accepts.", since: "0.1.0", deprecated: false, messageKey: "error-API-501" },
  "API-502": { id: "API-502", name: "server_busy", group: "API", class: "limit", severity: "error", retryable: true, description: "The server already serves as many event streams as it allows.", since: "0.1.0", deprecated: false, messageKey: "error-API-502" },
  "API-503": { id: "API-503", name: "request_timed_out", group: "API", class: "limit", severity: "error", retryable: true, description: "The request took longer than the server waits for it.", since: "0.1.0", deprecated: false, messageKey: "error-API-503" },
  "API-504": { id: "API-504", name: "confirm_window_rate_limited", group: "API", class: "limit", severity: "error", retryable: true, description: "A confirmation window was opened a moment ago; try again after the pause.", since: "0.9.0", deprecated: false, messageKey: "error-API-504" },
  "API-601": { id: "API-601", name: "server_not_reachable", group: "API", class: "external", severity: "error", retryable: true, description: "The command needs a running local server and could not reach it.", since: "0.1.0", deprecated: false, messageKey: "error-API-601" },
  "MCP-101": { id: "MCP-101", name: "tool_arguments_invalid", group: "MCP", class: "invalid_input", severity: "error", retryable: false, description: "MCP tool arguments failed validation.", since: "0.1.0", deprecated: false, messageKey: "error-MCP-101" },
  "MCP-201": { id: "MCP-201", name: "project_not_registered", group: "MCP", class: "not_found", severity: "error", retryable: false, description: "The requested project is not registered.", since: "0.1.0", deprecated: false, messageKey: "error-MCP-201" },
  "MCP-202": { id: "MCP-202", name: "symbol_not_found", group: "MCP", class: "not_found", severity: "error", retryable: false, description: "No symbol with this id or qualified name exists in the newest snapshot, or a short name fits several symbols (params.candidates lists them). params.not_indexed names a file type (css, scss, less) that is not indexed: the symbol is named like such a file, and its classes are no symbols.", since: "0.1.0", deprecated: false, messageKey: "error-MCP-202" },
  "MCP-203": { id: "MCP-203", name: "project_not_scanned", group: "MCP", class: "not_found", severity: "error", retryable: true, description: "The project has no snapshot yet; scan it first.", since: "0.1.0", deprecated: false, messageKey: "error-MCP-203" },
  "MCP-204": { id: "MCP-204", name: "mcp_switched_off", group: "MCP", class: "not_found", severity: "error", retryable: false, description: "MCP is switched off in the settings; no tool runs until it is switched on again.", since: "1.1.0", deprecated: false, messageKey: "error-MCP-204" },
  "MCP-501": { id: "MCP-501", name: "response_limit_exceeded", group: "MCP", class: "limit", severity: "info", retryable: false, description: "The result was truncated to the configured limit: its size, or for usages the requested depth (parameter depth). Where the answer has `next_offset`, the rest is read with it as `offset`.", since: "0.1.0", deprecated: false, messageKey: "error-MCP-501" },
  "CLI-101": { id: "CLI-101", name: "cli_arguments_invalid", group: "CLI", class: "invalid_input", severity: "error", retryable: false, description: "Command-line arguments are invalid.", since: "0.1.0", deprecated: false, messageKey: "error-CLI-101" },
  "CLI-102": { id: "CLI-102", name: "watch_needs_folder", group: "CLI", class: "invalid_input", severity: "error", retryable: false, description: "Watch mode needs a local folder; a Git URL cannot be watched.", since: "0.1.0", deprecated: false, messageKey: "error-CLI-102" },
  "CLI-103": { id: "CLI-103", name: "secret_input_invalid", group: "CLI", class: "invalid_input", severity: "error", retryable: false, description: "No secret could be read from the terminal or standard input, or it was empty.", since: "0.1.0", deprecated: false, messageKey: "error-CLI-103" },
  "I18N-201": { id: "I18N-201", name: "message_key_missing", group: "I18N", class: "not_found", severity: "error", retryable: false, description: "A message key is missing for the active language (falls back to English).", since: "0.1.0", deprecated: false, messageKey: "error-I18N-201" },
  "EXP-201": { id: "EXP-201", name: "export_bundle_missing", group: "EXP", class: "not_found", severity: "error", retryable: false, description: "The built export page of the UI is missing or unusable.", since: "0.1.0", deprecated: false, messageKey: "error-EXP-201" },
  "EXP-501": { id: "EXP-501", name: "export_running", group: "EXP", class: "limit", severity: "error", retryable: true, description: "An export of the same project is already running; try again when it has ended (ADR 0090).", since: "1.0.0", deprecated: false, messageKey: "error-EXP-501" },
  "EXP-502": { id: "EXP-502", name: "export_too_large", group: "EXP", class: "limit", severity: "error", retryable: false, description: "The project has more references than export.max_references allows, so the export page would be too large for a browser (ADR 0090).", since: "1.0.0", deprecated: false, messageKey: "error-EXP-502" },
  "EXP-601": { id: "EXP-601", name: "export_write_failed", group: "EXP", class: "external", severity: "error", retryable: false, description: "The export file could not be written.", since: "0.1.0", deprecated: false, messageKey: "error-EXP-601" },
  "ANN-101": { id: "ANN-101", name: "annotation_target_not_found", group: "ANN", class: "invalid_input", severity: "error", retryable: false, description: "The symbol an annotation is meant for is not in the newest snapshot of the project.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-101" },
  "ANN-102": { id: "ANN-102", name: "annotation_text_too_long", group: "ANN", class: "invalid_input", severity: "error", retryable: false, description: "The text or the title of an annotation is longer than the configured limit.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-102" },
  "ANN-103": { id: "ANN-103", name: "annotation_invalid", group: "ANN", class: "invalid_input", severity: "error", retryable: false, description: "The fields of an annotation do not fit its kind (for example a due date on a note), or a required text or title is missing or empty.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-103" },
  "ANN-104": { id: "ANN-104", name: "annotation_assignee_too_long", group: "ANN", class: "invalid_input", severity: "error", retryable: false, description: "The assignee of a task is longer than the configured limit.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-104" },
  "ANN-105": { id: "ANN-105", name: "annotation_target_too_long", group: "ANN", class: "invalid_input", severity: "error", retryable: false, description: "The qualified name or a parameter type of the symbol of an annotation is longer than the configured limit, or the symbol has more parameter types than allowed.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-105" },
  "ANN-201": { id: "ANN-201", name: "annotation_not_found", group: "ANN", class: "not_found", severity: "error", retryable: false, description: "No annotation with this id exists.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-201" },
  "ANN-202": { id: "ANN-202", name: "alert_not_found", group: "ANN", class: "not_found", severity: "error", retryable: false, description: "No alert with this id exists.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-202" },
  "ANN-301": { id: "ANN-301", name: "critical_already_marked", group: "ANN", class: "conflict", severity: "error", retryable: false, description: "The symbol already has a critical mark; a symbol has at most one.", since: "0.1.0", deprecated: false, messageKey: "error-ANN-301" },
  "CMP-101": { id: "CMP-101", name: "comparison_order_invalid", group: "CMP", class: "invalid_input", severity: "error", retryable: false, description: "The base of a comparison is not an older snapshot than its target; the base is the older snapshot, the target the newer one (ADR 0097).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-101" },
  "CMP-201": { id: "CMP-201", name: "snapshot_not_found", group: "CMP", class: "not_found", severity: "error", retryable: false, description: "A snapshot of the comparison does not exist or retention has removed it; only the retained snapshots of the project can be compared, and a project with one snapshot has nothing to compare (ADR 0097).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-201" },
  "CMP-301": { id: "CMP-301", name: "naming_rules_differ", group: "CMP", class: "conflict", severity: "error", retryable: true, description: "The two snapshots were scanned with different naming rules, so their symbols cannot be matched by name; a full scan of the project writes a snapshot with the current rules and the comparison can be repeated (ADR 0097).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-301" },
  "CMP-401": { id: "CMP-401", name: "symbol_compared_with_itself", group: "CMP", class: "permission", severity: "error", retryable: false, description: "Both sides of the comparison of two symbols name the same symbol or the same lines; choose a second one (ADR 0154).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-401" },
  "CMP-402": { id: "CMP-402", name: "no_code_to_compare", group: "CMP", class: "permission", severity: "error", retryable: false, description: "A side of the comparison of two symbols has no code that can be shown: the project is a Git source and not a folder on this machine, or the lines do not exist (ADR 0154).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-402" },
  "CMP-403": { id: "CMP-403", name: "base_not_found", group: "CMP", class: "permission", severity: "error", retryable: false, description: "No retained scan of the project has the tag, branch, commit or release that was chosen as the base of the change; scan that state first or choose a snapshot (ADR 0263, ADR 0290).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-403" },
  "CMP-404": { id: "CMP-404", name: "base_ambiguous", group: "CMP", class: "permission", severity: "error", retryable: false, description: "The start of a commit hash that was chosen as the base fits several commits of the scans; give more characters of the hash (ADR 0263).", since: "1.1.0", deprecated: false, messageKey: "error-CMP-404" },
  "CMP-405": { id: "CMP-405", name: "base_work_failed", group: "CMP", class: "permission", severity: "error", retryable: false, description: "The tree of the commit chosen as the base cannot be written into the work folder of a base scan: it is over a limit (files, bytes, depth or time), the free disk space is too small, the work folder cannot be made, or the clone has no history for the commit (ADR 0305).", since: "2.0.0", deprecated: false, messageKey: "error-CMP-405" },
  "CMP-406": { id: "CMP-406", name: "base_scan_rate_limited", group: "CMP", class: "permission", severity: "error", retryable: true, description: "The project has started as many base scans in the last hour as compare.base_scan_per_hour allows; wait, or choose a base that was scanned already (ADR 0305).", since: "2.0.0", deprecated: false, messageKey: "error-CMP-406" },
  "CMP-407": { id: "CMP-407", name: "base_fetch_over_limit", group: "CMP", class: "permission", severity: "error", retryable: false, description: "Fetching the missing commit of a base took longer or loaded more data than compare.base_fetch_seconds and compare.base_fetch_max_bytes allow (ADR 0305).", since: "2.0.0", deprecated: false, messageKey: "error-CMP-407" },
  "UI-201": { id: "UI-201", name: "api_unreachable", group: "UI", class: "not_found", severity: "error", retryable: false, description: "The UI cannot reach the local server.", since: "0.1.0", deprecated: false, messageKey: "error-UI-201" },
  "UI-901": { id: "UI-901", name: "unexpected_ui_error", group: "UI", class: "internal", severity: "error", retryable: false, description: "An uncaught exception was converted at a feature boundary (bug).", since: "0.1.0", deprecated: false, messageKey: "error-UI-901" },
  "CHK-101": { id: "CHK-101", name: "literal_found", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A literal outside the allowed exceptions was found.", since: "0.1.0", deprecated: false, messageKey: "error-CHK-101" },
  "CHK-102": { id: "CHK-102", name: "duplicate_block", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A code block duplicates existing code.", since: "0.1.0", deprecated: false, messageKey: "error-CHK-102" },
  "CHK-103": { id: "CHK-103", name: "layer_violation", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A dependency points against the allowed direction.", since: "0.1.0", deprecated: false, messageKey: "error-CHK-103" },
  "CHK-104": { id: "CHK-104", name: "function_too_long", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A function exceeds the configured length.", since: "0.1.0", deprecated: false, messageKey: "error-CHK-104" },
  "CHK-105": { id: "CHK-105", name: "complexity_too_high", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A function exceeds the configured cognitive complexity.", since: "0.1.0", deprecated: false, messageKey: "error-CHK-105" },
  "CHK-106": { id: "CHK-106", name: "too_many_parameters", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "A function has more parameters than the configured maximum.", since: "0.9.0", deprecated: false, messageKey: "error-CHK-106" },
  "CHK-107": { id: "CHK-107", name: "rule_violation", group: "CHK", class: "invalid_input", severity: "error", retryable: false, description: "Code breaks an architecture rule of the project.", since: "1.1.0", deprecated: false, messageKey: "error-CHK-107" },
  "JOB-101": { id: "JOB-101", name: "job_not_cancellable", group: "JOB", class: "invalid_input", severity: "error", retryable: false, description: "There is no such job, it has ended already or its program cannot be stopped from here.", since: "1.1.0", deprecated: false, messageKey: "error-JOB-101" },
  "JOB-102": { id: "JOB-102", name: "job_cancelled", group: "JOB", class: "invalid_input", severity: "info", retryable: true, description: "A statistics query, an export or a look into a folder for sub projects was cancelled; nothing was returned (ADR 0123).", since: "1.1.0", deprecated: false, messageKey: "error-JOB-102" },
  "INS-101": { id: "INS-101", name: "instruction_scope_unknown", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "The scope of an instruction is unknown: its kind is not project, folder, module or symbol, or its name does not fit the kind.", since: "1.1.0", deprecated: false, messageKey: "error-INS-101" },
  "INS-102": { id: "INS-102", name: "instruction_text_too_large", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "The title, the text or the reason of an instruction is longer than the limit.", since: "1.1.0", deprecated: false, messageKey: "error-INS-102" },
  "INS-103": { id: "INS-103", name: "instruction_invalid", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "The title or the text of an instruction is empty, or a field does not fit the document.", since: "1.1.0", deprecated: false, messageKey: "error-INS-103" },
  "INS-104": { id: "INS-104", name: "instruction_path_not_allowed", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "A file of an import or an export is not allowed: it is outside the project folder, a link, not a regular text file, not one of the names that may be written, the project has no folder on this machine, or the file could not be read or written.", since: "1.1.0", deprecated: false, messageKey: "error-INS-104" },
  "INS-105": { id: "INS-105", name: "instruction_export_empty", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "The export holds no approved instruction for all agents, so no file is written; an existing file is kept.", since: "1.1.0", deprecated: false, messageKey: "error-INS-105" },
  "INS-106": { id: "INS-106", name: "instruction_no_main_project", group: "INS", class: "invalid_input", severity: "error", retryable: false, description: "An instruction for all sub projects was written from a project that has no main project, or in a form that cannot be inherited (not for all agents, or not for the whole project).", since: "1.1.0", deprecated: false, messageKey: "error-INS-106" },
  "INS-201": { id: "INS-201", name: "instruction_not_found", group: "INS", class: "not_found", severity: "error", retryable: false, description: "No instruction with this id exists, or the caller may not see it.", since: "1.1.0", deprecated: false, messageKey: "error-INS-201" },
  "INS-301": { id: "INS-301", name: "instruction_conflict", group: "INS", class: "conflict", severity: "error", retryable: false, description: "The revision does not match: the text was changed since it was read, or since the proposal was reviewed. Nothing was saved.", since: "1.1.0", deprecated: false, messageKey: "error-INS-301" },
  "INS-401": { id: "INS-401", name: "instruction_not_allowed", group: "INS", class: "permission", severity: "error", retryable: false, description: "Agents may not write instructions: the setting instructions.agent_write is off.", since: "1.1.0", deprecated: false, messageKey: "error-INS-401" },
  "INS-501": { id: "INS-501", name: "instruction_too_many", group: "INS", class: "limit", severity: "error", retryable: false, description: "The project holds the most instructions or open proposals that are allowed.", since: "1.1.0", deprecated: false, messageKey: "error-INS-501" },
  "INS-502": { id: "INS-502", name: "instruction_too_many_writes", group: "INS", class: "limit", severity: "error", retryable: true, description: "Too many instruction writes in the last minute; try again later.", since: "1.1.0", deprecated: false, messageKey: "error-INS-502" },
  "XPL-201": { id: "XPL-201", name: "symbol_has_no_body", group: "XPL", class: "not_found", severity: "error", retryable: false, description: "The symbol has no code of a kind that this view explains: the flow diagram, the sequence and the pseudocode need a function, method or constructor (ADR 0158, ADR 0228).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-201" },
  "XPL-203": { id: "XPL-203", name: "source_not_on_machine", group: "XPL", class: "not_found", severity: "error", retryable: false, description: "The project is a Git source that has no clone on this machine yet, so its code cannot be read to explain it (ADR 0158, ADR 0255).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-203" },
  "XPL-202": { id: "XPL-202", name: "language_not_covered", group: "XPL", class: "not_found", severity: "error", retryable: false, description: "The language pack of the symbol has no flow.scm, or the code cannot be read into a flow, so the flow diagram is not offered for it (ADR 0158).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-202" },
  "XPL-501": { id: "XPL-501", name: "file_too_long_to_explain", group: "XPL", class: "limit", severity: "error", retryable: false, description: "The file of the symbol has more lines than the explanation reads, so its flow diagram is not offered (ADR 0158).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-501" },
  "XPL-204": { id: "XPL-204", name: "review_not_in_memory", group: "XPL", class: "not_found", severity: "error", retryable: false, description: "The result of this AI code review is not in memory any more: the program was restarted since, or the result was dropped because newer ones took its place. Reviews are never stored on disk (ADR 0257).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-204" },
  "XPL-301": { id: "XPL-301", name: "file_changed_since_scan", group: "XPL", class: "conflict", severity: "error", retryable: true, description: "The file of the symbol changed since the newest scan and its lines no longer fit the symbol, so no flow diagram can be drawn; a new scan makes the symbol match the file again (ADR 0158).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-301" },
  "XPL-401": { id: "XPL-401", name: "ai_explanation_switched_off", group: "XPL", class: "permission", severity: "error", retryable: false, description: "The AI explanation is switched off in the settings, so no source text is sent (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-401" },
  "XPL-403": { id: "XPL-403", name: "code_holds_a_secret", group: "XPL", class: "permission", severity: "error", retryable: false, description: "The source text of the symbol looks like it holds a secret (a key, a token, a password), so it is never sent to an AI provider (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-403" },
  "XPL-402": { id: "XPL-402", name: "ai_provider_not_set_up", group: "XPL", class: "permission", severity: "error", retryable: false, description: "The AI explanation is on, but no provider is chosen, or the provider needs an API key that is not stored yet (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-402" },
  "XPL-404": { id: "XPL-404", name: "ai_preview_not_confirmed", group: "XPL", class: "permission", severity: "error", retryable: false, description: "The text was asked to be sent without the preview that names it, or the text changed since the preview, so nothing was sent (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-404" },
  "XPL-502": { id: "XPL-502", name: "symbol_too_long_to_send", group: "XPL", class: "limit", severity: "error", retryable: false, description: "The source text of the symbol is longer than explain.ai.max_chars, so it is refused and not cut (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-502" },
  "XPL-503": { id: "XPL-503", name: "review_too_long_to_send", group: "XPL", class: "limit", severity: "error", retryable: false, description: "The text of the AI code review is longer than explain.ai.review_max_chars, so it is refused and not cut; deselect files to make it smaller (ADR 0257).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-503" },
  "XPL-601": { id: "XPL-601", name: "ai_provider_unreachable", group: "XPL", class: "external", severity: "error", retryable: true, description: "The AI provider did not answer: the connection failed or timed out (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-601" },
  "XPL-602": { id: "XPL-602", name: "ai_provider_refused", group: "XPL", class: "external", severity: "error", retryable: false, description: "The AI provider refused the request or answered with something that is not an explanation, for example a wrong API key or an unknown model (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-602" },
  "XPL-603": { id: "XPL-603", name: "ai_answer_cut_off", group: "XPL", class: "external", severity: "error", retryable: false, description: "The model used up explain.ai.max_output_tokens before it wrote an answer, as a reasoning model does with its thoughts. Raise the limit (ADR 0187).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-603" },
  "XPL-604": { id: "XPL-604", name: "ai_too_many_requests", group: "XPL", class: "external", severity: "error", retryable: true, description: "More requests to the AI provider run at the same time than the program allows; a new one is not started (ADR 0199).", since: "1.1.0", deprecated: false, messageKey: "error-XPL-604" },
  "EDT-101": { id: "EDT-101", name: "editor_path_invalid", group: "EDT", class: "invalid_input", severity: "error", retryable: false, description: "The path of an editor call is not a plain relative path: it is empty, absolute, names a drive, has a .. or empty part, a backslash or a control character, or is too long. Nothing was read (ADR 0261, S-05).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-101" },
  "EDT-201": { id: "EDT-201", name: "editor_pairing_paused", group: "EDT", class: "not_found", severity: "error", retryable: true, description: "Too many wrong pairing codes were sent, so pairing is paused for a while; the answer says in Retry-After how long. Start a new pairing in the app after the pause (ADR 0261).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-201" },
  "EDT-202": { id: "EDT-202", name: "editor_not_found", group: "EDT", class: "not_found", severity: "error", retryable: false, description: "No connected editor has this id, or its key was disconnected already (ADR 0261).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-202" },
  "EDT-203": { id: "EDT-203", name: "editor_file_not_found", group: "EDT", class: "not_found", severity: "error", retryable: false, description: "The newest scan of the project holds no file with this path: it was not scanned (left out, new since the scan) or lies outside the sub path of the sub project (ADR 0261).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-203" },
  "EDT-401": { id: "EDT-401", name: "editor_pairing_code_invalid", group: "EDT", class: "permission", severity: "error", retryable: false, description: "The pairing code is wrong, used, expired or voided; the answer does not say which. Start a new pairing in the app (ADR 0261).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-401" },
  "EDT-501": { id: "EDT-501", name: "too_many_editor_keys", group: "EDT", class: "limit", severity: "error", retryable: false, description: "16 editors are connected already, which is the most. Disconnect one in the settings, then pair again (ADR 0261).", since: "1.1.0", deprecated: false, messageKey: "error-EDT-501" },
  "RVW-101": { id: "RVW-101", name: "review_scope_invalid", group: "RVW", class: "invalid_input", severity: "error", retryable: false, description: "A review needs a base snapshot and at least one target snapshot that is newer than the base (ADR 0291). Nothing is changed.", since: "2.0.0", deprecated: false, messageKey: "error-RVW-101" },
  "RVW-201": { id: "RVW-201", name: "review_not_found", group: "RVW", class: "not_found", severity: "error", retryable: false, description: "No review with this id exists in the project (ADR 0291).", since: "2.0.0", deprecated: false, messageKey: "error-RVW-201" },
  "RVW-202": { id: "RVW-202", name: "review_item_not_found", group: "RVW", class: "not_found", severity: "error", retryable: false, description: "The review has no item for this symbol or file (ADR 0291).", since: "2.0.0", deprecated: false, messageKey: "error-RVW-202" },
  "RVW-301": { id: "RVW-301", name: "review_name_taken", group: "RVW", class: "conflict", severity: "error", retryable: false, description: "Another review of the project already has this name. Review names are unique within a project (ADR 0291). Nothing is changed.", since: "2.0.0", deprecated: false, messageKey: "error-RVW-301" },
  "WRK-201": { id: "WRK-201", name: "work_not_found", group: "WRK", class: "not_found", severity: "error", retryable: false, description: "No piece of work with this id exists in the project (ADR 0315).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-201" },
  "WRK-301": { id: "WRK-301", name: "work_fetch_over_limit", group: "WRK", class: "conflict", severity: "error", retryable: false, description: "The fetch of the tip of a followed branch ran into a limit (seconds, bytes or number of refs) and was stopped. Nothing of it is kept (ADR 0315).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-301" },
  "WRK-302": { id: "WRK-302", name: "work_branch_not_on_remote", group: "WRK", class: "conflict", severity: "error", retryable: false, description: "The remote has no branch of this name any more, or the name cannot be fetched (ADR 0315).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-302" },
  "WRK-101": { id: "WRK-101", name: "work_plan_invalid", group: "WRK", class: "invalid_input", severity: "error", retryable: false, description: "The plan of an agent is empty or longer than work.plan_chars, or the branch name it gave is empty or longer than 200 characters. Nothing is stored (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-101" },
  "WRK-202": { id: "WRK-202", name: "work_for_branch_not_found", group: "WRK", class: "not_found", severity: "error", retryable: false, description: "The project has no followed work for this branch, or no branch was given and the project does not have exactly one followed work in the phase plan (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-202" },
  "WRK-203": { id: "WRK-203", name: "work_plan_not_found", group: "WRK", class: "not_found", severity: "error", retryable: false, description: "The work has no plan yet, so there is nothing to decide on (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-203" },
  "WRK-303": { id: "WRK-303", name: "work_plan_changed", group: "WRK", class: "conflict", severity: "error", retryable: false, description: "The plan changed after the person was shown it: the decision was made for another version and is refused. Read the plan again and decide anew (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-303" },
  "WRK-401": { id: "WRK-401", name: "work_not_followed", group: "WRK", class: "permission", severity: "error", retryable: false, description: "The project does not follow its branches (ADR 0316), so an agent may not hand in a plan. A person switches following on in the area Work in progress (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-401" },
  "WRK-505": { id: "WRK-505", name: "work_plan_writes_over_limit", group: "WRK", class: "limit", severity: "error", retryable: false, description: "An agent handed in more plans for one work in the last hour than work.plan_writes_per_hour allows. Nothing is stored (ADR 0317).", since: "2.0.0", deprecated: false, messageKey: "error-WRK-505" },
  "XPL-302": { id: "XPL-302", name: "agent_explanation_stale", group: "XPL", class: "conflict", severity: "error", retryable: false, description: "The text of an agent was written for another state of the symbol than the one of the newest scan (its content hash differs), so it is not stored. Scan again, read the list again and write for the new state (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-302" },
  "XPL-101": { id: "XPL-101", name: "agent_explanation_text_not_allowed", group: "XPL", class: "invalid_input", severity: "error", retryable: false, description: "The text, the change note or the revision of an agent is empty, longer than allowed, or holds a control or invisible character, or a write call carries more entries than allowed (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-101" },
  "XPL-504": { id: "XPL-504", name: "too_many_agent_explanations", group: "XPL", class: "limit", severity: "error", retryable: false, description: "The project holds the most explanations of agents that it may keep; a new one is not stored (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-504" },
  "XPL-205": { id: "XPL-205", name: "symbol_cannot_be_explained", group: "XPL", class: "not_found", severity: "error", retryable: false, description: "The symbol is not in the newest snapshot or is of a kind that no explanation is kept for (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-205" },
  "XPL-405": { id: "XPL-405", name: "agent_explanations_not_allowed", group: "XPL", class: "permission", severity: "error", retryable: false, description: "The project does not let agents write explanations: the setting is off (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-405" },
  "XPL-505": { id: "XPL-505", name: "too_many_agent_explanation_writes", group: "XPL", class: "limit", severity: "error", retryable: true, description: "Too many calls that write explanations in the last minute; try again later (ADR 0292).", since: "2.0.0", deprecated: false, messageKey: "error-XPL-505" },
  "TRC-101": { id: "TRC-101", name: "stack_trace_language_unknown", group: "TRC", class: "invalid_input", severity: "error", retryable: false, description: "The pasted text reads as no stack trace of a language CodeSkimr knows (ADR 0311). Nothing is stored; name the language to read it as that language.", since: "2.0.0", deprecated: false, messageKey: "error-TRC-101" },
  "TRC-102": { id: "TRC-102", name: "stack_trace_without_frames", group: "TRC", class: "invalid_input", severity: "error", retryable: false, description: "The pasted text holds no frame in the language that was named (ADR 0311). Nothing is stored.", since: "2.0.0", deprecated: false, messageKey: "error-TRC-102" },
  "TRC-103": { id: "TRC-103", name: "stack_trace_input_unreadable", group: "TRC", class: "invalid_input", severity: "error", retryable: false, description: "The file or the standard input that should hold the stack trace could not be read (ADR 0311).", since: "2.0.0", deprecated: false, messageKey: "error-TRC-103" },
  "TRC-501": { id: "TRC-501", name: "stack_trace_budget_exceeded", group: "TRC", class: "limit", severity: "error", retryable: true, description: "Mapping the frames of a stack trace to the code took longer than the time budget of a request (ADR 0311); the request ended without a partial answer. Try fewer frames.", since: "2.0.0", deprecated: false, messageKey: "error-TRC-501" },
};
