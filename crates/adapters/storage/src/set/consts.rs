//! Names and statements of the set of project files (ADR 0095).

/// The shared database of the versions before ADR 0095; it is no longer opened.
pub const OLD_DATABASE_FILE: &str = "codeskimr.db";
/// The folder below the catalog's folder that holds one file per project.
pub const PROJECTS_FOLDER: &str = "projects";
/// The extension of a project file.
pub const PROJECT_FILE_EXTENSION: &str = "db";
/// Suffixes of the files `SQLite` keeps next to a database in write-ahead mode.
pub const SIDE_FILE_SUFFIXES: [&str; 2] = ["-wal", "-shm"];
/// The program's identity of a catalog and its project files, written to both so that a file of
/// another installation is never taken for an orphan (`PRAGMA application_id`).
pub const APPLICATION_ID: i64 = 0x434B_534D;
/// Pragma that holds [`APPLICATION_ID`].
pub const PRAGMA_APPLICATION_ID: &str = "application_id";

/// Most project files that stay open; the least recently used is closed first.
/// Fixed limit (ADR 0221): bounds the open file handles.
pub const OPEN_FILES_MAX: usize = 32;
/// How long a removal waits for the calls that still use the file, and how long it retries to
/// delete a file that the system still holds, in milliseconds.
/// Fixed time (ADR 0221): a file that the system holds is given up.
pub const REMOVAL_WAIT_MS: u64 = 30_000;
/// The pause between two tries of the removal, in milliseconds.
/// Fixed time (ADR 0221): pause between two tries.
pub const REMOVAL_PAUSE_MS: u64 = 50;

/// The reason of a removal that gave up because a call still uses the file.
pub const REMOVAL_STILL_USED: &str = "the project file is still in use";

/// Log event: a project file without a catalog row was found and left alone.
pub const LOG_FILE_LEFT_ALONE: &str = "project_file_left_alone";
/// Log event: a project file without a catalog row was deleted.
pub const LOG_ORPHAN_DELETED: &str = "project_file_orphan_deleted";
/// Log event: the database of an older version is no longer used.
pub const LOG_OLD_DATABASE_IGNORED: &str = "old_database_ignored";
/// Log event: a project file could not be opened and was left out of a sweep over all projects.
pub const LOG_PROJECT_SKIPPED: &str = "project_file_skipped";
/// Log event: a project file could not be opened and is listed as unreadable.
pub const LOG_PROJECT_UNREADABLE: &str = "project_file_unreadable";
/// Log event: a removal that was interrupted is finished.
pub const LOG_REMOVAL_FINISHED: &str = "project_removal_finished";

/// Between the time and the process in the name of an installation.
pub const INSTALLATION_SEPARATOR: char = '-';

/// Creates the catalog: the projects and the identity of the installation.
pub const REGISTRY_SCHEMA: &str = "\
    CREATE TABLE IF NOT EXISTS projects ( \
        number INTEGER PRIMARY KEY AUTOINCREMENT, \
        kind TEXT NOT NULL, location TEXT NOT NULL, branch TEXT NOT NULL, \
        removing INTEGER NOT NULL DEFAULT 0, \
        parent INTEGER, sub_path TEXT NOT NULL DEFAULT '', \
        UNIQUE (kind, location, branch)) STRICT; \
    CREATE TABLE IF NOT EXISTS installation (id TEXT NOT NULL) STRICT; \
    CREATE TABLE IF NOT EXISTS jobs ( \
        id INTEGER PRIMARY KEY AUTOINCREMENT, \
        kind TEXT NOT NULL, project INTEGER NOT NULL, origin TEXT NOT NULL, mode TEXT NOT NULL, \
        owner TEXT NOT NULL, status TEXT NOT NULL, stage TEXT, \
        done INTEGER NOT NULL DEFAULT 0, total INTEGER NOT NULL DEFAULT 0, \
        stage_elapsed_ms INTEGER NOT NULL DEFAULT 0, \
        started INTEGER NOT NULL, updated INTEGER NOT NULL, ended INTEGER, \
        code TEXT, snapshot INTEGER, \
        cancel_requested INTEGER NOT NULL DEFAULT 0) STRICT; \
    CREATE TABLE IF NOT EXISTS mcp_calls ( \
        id INTEGER PRIMARY KEY AUTOINCREMENT, \
        at INTEGER NOT NULL, client TEXT NOT NULL, transport TEXT NOT NULL, tool TEXT NOT NULL, \
        project INTEGER, symbol TEXT, params TEXT, \
        duration_ms INTEGER NOT NULL, response_bytes INTEGER NOT NULL, \
        result_count INTEGER, snapshot INTEGER, code TEXT, \
        bytes INTEGER NOT NULL, \
        preliminary INTEGER NOT NULL DEFAULT 0, stale INTEGER NOT NULL DEFAULT 0, \
        response TEXT, response_cut INTEGER NOT NULL DEFAULT 0, reason TEXT) STRICT; \
    CREATE TABLE IF NOT EXISTS mcp_state (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT; \
    CREATE TABLE IF NOT EXISTS instruction_state ( \
        project INTEGER NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, \
        PRIMARY KEY (project, key)) WITHOUT ROWID; \
    CREATE TABLE IF NOT EXISTS editor_keys ( \
        id INTEGER PRIMARY KEY AUTOINCREMENT, \
        digest BLOB NOT NULL UNIQUE CHECK (length(digest) = 32), \
        name TEXT NOT NULL, \
        kind TEXT NOT NULL CHECK (kind IN ('vscode', 'visualstudio')), \
        host TEXT NOT NULL, \
        created INTEGER NOT NULL, \
        last_used INTEGER, \
        revoked INTEGER) STRICT; \
    CREATE TABLE IF NOT EXISTS editor_pairing ( \
        id INTEGER PRIMARY KEY CHECK (id = 1), \
        wrong_tries INTEGER NOT NULL, \
        window_start INTEGER NOT NULL, \
        paused_until INTEGER NOT NULL) STRICT;";
/// The installation id, if one was written.
pub const INSTALLATION_ID: &str = "SELECT id FROM installation LIMIT 1";
/// Writes the installation id.
pub const INSTALLATION_INSERT: &str = "INSERT INTO installation (id) VALUES (?1)";
/// Registers a project: kind, location, branch.
pub const PROJECT_INSERT: &str =
    "INSERT INTO projects (kind, location, branch) VALUES (?1, ?2, ?3)";
/// Registers a project under a given number: number, kind, location, branch.
pub const PROJECT_INSERT_AS: &str =
    "INSERT INTO projects (number, kind, location, branch) VALUES (?1, ?2, ?3, ?4)";
/// The project of a source: kind, location, branch; its number and whether it is being removed.
pub const PROJECT_BY_SOURCE: &str =
    "SELECT number, removing FROM projects WHERE kind = ?1 AND location = ?2 AND branch = ?3";
/// The number of projects that use a Git clone and are not being removed: kind, address, branch.
/// A sub project stores its sub path behind the address, after a control character.
pub const PROJECT_COUNT_CLONE_USERS: &str = "SELECT COUNT(*) FROM projects WHERE kind = ?1 \
    AND branch = ?3 AND removing = 0 \
    AND (location = ?2 OR substr(location, 1, length(?2) + 1) = ?2 || char(31))";
/// Every registered project with its removal mark, in the order of registration.
pub const PROJECT_NUMBERS: &str = "SELECT number, removing FROM projects ORDER BY number";
/// The source of a project: its number.
pub const PROJECT_SOURCE: &str = "SELECT kind, location, branch FROM projects WHERE number = ?1";
/// The removal mark of a project: its number.
pub const PROJECT_REMOVING: &str = "SELECT removing FROM projects WHERE number = ?1";
/// Marks a project as being removed: its number.
pub const PROJECT_MARK_REMOVING: &str = "UPDATE projects SET removing = 1 WHERE number = ?1";
/// Gives a project another source: kind, location, branch, number.
pub const PROJECT_SET_SOURCE: &str =
    "UPDATE projects SET kind = ?1, location = ?2, branch = ?3 WHERE number = ?4";
/// Removes the row of a project: its number.
pub const PROJECT_DELETE: &str = "DELETE FROM projects WHERE number = ?1";
/// The highest project number ever handed out, kept by `AUTOINCREMENT` and not by the rows.
pub const HIGHEST_NUMBER_EVER: &str = "SELECT seq FROM sqlite_sequence WHERE name = 'projects'";
/// A quick check that the catalog is intact.
pub const QUICK_CHECK: &str = "PRAGMA quick_check";
/// The answer of a check that found nothing.
pub const CHECK_OK: &str = "ok";

/// Marks a project file with the installation and the project it belongs to.
pub const FILE_IDENTITY_SCHEMA: &str = "\
    CREATE TABLE IF NOT EXISTS identity (installation TEXT NOT NULL, project INTEGER NOT NULL) STRICT;";
/// Whether the table of the identity exists in a project file.
pub const FILE_IDENTITY_TABLE_EXISTS: &str =
    "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'identity'";
/// The identity of a project file.
pub const FILE_IDENTITY: &str = "SELECT installation, project FROM identity LIMIT 1";
/// Writes the identity of a project file: installation, project.
pub const FILE_IDENTITY_INSERT: &str =
    "INSERT INTO identity (installation, project) VALUES (?1, ?2)";
/// Starts the counters of the annotations and alerts of a project at its number (ADR 0095), so
/// that their ids name the project: name, first value.
pub const SEQUENCE_SEED: &str = "INSERT INTO sqlite_sequence (name, seq) VALUES (?1, ?2)";
/// The tables whose ids count from the project number.
pub const SEEDED_TABLES: [&str; 2] = ["annotation", "alert"];

/// Whether the table `jobs` has the column `cancel_requested`, which catalogs of the first
/// version of the register lack: the name of the column.
pub const JOB_HAS_CANCEL_COLUMN: &str =
    "SELECT EXISTS(SELECT 1 FROM pragma_table_info('jobs') WHERE name = ?1)";
/// The column that a catalog of the first version of the register lacks.
pub const JOB_CANCEL_COLUMN: &str = "cancel_requested";
/// Adds the column `cancel_requested` to an older table `jobs`.
pub const JOB_ADD_CANCEL_COLUMN: &str =
    "ALTER TABLE jobs ADD COLUMN cancel_requested INTEGER NOT NULL DEFAULT 0";
/// Whether a table has a column: table, column.
pub const TABLE_HAS_COLUMN: &str =
    "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)";
/// The table of the MCP call log, which older catalogs hold without the flags of the answer.
pub const MCP_CALLS_TABLE: &str = "mcp_calls";
/// The column of the flag `preliminary` of a call (ADR 0239).
pub const MCP_COLUMN_PRELIMINARY: &str = "preliminary";
/// The column of the flag `stale` of a call (ADR 0239).
pub const MCP_COLUMN_STALE: &str = "stale";
/// Adds the flag `preliminary` to an older table `mcp_calls`; earlier calls count as not flagged.
pub const MCP_ADD_PRELIMINARY: &str =
    "ALTER TABLE mcp_calls ADD COLUMN preliminary INTEGER NOT NULL DEFAULT 0";
/// Adds the flag `stale` to an older table `mcp_calls`; earlier calls count as not flagged.
pub const MCP_ADD_STALE: &str = "ALTER TABLE mcp_calls ADD COLUMN stale INTEGER NOT NULL DEFAULT 0";
/// The column of the stored answer of a call (ADR 0273).
pub const MCP_COLUMN_RESPONSE: &str = "response";
/// The column of the flag that the stored answer was cut (ADR 0273).
pub const MCP_COLUMN_RESPONSE_CUT: &str = "response_cut";
/// The column with the reason of a failed call.
pub const MCP_COLUMN_REASON: &str = "reason";
/// Adds the reason to an older table `mcp_calls`; earlier calls have none (#2249).
pub const MCP_ADD_REASON: &str = "ALTER TABLE mcp_calls ADD COLUMN reason TEXT";
/// Adds the answer to an older table `mcp_calls`; earlier calls have none.
pub const MCP_ADD_RESPONSE: &str = "ALTER TABLE mcp_calls ADD COLUMN response TEXT";
/// Adds the flag of a cut answer to an older table `mcp_calls`.
pub const MCP_ADD_RESPONSE_CUT: &str =
    "ALTER TABLE mcp_calls ADD COLUMN response_cut INTEGER NOT NULL DEFAULT 0";
/// The stored answer of one call: id.
pub const MCP_ANSWER: &str =
    "SELECT response, response_cut FROM mcp_calls WHERE id = ?1 AND response IS NOT NULL";
/// Asks an open row of a program to stop: id, status running, origins that cannot be stopped,
/// status waiting.
pub const JOB_REQUEST_CANCEL: &str = "UPDATE jobs SET cancel_requested = 1 \
    WHERE id = ?1 AND status IN (?2, ?4) AND origin <> ?3";
/// Whether a row was asked to stop: id.
pub const JOB_CANCEL_REQUESTED: &str = "SELECT cancel_requested FROM jobs WHERE id = ?1";
/// A new running row: kind, project, origin, mode, owner, status, now.
pub const JOB_INSERT: &str = "INSERT INTO jobs (kind, project, origin, mode, owner, status, started, updated) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)";
/// Progress and heartbeat of a row that runs, waits or was taken for lost; the first progress of
/// a waiting row makes it a running one: id, stage, done, total, elapsed, now, status running,
/// status lost, status waiting.
pub const JOB_BEAT: &str = "UPDATE jobs SET stage = ?2, done = ?3, total = ?4, stage_elapsed_ms = ?5, \
    updated = ?6, status = ?7, ended = NULL WHERE id = ?1 AND status IN (?7, ?8, ?9)";
/// The heartbeat of a row that waits for its turn, without progress: id, now, status waiting.
pub const JOB_WAIT_BEAT: &str = "UPDATE jobs SET updated = ?2 WHERE id = ?1 AND status = ?3";
/// The end of a row: id, status, code, snapshot, now.
pub const JOB_END: &str =
    "UPDATE jobs SET status = ?2, code = ?3, snapshot = ?4, ended = ?5, updated = ?5 WHERE id = ?1";
/// Running and waiting rows that were not updated since `now - stale` are lost: now, stale, lost,
/// running, waiting. A lost row ends with its last heartbeat, not with the moment somebody
/// notices: a scan whose program was killed did not run on until then.
pub const JOB_MARK_LOST: &str =
    "UPDATE jobs SET status = ?3, ended = updated WHERE status IN (?4, ?5) AND updated < ?1 - ?2";
/// Whether a running or waiting row is stale: now, stale, running, waiting. Read first, so that
/// a register at rest is only read (blueprint 16.1).
pub const JOB_ANY_STALE: &str =
    "SELECT EXISTS(SELECT 1 FROM jobs WHERE status IN (?3, ?4) AND updated < ?1 - ?2)";
/// Closed rows that ended before `now - keep` go: now, keep, running, waiting.
pub const JOB_PRUNE_AGE: &str = "DELETE FROM jobs WHERE status NOT IN (?3, ?4) AND ended < ?1 - ?2";
/// Closed rows beyond the newest `keep` go: keep, running, waiting.
pub const JOB_PRUNE_COUNT: &str = "DELETE FROM jobs WHERE status NOT IN (?2, ?3) AND id NOT IN \
    (SELECT id FROM jobs WHERE status NOT IN (?2, ?3) ORDER BY id DESC LIMIT ?1)";
/// Every row that is running, waiting or ended within `keep`, newest first: now, keep, running,
/// waiting. Reading never deletes (blueprint 16.1), so a row past its age stays out of the list
/// until a start forgets it.
pub const JOB_LIST: &str = "SELECT id, project, origin, mode, owner, status, stage, done, total, \
    stage_elapsed_ms, started, updated, ended, code, snapshot, kind FROM jobs \
    WHERE status IN (?3, ?4) OR ended >= ?1 - ?2 ORDER BY id DESC";
/// The rows of a project that goes.
pub const JOB_DELETE_PROJECT: &str = "DELETE FROM jobs WHERE project = ?1";

/// Writes one call of the MCP log; the last column is the size of its text.
pub const MCP_INSERT: &str = "INSERT INTO mcp_calls (at, client, transport, tool, project, symbol, params, \
    duration_ms, response_bytes, result_count, snapshot, code, bytes, preliminary, stale, \
    response, response_cut, reason) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)";
/// Deletes the calls older than the limit: now, age.
pub const MCP_PRUNE_AGE: &str = "DELETE FROM mcp_calls WHERE at < ?1 - ?2";
/// Keeps the newest calls only: how many.
pub const MCP_PRUNE_COUNT: &str = "DELETE FROM mcp_calls WHERE id NOT IN \
    (SELECT id FROM mcp_calls ORDER BY id DESC LIMIT ?1)";
/// Keeps the newest calls whose text adds up to at most the given bytes.
pub const MCP_PRUNE_BYTES: &str = "DELETE FROM mcp_calls WHERE id <= (SELECT COALESCE(MAX(id), 0) FROM \
    (SELECT id, SUM(bytes) OVER (ORDER BY id DESC) AS running FROM mcp_calls) WHERE running > ?1)";
/// The start of the list of calls; the filter and the order follow.
pub const MCP_LIST_HEAD: &str = "SELECT id, at, client, transport, tool, project, symbol, params, duration_ms, \
    response_bytes, result_count, snapshot, code, preliminary, stale, response IS NOT NULL, reason \
    FROM mcp_calls WHERE ";
/// The start of the count of the calls that match the filter.
pub const MCP_COUNT_HEAD: &str = "SELECT COUNT(*) FROM mcp_calls WHERE ";
/// The filter of the calls: client name, client version (?7), tool, project, errors only, since, search.
pub const MCP_FILTER: &str = "(?1 IS NULL OR client = ?1 OR (substr(client, 1, length(?1) + 1) = ?1 || ' ' \
    AND substr(client, length(?1) + 2) GLOB '[0-9]*' AND instr(substr(client, length(?1) + 2), ' ') = 0)) \
    AND (?7 IS NULL OR substr(client, -(length(?7) + 1)) = ' ' || ?7) AND (?2 IS NULL OR tool = ?2) \
    AND (?3 IS NULL OR project = ?3) AND (?4 = 0 OR code IS NOT NULL) \
    AND (?5 IS NULL OR at >= ?5) \
    AND (?6 IS NULL OR instr(lower(tool || ' ' || coalesce(symbol, '') || ' ' || coalesce(params, '')), lower(?6)) > 0)";
/// The order and the cut of the list when no sort is asked for: the newest first.
pub const MCP_ORDER_NEWEST: &str = " ORDER BY id DESC LIMIT ?8";
/// The start of the order of a sort.
pub const MCP_ORDER_HEAD: &str = " ORDER BY ";
/// The end of the order of a sort: equal rows keep the newest first; then the cut.
pub const MCP_ORDER_TAIL: &str = ", id DESC LIMIT ?8";
/// A value that is missing comes last in either direction.
pub const MCP_ORDER_NULL_LAST: &str = " IS NULL, ";
/// The words of the direction.
pub const MCP_ASCENDING: &str = " ASC";
/// The words of the descending direction.
pub const MCP_DESCENDING: &str = " DESC";
/// The sort expression of the column time.
pub const MCP_SORT_TIME: &str = "at";
/// The sort expression of the column client.
pub const MCP_SORT_CLIENT: &str = "client COLLATE NOCASE";
/// The sort expression of the column tool.
pub const MCP_SORT_TOOL: &str = "tool COLLATE NOCASE";
/// The column project.
pub const MCP_SORT_PROJECT: &str = "project";
/// The column symbol.
pub const MCP_SORT_SYMBOL: &str = "symbol";
/// The sort expression of the column duration.
pub const MCP_SORT_DURATION: &str = "duration_ms";
/// The sort expression of the column size.
pub const MCP_SORT_SIZE: &str = "response_bytes";
/// The column results.
pub const MCP_SORT_RESULTS: &str = "result_count";
/// The sort expression of the column status: a call without a failure is `ok`, the first.
pub const MCP_SORT_STATUS: &str = "coalesce(code, '') COLLATE NOCASE";
/// The clients of the log, alphabetically.
pub const MCP_CLIENTS: &str =
    "SELECT DISTINCT client FROM mcp_calls ORDER BY client COLLATE NOCASE";
/// The tools of the log, alphabetically.
pub const MCP_TOOLS: &str = "SELECT DISTINCT tool FROM mcp_calls ORDER BY tool COLLATE NOCASE";
/// The projects of the log, ascending.
pub const MCP_PROJECTS: &str =
    "SELECT DISTINCT project FROM mcp_calls WHERE project IS NOT NULL ORDER BY project";
/// Deletes every call.
pub const MCP_CLEAR: &str = "DELETE FROM mcp_calls";
/// The number of calls and the bytes of their text.
pub const MCP_STATS: &str = "SELECT COUNT(*), COALESCE(SUM(bytes), 0) FROM mcp_calls";
/// Every value of the MCP switch.
pub const MCP_STATE_LIST: &str = "SELECT key, value FROM mcp_state";
/// Writes one value of the MCP switch.
pub const MCP_STATE_SET: &str = "INSERT OR REPLACE INTO mcp_state (key, value) VALUES (?1, ?2)";
/// The key of the master switch.
pub const MCP_KEY_ENABLED: &str = "enabled";
/// The key of the flag of stdio.
pub const MCP_KEY_STDIO: &str = "stdio";
/// The key of the flag of HTTP.
pub const MCP_KEY_HTTP: &str = "http";
/// The key of the level of the log.
pub const MCP_KEY_LEVEL: &str = "level";
/// The key of the switch that keeps the answers of new calls (ADR 0273).
pub const MCP_KEY_LOG_ANSWERS: &str = "log_answers";
/// The stored value of a switch that is on.
pub const MCP_VALUE_ON: &str = "on";
/// The stored value of a switch that is off.
pub const MCP_VALUE_OFF: &str = "off";

/// The key of the setting `instructions.agent_write` in `instruction_state` (ADR 0153).
pub const INSTRUCTION_KEY_AGENT_WRITE: &str = "agent_write";
/// The key of the setting `architecture.agent_write` in `instruction_state` (ADR 0188).
pub const INSTRUCTION_KEY_ARCHITECTURE_WRITE: &str = "architecture_write";
/// The key of the setting `explain.agent_write` in `instruction_state` (ADR 0292).
pub const INSTRUCTION_KEY_EXPLAIN_WRITE: &str = "explain_agent_write";
/// The key of the request to poll the work of a project again, in `instruction_state` (ADR 0315).
pub const WORK_KEY_RESUME: &str = "work:resume";
/// The key of the switch that a project follows the branches of its remote (ADR 0316).
pub const WORK_KEY_FOLLOW: &str = "work:follow";
/// The key of the mark that the polling of a project has stopped, in `instruction_state`.
pub const WORK_KEY_STOPPED: &str = "work:stopped";
/// The start of the key of the commit of a work that the person has seen, in `instruction_state`;
/// the id of the work follows (ADR 0315).
pub const WORK_KEY_SEEN: &str = "work:seen:";
/// The start of the key of what stands out in a work, in `instruction_state`; the id of the work
/// follows. The value is the commit, the count of the high ones and of the layer breaks.
pub const WORK_KEY_NOTABLE: &str = "work:notable:";
/// Start of the key that marks a work whose fork point is an approximation; the id follows.
pub const WORK_KEY_FORK_APPROX: &str = "work:fork-approx:";
/// Separates the parts of the value of `WORK_KEY_NOTABLE`.
pub const WORK_NOTABLE_SEPARATOR: &str = ",";
/// The start of the key of the plan text of a work (ADR 0317); the id of the work follows.
pub const WORK_KEY_PLAN: &str = "work:plan:";
/// The start of the key of the version of the plan of a work.
pub const WORK_KEY_PLAN_VERSION: &str = "work:plan_version:";
/// The start of the key of the state of the plan of a work.
pub const WORK_KEY_PLAN_STATE: &str = "work:plan_state:";
/// The start of the key of the comment of the person on the plan of a work.
pub const WORK_KEY_PLAN_COMMENT: &str = "work:plan_comment:";
/// The start of the key of the time the plan of a work was handed in.
pub const WORK_KEY_PLAN_WRITTEN: &str = "work:plan_written:";
/// The start of the key of the count of plans handed in for a work in the current hour.
pub const WORK_KEY_PLAN_WRITES: &str = "work:plan_writes:";
/// Separates the hour from the count in the stored value of the writes.
pub const WORK_PLAN_WRITES_SEPARATOR: char = ':';
/// Seconds in the window of the limit of plan writes.
pub const WORK_PLAN_WRITES_WINDOW_SECONDS: i64 = 3600;
/// The stored value of a signal that is set.
pub const WORK_SIGNAL_ON: &str = "yes";
/// The stored value of a signal that is not set.
pub const WORK_SIGNAL_OFF: &str = "no";
/// The value of a setting of a project: project, key.
pub const INSTRUCTION_STATE_GET: &str =
    "SELECT value FROM instruction_state WHERE project = ?1 AND key = ?2";
/// Writes the value of a setting of a project: project, key, value.
pub const INSTRUCTION_STATE_SET: &str =
    "INSERT OR REPLACE INTO instruction_state (project, key, value) VALUES (?1, ?2, ?3)";
/// One setting of a project.
pub const INSTRUCTION_STATE_DELETE: &str =
    "DELETE FROM instruction_state WHERE project = ?1 AND key = ?2";
/// The settings of a project that goes.
pub const INSTRUCTION_STATE_DELETE_PROJECT: &str =
    "DELETE FROM instruction_state WHERE project = ?1";

/// The start of the key of a switch of an MCP tool, in `mcp_state` (app) and `instruction_state`
/// (project) (ADR 0295).
pub const TOOL_SWITCH_KEY_PREFIX: &str = "tool:";
/// The switches of the tools of a project: project, prefix.
pub const TOOL_SWITCH_PROJECT_LIST: &str = "SELECT key, value FROM instruction_state \
    WHERE project = ?1 AND substr(key, 1, length(?2)) = ?2";
/// Takes the switches of the tools of a project away: project, prefix.
pub const TOOL_SWITCH_PROJECT_RESET: &str = "DELETE FROM instruction_state \
    WHERE project = ?1 AND substr(key, 1, length(?2)) = ?2";

/// Name of the thread that deletes hidden snapshots (ADR 0179).
pub const SWEEP_THREAD_NAME: &str = "codeskimr-sweep";
/// The name that the debug output of the observer of the sweeps shows.
pub const SWEEP_WATCH_NAME: &str = "SweepWatch";
/// Log event of a sweep that failed; the next one finishes the work.
pub const LOG_SWEEP_FAILED: &str = "sweep_failed";

/// The column of the main project of a sub project (ADR 0256); a catalog from before it lacks it.
pub const PROJECT_COLUMN_PARENT: &str = "parent";
/// The column of the folder of a sub project below the source of its main project.
pub const PROJECT_COLUMN_SUB_PATH: &str = "sub_path";
/// The table of the projects.
pub const PROJECTS_TABLE: &str = "projects";
/// Adds the column `parent` to an older table `projects`.
pub const PROJECT_ADD_PARENT: &str = "ALTER TABLE projects ADD COLUMN parent INTEGER";
/// Adds the column `sub_path` to an older table `projects`.
pub const PROJECT_ADD_SUB_PATH: &str =
    "ALTER TABLE projects ADD COLUMN sub_path TEXT NOT NULL DEFAULT ''";
/// Registers a sub project: kind, location, branch, number of the main project, sub path.
pub const PROJECT_INSERT_SUB: &str =
    "INSERT INTO projects (kind, location, branch, parent, sub_path) VALUES (?1, ?2, ?3, ?4, ?5)";
/// The main project and the sub path of a project: its number; no row for an unknown project.
pub const PROJECT_PLACEMENT: &str = "SELECT parent, sub_path FROM projects WHERE number = ?1";
/// The sub projects of a main project with their sub paths, in the order of registration: the
/// number of the main project. A sub project whose removal has begun still holds its folder.
pub const PROJECT_CHILDREN: &str =
    "SELECT number, sub_path FROM projects WHERE parent = ?1 ORDER BY number";
/// The sub projects of all main projects with their sub paths, a main project after another in
/// the order of registration: the number of the main project, the number of the sub project and
/// its sub path.
pub const PROJECT_ALL_CHILDREN: &str = "SELECT parent, number, sub_path FROM projects WHERE parent IS NOT NULL ORDER BY parent, number";
/// The column of the sub path in the answer of [`PROJECT_ALL_CHILDREN`].
pub const ALL_CHILDREN_PATH: usize = 2;
/// Lets the sub projects of a main project stand alone: its number and the kind of a Git source. A
/// Git sub project keeps its folder, because its source is the repository and the folder is where
/// it lies in the clone.
pub const PROJECT_DETACH_CHILDREN: &str = "UPDATE projects SET parent = NULL, \
    sub_path = CASE WHEN kind = ?2 THEN sub_path ELSE '' END WHERE parent = ?1";
/// The folders of all sub projects that use the clone of a Git source and are not being removed:
/// the kind, the address and the branch, as [`PROJECT_COUNT_CLONE_USERS`].
pub const PROJECT_CLONE_PATHS: &str = "SELECT sub_path FROM projects WHERE kind = ?1 \
    AND branch = ?3 AND removing = 0 AND sub_path != '' \
    AND (location = ?2 OR substr(location, 1, length(?2) + 1) = ?2 || char(31)) ORDER BY number";

/// Stores a key if fewer than the given number of keys are valid: digest, name, kind, host,
/// created, most valid keys. The count and the insert are one statement.
pub const EDITOR_KEY_INSERT: &str = "INSERT INTO editor_keys (digest, name, kind, host, created) \
    SELECT ?1, ?2, ?3, ?4, ?5 WHERE (SELECT COUNT(*) FROM editor_keys WHERE revoked IS NULL) < ?6";
/// The digests of the valid keys.
pub const EDITOR_KEY_LIVE: &str =
    "SELECT id, digest FROM editor_keys WHERE revoked IS NULL ORDER BY id";
/// Notes a use of a key unless it was noted lately: now, number, earliest time of the last note.
pub const EDITOR_KEY_TOUCH: &str = "UPDATE editor_keys SET last_used = ?1 \
    WHERE id = ?2 AND revoked IS NULL AND (last_used IS NULL OR last_used <= ?3)";
/// The valid keys for the list.
pub const EDITOR_KEY_LIST: &str = "SELECT id, name, kind, host, created, last_used \
    FROM editor_keys WHERE revoked IS NULL ORDER BY id";
/// Revokes a valid key: time, number.
pub const EDITOR_KEY_REVOKE: &str =
    "UPDATE editor_keys SET revoked = ?1 WHERE id = ?2 AND revoked IS NULL";
/// The state of the pairing.
pub const EDITOR_PAIRING_GET: &str =
    "SELECT wrong_tries, window_start, paused_until FROM editor_pairing WHERE id = 1";
/// Writes the state of the pairing: wrong tries, start of the window, end of the pause.
pub const EDITOR_PAIRING_SET: &str = "INSERT OR REPLACE INTO editor_pairing \
    (id, wrong_tries, window_start, paused_until) VALUES (1, ?1, ?2, ?3)";

/// The stored value of a plan comment that was not written.
pub const WORK_PLAN_NO_COMMENT: &str = "";
