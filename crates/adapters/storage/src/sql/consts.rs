//! SQL statements. Parameters are numbered; every statement documents what they are.

/// A registered project by id, unless its removal has begun: id.
pub const PROJECT_BY_ID: &str = "SELECT name, source_kind, location, branch, credential FROM projects \
    WHERE id = ?1 AND removing = 0";
/// A registered project by id, also while it is being removed: id.
pub const PROJECT_BY_ID_ANY: &str =
    "SELECT name, source_kind, location, branch, credential FROM projects WHERE id = ?1";
/// Whether the removal of a project has begun: id.
pub const PROJECT_REMOVING: &str = "SELECT removing FROM projects WHERE id = ?1";
/// Marks a project as being removed: id.
pub const PROJECT_REMOVING_SET: &str = "UPDATE projects SET removing = 1 WHERE id = ?1";
/// Id of the project with the given source: kind, location, branch.
pub const PROJECT_BY_SOURCE: &str =
    "SELECT id FROM projects WHERE source_kind = ?1 AND location = ?2 AND branch = ?3";
/// Inserts or updates a project: id, name, kind, location, branch, credential name.
pub const PROJECT_UPSERT: &str = "INSERT INTO projects (id, name, source_kind, location, branch, credential) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
    ON CONFLICT (id) DO UPDATE SET name = excluded.name, source_kind = excluded.source_kind, \
    location = excluded.location, branch = excluded.branch, credential = excluded.credential, \
    source_generation = source_generation + CASE WHEN source_kind != excluded.source_kind \
    OR location != excluded.location OR branch != excluded.branch THEN 1 ELSE 0 END";
/// Whether a project exists: id.
pub const PROJECT_EXISTS: &str = "SELECT COUNT(*) FROM projects WHERE id = ?1";
/// Removes the layers of a project (their namespaces go with them): project id.
pub const LAYERS_DELETE: &str = "DELETE FROM layers WHERE project_id = ?1";
/// Adds a layer: project id, position, name, whether it has a `may_use` list, level (ADR 0280).
pub const LAYER_INSERT: &str = "INSERT INTO layers (project_id, position, name, restricted, level) \
    VALUES (?1, ?2, ?3, ?4, ?5)";
/// Adds an allowed layer to a layer: project id, layer position, position, name.
pub const USED_INSERT: &str = "INSERT INTO layer_uses \
    (project_id, layer_position, position, used) VALUES (?1, ?2, ?3, ?4)";
/// The allowed layers of one layer in order: project id, layer position.
pub const USED_OF_LAYER: &str = "SELECT used FROM layer_uses \
    WHERE project_id = ?1 AND layer_position = ?2 ORDER BY position";
/// Adds a namespace to a layer: project id, layer position, position, namespace.
pub const NAMESPACE_INSERT: &str = "INSERT INTO layer_namespaces \
    (project_id, layer_position, position, namespace) VALUES (?1, ?2, ?3, ?4)";
/// Layers of a project in order: project id.
pub const LAYERS_OF_PROJECT: &str =
    "SELECT position, name, restricted, level FROM layers WHERE project_id = ?1 ORDER BY position";
/// Namespaces of one layer in order: project id, layer position.
pub const NAMESPACES_OF_LAYER: &str = "SELECT namespace FROM layer_namespaces \
    WHERE project_id = ?1 AND layer_position = ?2 ORDER BY position";

/// Highest id of any stored snapshot, file, symbol or reference.
pub const MAX_ID: &str = "SELECT MAX(id) FROM (\
    SELECT MAX(id) AS id FROM snapshots UNION ALL SELECT MAX(id) FROM files \
    UNION ALL SELECT MAX(id) FROM symbol_rows UNION ALL SELECT MAX(id) FROM symbol_references)";

/// Highest id of any stored file, symbol or reference (the ids that only count in one file).
pub const MAX_ROW_ID: &str = "SELECT MAX(id) FROM (\
    SELECT MAX(id) AS id FROM files UNION ALL SELECT MAX(id) FROM symbol_rows \
    UNION ALL SELECT MAX(id) FROM symbol_references)";

/// Highest id of any stored snapshot.
pub const MAX_SNAPSHOT_ID: &str = "SELECT MAX(id) FROM snapshots";

/// Highest id of any registered project.
pub const MAX_PROJECT_ID: &str = "SELECT MAX(id) FROM projects";

/// Files of the newest snapshot of a project: project id.
pub const LATEST_FILES: &str = "SELECT snapshot_id, id, path, language, content_hash, loc, syntax_errors, legacy_text \
    FROM files WHERE snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1)) \
    ORDER BY path";
/// Id of the newest snapshot of a project, null without one: project id.
pub const LATEST_SNAPSHOT_ID: &str = "SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1)";
/// The newest snapshot of a project: project id.
pub const LATEST_SNAPSHOT: &str = "SELECT id, commit_hash, created, mode, files, \
    symbols, refs FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1) ORDER BY id DESC LIMIT 1";

/// Stores how long the scan of a snapshot took and how many files it changed: duration in
/// milliseconds, changed files, snapshot id (ADR 0097).
pub const SNAPSHOT_SCAN_SET: &str =
    "UPDATE snapshots SET duration_ms = ?1, files_changed = ?2 WHERE id = ?3";
/// The retained scans of a project, newest first, each with the totals of its snapshot: project
/// id (ADR 0097, ADR 0093).
pub const SCAN_HISTORY: &str = "SELECT l.id, l.snapshot_id, l.commit_hash, l.created, l.mode, \
    s.files, s.symbols, s.refs, l.duration_ms, l.files_changed, l.program_version, l.branch, l.tag, \
    l.origin, s.release_name, s.base_only FROM scan_log l \
    JOIN snapshots s ON s.id = l.snapshot_id WHERE s.project_id = ?1 AND s.work_id IS NULL AND NOT EXISTS \
    (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1) ORDER BY l.id DESC";
/// The scans of the states of one work, newest first, shown like `SCAN_HISTORY`: project id, work id.
/// A state of the fork commit that another work of the project owns counts too: two works that
/// fork from the same commit share that one state (a snapshot has one owner), and it is only read.
pub const SCAN_HISTORY_WORK: &str = "SELECT l.id, l.snapshot_id, l.commit_hash, l.created, l.mode, \
    s.files, s.symbols, s.refs, l.duration_ms, l.files_changed, l.program_version, l.branch, l.tag, \
    l.origin, s.release_name, s.base_only FROM scan_log l \
    JOIN snapshots s ON s.id = l.snapshot_id WHERE s.project_id = ?1 AND (s.work_id = ?2 OR \
    (s.work_id IS NOT NULL AND s.commit_hash = (SELECT fork_commit FROM agent_work WHERE id = ?2))) \
    AND s.expired = 0 AND NOT EXISTS \
    (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1) ORDER BY l.id DESC";
/// The times of the steps of the scans of a project: project id.
pub const SCAN_STEPS: &str = "SELECT t.scan_id, t.step, t.duration_ms FROM scan_steps t \
    JOIN scan_log l ON l.id = t.scan_id JOIN snapshots s ON s.id = l.snapshot_id \
    WHERE s.project_id = ?1";
/// Stores the time of one step of the write of a scan: scan id, step label, milliseconds.
pub const SCAN_STEP_INSERT: &str =
    "INSERT OR REPLACE INTO scan_steps (scan_id, step, duration_ms) VALUES (?1, ?2, ?3)";
/// The scan that wrote a snapshot (its oldest row): snapshot id.
pub const SCAN_LOG_WRITER: &str = "SELECT MIN(id) FROM scan_log WHERE snapshot_id = ?1";
/// Records a scan: snapshot id, time, commit, mode, duration in milliseconds, changed files,
/// version of the program.
pub const SCAN_LOG_INSERT: &str = "INSERT INTO scan_log (snapshot_id, created, commit_hash, mode, \
    duration_ms, files_changed, program_version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
/// Sets the branch and the tag of the newest scan of a snapshot (ADR 0263): branch, tag, snapshot id.
pub const SCAN_LOG_LABEL: &str = "UPDATE scan_log SET branch = ?1, tag = ?2 WHERE id = \
    (SELECT MAX(id) FROM scan_log WHERE snapshot_id = ?3)";
/// Sets the channel that started the newest scan of a snapshot (issue #2355): channel, snapshot id.
pub const SCAN_LOG_ORIGIN: &str = "UPDATE scan_log SET origin = ?1 WHERE id = \
    (SELECT MAX(id) FROM scan_log WHERE snapshot_id = ?2)";
/// Deletes the rows of the log of a project that are neither among its newest ones nor the row of
/// the scan that wrote a snapshot (the oldest of its snapshot, with the real duration and changed
/// files, ADR 0155): project id, number of newest rows to keep.
pub const SCAN_LOG_TRIM: &str = "DELETE FROM scan_log WHERE snapshot_id IN \
    (SELECT id FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
    AND id NOT IN (SELECT l.id FROM scan_log l JOIN snapshots s ON s.id = l.snapshot_id \
        WHERE s.project_id = ?1 AND s.base_only = 0 ORDER BY l.id DESC LIMIT ?2) \
    AND id NOT IN (SELECT MIN(l.id) FROM scan_log l JOIN snapshots s ON s.id = l.snapshot_id \
        WHERE s.project_id = ?1 AND s.base_only = 0 GROUP BY l.snapshot_id)";

/// Confirms a snapshot after a scan that found nothing changed: creation time, commit, mode (the
/// label of an incremental scan), snapshot id.
pub const SNAPSHOT_CONFIRM: &str =
    "UPDATE snapshots SET created = ?1, commit_hash = ?2, mode = ?3 WHERE id = ?4";

/// Every reference of a snapshot with the columns the usage counts need: snapshot, then file,
/// start, target, kind, confidence and whether level 2 verified it. One pass over the table; the
/// caller keeps the rows whose file and target the snapshot holds (ADR 0089). Read with `IN_FILES_OF_SNAPSHOT`
/// unless the snapshot holds most files of the database.
pub const REFERENCE_TALLY_ROWS: &str = "SELECT file_id, from_symbol, to_symbol, kind, confidence, \
    verified FROM symbol_references WHERE first_snapshot <= ?1";
/// The references of a snapshot that point at some symbols, in the column order of
/// `REFERENCES_OF_SNAPSHOT`: snapshot, JSON list of symbol ids. Read through the index on the
/// target; only the file of a reference is looked up, which is what the view `snapshot_references`
/// does besides looking up the target as well.
pub const REFERENCES_INTO: &str = "SELECT r.id, r.from_symbol, r.to_symbol, r.file_id, \
    r.start_line, r.start_column, r.end_line, r.end_column, r.kind, r.confidence, r.verified \
    FROM symbol_references r CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = r.file_id \
    WHERE r.first_snapshot <= ?1 AND r.to_symbol IN (SELECT value FROM json_each(?2))";
/// Whether a snapshot holds a symbol: snapshot, symbol. The walk into a symbol checks its start
/// once and then trusts the symbols it reaches through references of the snapshot's own files.
pub const SYMBOL_IN_SNAPSHOT: &str =
    "SELECT COUNT(*) FROM symbols WHERE snapshot_id = ?1 AND id = ?2";
/// The references of a snapshot that start in some symbols, in the column order of
/// `REFERENCES_OF_SNAPSHOT`: snapshot, JSON list of symbol ids.
pub const REFERENCES_OUT_OF: &str = "SELECT r.id, r.from_symbol, r.to_symbol, r.file_id, \
    r.start_line, r.start_column, r.end_line, r.end_column, r.kind, r.confidence, r.verified \
    FROM symbol_references r CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = r.file_id \
    CROSS JOIN symbol_rows t ON t.id = r.to_symbol \
    CROSS JOIN files tf ON tf.snapshot_id = ?1 AND tf.id = t.file_id \
    WHERE r.first_snapshot <= ?1 AND r.from_symbol IN (SELECT value FROM json_each(?2))";
/// Start and target of the references of a snapshot that touch some symbols at either end:
/// snapshot, JSON list of symbol ids.
pub const REFERENCE_ENDS_TOUCHING: &str = "SELECT r.from_symbol, r.to_symbol \
    FROM symbol_references r CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = r.file_id \
    WHERE r.first_snapshot <= ?1 AND r.to_symbol IN (SELECT value FROM json_each(?2)) \
    UNION ALL SELECT r.from_symbol, r.to_symbol \
    FROM symbol_references r CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = r.file_id \
    WHERE r.first_snapshot <= ?1 AND r.from_symbol IN (SELECT value FROM json_each(?2)) \
    AND r.to_symbol NOT IN (SELECT value FROM json_each(?2))";
/// File, start and target of every reference that is not newer than a snapshot, not of the given
/// kind and not of the given confidence: snapshot, test kind, probable label. One pass over the
/// table; the caller keeps the rows whose file and target the snapshot holds. Read with `IN_FILES_OF_SNAPSHOT`
/// unless the snapshot holds most files of the database.
pub const REFERENCE_ENDS_CERTAIN: &str = "SELECT file_id, from_symbol, to_symbol \
    FROM symbol_references WHERE first_snapshot <= ?1 AND kind <> ?2 AND confidence <> ?3";
/// The symbols of a snapshot with what the namespace graph and the type focus need: snapshot.
pub const SYMBOL_PARENTS: &str = "SELECT s.id, s.qualified_name, s.kind, s.parent_id, \
    s.file_id, \
    (SELECT m.qualified_name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1), \
    (SELECT m.name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1) \
    FROM symbols s WHERE s.snapshot_id = ?1";
/// The modules of a snapshot that have a member, with the qualified and the simple name of one
/// member, from which the names inside the module are read: snapshot.
pub const MODULE_MEMBER_SCOPES: &str = "SELECT s.qualified_name, \
    (SELECT m.qualified_name FROM symbol_rows m WHERE m.parent_id = s.id ORDER BY m.id LIMIT 1), \
    (SELECT m.name FROM symbol_rows m WHERE m.parent_id = s.id ORDER BY m.id LIMIT 1) \
    FROM symbols s WHERE s.snapshot_id = ?1 AND s.kind = 'module' \
    AND EXISTS (SELECT 1 FROM symbol_rows m WHERE m.parent_id = s.id)";
/// The id and the path of every file of a snapshot: snapshot.
pub const FILE_PATHS: &str = "SELECT id, path FROM files WHERE snapshot_id = ?1";
/// The symbols of a snapshot named in a list, as result lines with their file paths: snapshot,
/// JSON list of symbol ids; the columns of `SYMBOL_LABELS`.
pub const SYMBOL_LABELS_OF: &str = "SELECT s.id, s.qualified_name, s.kind, s.parent_id, \
    s.visibility, f.path FROM symbol_rows s \
    CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = s.file_id \
    WHERE s.id IN (SELECT value FROM json_each(?2))";
/// The innermost symbol whose lines hold a line of a file, with the columns of `SYMBOL_LABELS_OF`:
/// snapshot, path, zero-based line.
pub const SYMBOL_AT_LINE: &str = "SELECT s.id, s.qualified_name, s.kind, s.parent_id, \
    s.visibility, f.path FROM files f CROSS JOIN symbol_rows s ON s.file_id = f.id \
    WHERE f.snapshot_id = ?1 AND f.path = ?2 AND s.start_line <= ?3 AND s.end_line >= ?3 \
    ORDER BY s.end_line - s.start_line, s.id LIMIT 1";
/// The files of a snapshot named in a list: snapshot, JSON list of file ids.
pub const FILE_PATHS_OF: &str = "SELECT id, path FROM files WHERE snapshot_id = ?1 \
    AND id IN (SELECT value FROM json_each(?2))";

/// The project a snapshot belongs to: snapshot id.
pub const SNAPSHOT_PROJECT: &str = "SELECT project_id FROM snapshots WHERE id = ?1";
/// The snapshots that hold a file: file id.
pub const SNAPSHOTS_WITH_FILE: &str = "SELECT DISTINCT snapshot_id FROM files WHERE id = ?1";
/// Removes the references that level 2 verified in a file: file id.
pub const VERIFIED_REFERENCES_OF_FILE_DELETE: &str =
    "DELETE FROM symbol_references WHERE file_id = ?1 AND verified = 1";
/// The ranges of the references of a file that level 2 verified: file id; start line and column,
/// end line and column.
pub const VERIFIED_RANGES_OF_FILE: &str = "SELECT start_line, start_column, end_line, end_column \
    FROM symbol_references WHERE file_id = ?1 AND verified = 1";
/// The level 1 references of a file with their ranges: file id; reference id, then the range.
pub const UNVERIFIED_RANGES_OF_FILE: &str = "SELECT id, start_line, start_column, end_line, \
    end_column FROM symbol_references WHERE file_id = ?1 AND verified = 0";

/// Removes the unchecked references that the index contradicts (ADR 0182): JSON list of reference
/// ids, JSON list of the files of the replacement. A verified reference and one in another file
/// stay.
pub const DISOWNED_REFERENCES_DELETE: &str = "DELETE FROM symbol_references \
    WHERE id IN (SELECT value FROM json_each(?1)) AND verified = 0 \
    AND file_id IN (SELECT value FROM json_each(?2))";

/// Adds a snapshot header: id, project, commit, created, mode, files, symbols, references.
pub const SNAPSHOT_INSERT: &str = "INSERT INTO snapshots \
    (id, project_id, commit_hash, created, mode, files, symbols, refs) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
/// Writes the final totals: id, files, symbols, references.
pub const SNAPSHOT_TOTALS: &str =
    "UPDATE snapshots SET files = ?2, symbols = ?3, refs = ?4 WHERE id = ?1";
/// Newest snapshot of a project other than the given one: project id, snapshot id.
pub const PREVIOUS_SNAPSHOT: &str =
    "SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND id <> ?2";
/// Deletes one snapshot row, after its content is gone: snapshot id.
pub const SNAPSHOT_PRUNE: &str = "DELETE FROM snapshots WHERE id = ?1";
/// Marks a snapshot as the base of a comparison, apart from the history (ADR 0305): snapshot id.
pub const SNAPSHOT_BASE_MARK: &str = "UPDATE snapshots SET base_only = 1 WHERE id = ?1";
/// Hides the base snapshots of a project beyond its newest ones (ADR 0305): project id, number to
/// keep.
pub const BASE_SNAPSHOTS_EXPIRE: &str = "UPDATE snapshots SET expired = 1 \
    WHERE project_id = ?1 AND base_only = 1 AND work_id IS NULL AND expired = 0 AND id NOT IN \
    (SELECT id FROM snapshots WHERE project_id = ?1 AND base_only = 1 AND work_id IS NULL AND expired = 0 \
    ORDER BY id DESC LIMIT ?2)";
/// Hides the snapshots of a project that are older than the newest ones (ADR 0179): project id,
/// number to keep. They are deleted afterwards by the sweep.
pub const SNAPSHOTS_EXPIRE: &str = "UPDATE snapshots SET expired = 1 WHERE project_id = ?1 AND base_only = 0 \
    AND expired = 0 AND id NOT IN \
    (SELECT id FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND expired = 0 \
    ORDER BY id DESC LIMIT ?2)";
/// Hides the chosen snapshots of a project, never its newest one (ADR 0272): project id, snapshot
/// ids as one JSON list. The sweep deletes their rows afterwards.
pub const SNAPSHOTS_EXPIRE_CHOSEN: &str = "UPDATE snapshots SET expired = 1 WHERE project_id = ?1 \
    AND expired = 0 AND id IN (SELECT value FROM json_each(?2)) AND id <> \
    (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND expired = 0)";
/// Removes the rows of the log of the scans of the snapshots that were hidden; the times of their
/// steps go with them (cascade): project id.
pub const SCAN_LOG_OF_EXPIRED_DELETE: &str = "DELETE FROM scan_log WHERE snapshot_id IN \
    (SELECT id FROM snapshots WHERE project_id = ?1 AND expired = 1)";
/// The oldest snapshot that is waiting for its deletion: project id.
pub const SNAPSHOT_EXPIRED_OLDEST: &str =
    "SELECT MIN(id) FROM snapshots WHERE project_id = ?1 AND expired = 1";
/// The next files of a snapshot after a file id, lowest first: snapshot, after, number.
pub const FILE_IDS_AFTER: &str =
    "SELECT id FROM files WHERE snapshot_id = ?1 AND id > ?2 ORDER BY id LIMIT ?3";
/// What a snapshot owns alone, children before parents: each takes the snapshot id. Deleting them
/// one table at a time is much faster than the cascade of the foreign keys, which looks up the
/// children of every single row (issue #108). References and fingerprints are shared and are
/// removed by `SHARED_ROWS_DELETE` first.
pub const SNAPSHOT_CONTENT_DELETE: &[&str] = &[
    "DELETE FROM type_summary WHERE snapshot_id = ?1",
    "DELETE FROM search_index WHERE snapshot_id = ?1",
    "DELETE FROM usage_counts WHERE snapshot_id = ?1",
    "DELETE FROM layer_graph WHERE snapshot_id = ?1",
    "DELETE FROM member_links WHERE snapshot_id = ?1",
    "DELETE FROM parse_times WHERE snapshot_id = ?1",
    "DELETE FROM snapshot_warnings WHERE snapshot_id = ?1",
    "DELETE FROM snapshot_left_out WHERE snapshot_id = ?1",
    "DELETE FROM snapshot_skipped_files WHERE snapshot_id = ?1",
    "DELETE FROM coupling_rows WHERE snapshot_id = ?1",
    "DELETE FROM symbol_statistics WHERE snapshot_id = ?1",
    "DELETE FROM statistics_facets WHERE snapshot_id = ?1",
    "DELETE FROM statistics_complexity WHERE snapshot_id = ?1",
    "DELETE FROM statistics_languages WHERE snapshot_id = ?1",
    "DELETE FROM snapshot_statistics WHERE snapshot_id = ?1",
    "DELETE FROM convention_places WHERE snapshot_id = ?1",
    "DELETE FROM convention_checked WHERE snapshot_id = ?1",
    "DELETE FROM files WHERE snapshot_id = ?1",
];
/// Empties the layer graph of a snapshot before it is built again for other layers: snapshot.
pub const LAYER_GRAPH_DELETE: &str = "DELETE FROM layer_graph WHERE snapshot_id = ?1";
/// The read models of a snapshot, emptied before they are built again: snapshot.
pub const READ_MODELS_DELETE: &[&str] = &[
    "DELETE FROM type_summary WHERE snapshot_id = ?1",
    "DELETE FROM search_index WHERE snapshot_id = ?1",
    "DELETE FROM usage_counts WHERE snapshot_id = ?1",
    "DELETE FROM layer_graph WHERE snapshot_id = ?1",
];
/// The shared rows only the snapshot ?1 contains, children before parents. They belong to the
/// files that no other snapshot has: the references standing in such a file or pointing into one,
/// and the fingerprints, metrics and symbols of such a file. Run before the files are deleted. Takes
/// the snapshot, the lowest and the highest file id to work on, so a removal can go in slices.
pub const SHARED_ROWS_DELETE: &[&str] = &[
    "DELETE FROM pending_references WHERE file_id IN \
        (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1))",
    "DELETE FROM symbol_references WHERE file_id IN \
        (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1))",
    "DELETE FROM symbol_references WHERE to_symbol IN (SELECT s.id FROM symbol_rows s \
        WHERE s.file_id IN (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1)))",
    "DELETE FROM fingerprints WHERE symbol_id IN (SELECT s.id FROM symbol_rows s \
        WHERE s.file_id IN (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1)))",
    "DELETE FROM metric_rows WHERE symbol_id IN (SELECT s.id FROM symbol_rows s \
        WHERE s.file_id IN (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1)))",
    "DELETE FROM symbol_rows WHERE file_id IN \
        (SELECT f.id FROM files f WHERE f.snapshot_id = ?1 AND f.id BETWEEN ?2 AND ?3 AND NOT EXISTS \
        (SELECT 1 FROM files o WHERE o.id = f.id AND o.snapshot_id <> ?1))",
];

/// Deletes the references that point at, or start in, a symbol of origin `?2` of file `?1`.
pub const ORIGIN_REFERENCES_DELETE: &str = "DELETE FROM symbol_references WHERE \
    to_symbol IN (SELECT id FROM symbol_rows WHERE file_id = ?1 AND origin = ?2) \
    OR from_symbol IN (SELECT id FROM symbol_rows WHERE file_id = ?1 AND origin = ?2)";
/// Deletes the symbols of origin `?2` of file `?1`.
pub const ORIGIN_SYMBOLS_DELETE: &str =
    "DELETE FROM symbol_rows WHERE file_id = ?1 AND origin = ?2";

/// Adds a file: snapshot, id, path, language, hash, loc, syntax errors, read as Windows-1252.
pub const FILE_INSERT: &str = "INSERT INTO files \
    (snapshot_id, id, path, language, content_hash, loc, syntax_errors, legacy_text) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
/// Adds a symbol: id, file, kind, name, qualified name, parent, visibility, static,
/// start line and column, end line and column, signature, doc, origin, content hash, test mark,
/// entry point mark, fewest and most arguments, extension mark, return type, type parameters.
pub const SYMBOL_INSERT: &str = "INSERT INTO symbol_rows (id, file_id, kind, name, \
    qualified_name, parent_id, visibility, is_static, start_line, start_column, end_line, \
    end_column, signature, doc, origin, content_hash, is_test, is_entry, min_arguments, max_arguments, is_extension, return_type, type_parameters) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)";
/// Adds a reference: id, snapshot that writes it, from, to, file, start line and column, end line
/// and column, kind, confidence, verified.
pub const REFERENCE_INSERT: &str = "INSERT INTO symbol_references (id, first_snapshot, \
    from_symbol, to_symbol, file_id, start_line, start_column, end_line, end_column, kind, \
    confidence, verified) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
/// Number of stored references, over all snapshots.
pub const REFERENCE_COUNT: &str = "SELECT COUNT(*) FROM symbol_references";
/// Whether any reference is stored.
pub const REFERENCE_ANY: &str = "SELECT EXISTS (SELECT 1 FROM symbol_references)";
/// Drops the indexes of `symbol_references` before a bulk load; `REFERENCE_INDEXES_CREATE` builds
/// them again from the finished table, which is much cheaper than keeping them while rows arrive.
pub const REFERENCE_INDEXES_DROP: &[&str] = &[
    "DROP INDEX references_by_target",
    "DROP INDEX references_by_source",
    "DROP INDEX references_by_file",
];
/// Builds the indexes of `symbol_references` (the same ones migration 0004 creates).
pub const REFERENCE_INDEXES_CREATE: &[&str] = &[
    "CREATE INDEX references_by_target ON symbol_references (to_symbol)",
    "CREATE INDEX references_by_source ON symbol_references (from_symbol)",
    "CREATE INDEX references_by_file ON symbol_references (file_id)",
];
/// Number of stored fingerprints, over all snapshots.
pub const FINGERPRINT_COUNT: &str = "SELECT COUNT(*) FROM fingerprints";
/// Whether any fingerprint is stored.
pub const FINGERPRINT_ANY: &str = "SELECT EXISTS (SELECT 1 FROM fingerprints)";
/// Drops the index of `fingerprints` before a bulk load. The hashes arrive in random order, so
/// keeping the index while millions of rows come in makes every insert a random write; building it
/// from the finished table sorts once.
pub const FINGERPRINT_INDEX_DROP: &str = "DROP INDEX fingerprints_by_hash";
/// Builds the index of `fingerprints` again (the same one migration 0004 creates).
pub const FINGERPRINT_INDEX_CREATE: &str =
    "CREATE INDEX fingerprints_by_hash ON fingerprints (hash)";
/// Adds a metric, replacing the one of the same symbol and kind: symbol, kind, value.
pub const METRIC_INSERT: &str =
    "INSERT OR REPLACE INTO metric_rows (symbol_id, kind, value) VALUES (?1, ?2, ?3)";
/// Adds a metric of one snapshot, replacing the one of the same symbol and kind: snapshot, symbol,
/// kind, value.
pub const COUPLING_INSERT: &str = "INSERT OR REPLACE INTO coupling_rows \
    (snapshot_id, symbol_id, kind, value) VALUES (?1, ?2, ?3, ?4)";

/// Removes the coupling of one snapshot: snapshot.
pub const COUPLING_DELETE: &str = "DELETE FROM coupling_rows WHERE snapshot_id = ?1";

/// How many of the symbols in a JSON array of ids are in a snapshot: snapshot, ids.
pub const SYMBOLS_IN_SNAPSHOT_COUNT: &str = "SELECT COUNT(*) FROM json_each(?2) j \
    CROSS JOIN symbol_rows s ON s.id = j.value \
    CROSS JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1";
/// How many of the files in a JSON array of ids are in a snapshot: snapshot, ids.
pub const FILES_IN_SNAPSHOT_COUNT: &str = "SELECT COUNT(*) FROM json_each(?2) j \
    CROSS JOIN files f ON f.id = j.value AND f.snapshot_id = ?1";

/// Adds a fingerprint: snapshot, symbol, position, hash.
pub const FINGERPRINT_INSERT: &str =
    "INSERT INTO fingerprints (symbol_id, position, hash) VALUES (?1, ?2, ?3)";
/// The fingerprints of one symbol in order: snapshot, symbol.
pub const FINGERPRINTS_OF: &str = "SELECT position, hash FROM fingerprints \
    WHERE symbol_id = ?2 \
    AND EXISTS (SELECT 1 FROM symbols WHERE snapshot_id = ?1 AND id = ?2) ORDER BY position";
/// How often each hash of a JSON list is stored, counted up to a cap (enough to tell rare hashes
/// from common ones): list, cap.
pub const FINGERPRINT_FREQUENCIES: &str = "SELECT j.value, (SELECT COUNT(*) FROM \
    (SELECT 1 FROM fingerprints WHERE hash = j.value LIMIT ?2)) FROM json_each(?1) j";
/// The ids of the files of a JSON list of paths: snapshot, list.
pub const FILE_IDS_OF_PATHS: &str =
    "SELECT id FROM files WHERE snapshot_id = ?1 AND path IN (SELECT value FROM json_each(?2))";
/// Per symbol and hash of a JSON list, how often the symbol holds the hash, for the symbols that
/// hold one of the hashes of the prefix list (a function that holds none of them cannot reach the
/// similarity asked for), without the symbols of the files of a JSON list of file ids: snapshot,
/// prefix list, list, excluded file ids.
pub const FINGERPRINTS_SHARED: &str = "SELECT p.symbol_id, p.hash, COUNT(*) FROM fingerprints p \
    WHERE p.symbol_id IN (SELECT DISTINCT q.symbol_id FROM json_each(?2) j \
    JOIN fingerprints q ON q.hash = j.value \
    JOIN symbols s ON s.id = q.symbol_id AND s.snapshot_id = ?1 \
    WHERE s.file_id NOT IN (SELECT value FROM json_each(?4))) \
    AND p.hash IN (SELECT value FROM json_each(?3)) \
    GROUP BY p.symbol_id, p.hash";
/// Per symbol of a JSON list, how many fingerprints it holds, at least the given number:
/// snapshot (unused), list, smallest number.
pub const FINGERPRINTS_SIZES: &str = "SELECT symbol_id, COUNT(*) FROM fingerprints \
    WHERE symbol_id IN (SELECT value FROM json_each(?2)) \
    GROUP BY symbol_id HAVING COUNT(*) >= ?3";
/// The path and language of the files that hold a symbol with fingerprints: snapshot.
pub const FINGERPRINTED_FILES: &str = "SELECT f.path, f.language FROM files f \
    WHERE f.snapshot_id = ?1 AND EXISTS (SELECT 1 FROM symbols s \
    WHERE s.snapshot_id = f.snapshot_id AND s.file_id = f.id \
    AND EXISTS (SELECT 1 FROM fingerprints p WHERE p.symbol_id = s.id))";
/// The functions of a snapshot that hold fingerprints, with their files and places: snapshot.
pub const FINGERPRINTED_SYMBOLS: &str = "SELECT s.id, f.path, s.start_line, s.start_column, \
    s.end_line, s.end_column FROM symbols s \
    JOIN files f ON f.snapshot_id = s.snapshot_id AND f.id = s.file_id \
    WHERE s.snapshot_id = ?1 \
    AND EXISTS (SELECT 1 FROM fingerprints p WHERE p.symbol_id = s.id)";
/// The fingerprints of all symbols of a snapshot in order of symbol and position: snapshot.
pub const SNAPSHOT_FINGERPRINTS: &str = "SELECT symbol_id, position, hash FROM fingerprints \
    WHERE symbol_id IN (SELECT id FROM symbols WHERE snapshot_id = ?1) \
    ORDER BY symbol_id, position";
/// The label of the symbols of a JSON list: snapshot, list.
pub const SIMILAR_LABELS: &str = "SELECT s.id, s.qualified_name, s.kind, f.path, s.start_line, \
    s.start_column, s.end_line, s.end_column FROM symbols s \
    JOIN files f ON f.snapshot_id = s.snapshot_id AND f.id = s.file_id \
    WHERE s.snapshot_id = ?1 AND s.id IN (SELECT value FROM json_each(?2))";

/// Adds a syntax problem of a file: snapshot, file, ordinal, kind, line, column, detail, snippet.
pub const SYNTAX_PROBLEM_INSERT: &str = "INSERT INTO file_syntax_problems \
    (snapshot_id, file_id, ordinal, kind, start_line, start_column, detail, snippet) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
/// Copies the syntax problems of the carried files of the previous snapshot: previous, new. A file
/// of the new snapshot that was analysed again has its own id and its own rows.
pub const CARRY_SYNTAX_PROBLEMS: &str = "INSERT OR IGNORE INTO file_syntax_problems \
    (snapshot_id, file_id, ordinal, kind, start_line, start_column, detail, snippet) \
    SELECT ?2, p.file_id, p.ordinal, p.kind, p.start_line, p.start_column, p.detail, p.snippet \
    FROM file_syntax_problems p JOIN files f ON f.snapshot_id = ?2 AND f.id = p.file_id \
    WHERE p.snapshot_id = ?1";
/// The syntax problems of a snapshot in the order of the files and of the file: snapshot.
pub const SYNTAX_PROBLEMS: &str = "SELECT file_id, kind, start_line, start_column, detail, snippet \
    FROM file_syntax_problems WHERE snapshot_id = ?1 ORDER BY file_id, ordinal";

/// Removes a carried file that no longer exists: snapshot, path.
pub const FILE_REMOVE: &str = "DELETE FROM files WHERE snapshot_id = ?1 AND path = ?2";
/// Copies the files of the previous snapshot that were not analysed again: previous, new.
pub const CARRY_FILES: &str = "INSERT INTO files \
    (snapshot_id, id, path, language, content_hash, loc, syntax_errors, legacy_text) \
    SELECT ?2, id, path, language, content_hash, loc, syntax_errors, legacy_text FROM files \
    WHERE snapshot_id = ?1 AND path NOT IN (SELECT path FROM files WHERE snapshot_id = ?2)";
/// Number of files, symbols and references of a snapshot: snapshot, number of references of kind
/// `test` that the snapshot holds (counted by `read_models::rebuild`). The references are the sum
/// of the usage counts, which leave out that kind, plus these, as in the view
/// `snapshot_references`, so the read models of the snapshot must be up to date.
pub const TOTALS: &str = "SELECT (SELECT COUNT(*) FROM files WHERE snapshot_id = ?1), \
    (SELECT COUNT(*) FROM symbols WHERE snapshot_id = ?1), \
    (SELECT COALESCE(SUM(usages), 0) FROM usage_counts WHERE snapshot_id = ?1) + ?2";

/// Fills `search_index`: snapshot, kind that is left out.
pub const SEARCH_REBUILD: &str = "INSERT INTO search_index \
    (snapshot_id, symbol_id, name_lower, name, qualified_name, kind, path) \
    SELECT f.snapshot_id, s.id, lower(s.name), s.name, s.qualified_name, s.kind, f.path \
    FROM files f JOIN symbol_rows s ON s.file_id = f.id \
    WHERE f.snapshot_id = ?1 AND s.kind <> ?2 ORDER BY s.id";
/// The ids of the files of a snapshot: snapshot.
pub const FILE_IDS: &str = "SELECT id FROM files WHERE snapshot_id = ?1";
/// The ids of the symbols of a snapshot that the pack marked as tests (ADR 0141): snapshot.
pub const TEST_SYMBOL_IDS: &str = "SELECT s.id FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 WHERE s.is_test <> 0";
/// The ids of the symbols of a snapshot: snapshot.
pub const SYMBOL_IDS: &str = "SELECT s.id FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1";
/// File, target and kind of every reference that is not newer than a snapshot: snapshot. The
/// view `snapshot_references` keeps those whose file and target the snapshot holds; counting
/// them here in one pass over the table is much cheaper than its four lookups per reference, and
/// the same pass counts the references of kind `test`, which the totals add. Read with
/// `IN_FILES_OF_SNAPSHOT` unless the snapshot holds most files of the database.
pub const REFERENCE_TARGETS: &str =
    "SELECT file_id, to_symbol, kind FROM symbol_references WHERE first_snapshot <= ?1";
/// Adds the usage count of a symbol: snapshot, symbol, usages.
pub const USAGE_INSERT: &str =
    "INSERT INTO usage_counts (snapshot_id, symbol_id, usages) VALUES (?1, ?2, ?3)";
/// Fills `type_summary` for one kind: snapshot, kind, LOC metric, complexity metric,
/// maintainability metric.
pub const TYPE_SUMMARY_REBUILD: &str = "INSERT INTO type_summary \
    (snapshot_id, symbol_id, member_count, loc, max_complexity, maintainability) \
    SELECT f.snapshot_id, t.id, COUNT(m.id), MAX(l.value), MAX(c.value), MAX(i.value) \
    FROM files f JOIN symbol_rows t ON t.file_id = f.id AND t.kind = ?2 \
    LEFT JOIN symbol_rows m ON m.parent_id = t.id \
    LEFT JOIN metric_rows c ON c.symbol_id = m.id AND c.kind = ?4 \
    LEFT JOIN metric_rows l ON l.symbol_id = t.id AND l.kind = ?3 \
    LEFT JOIN metric_rows i ON i.symbol_id = t.id AND i.kind = ?5 \
    WHERE f.snapshot_id = ?1 GROUP BY t.id";
/// Names of the symbols of a snapshot: snapshot.
pub const SYMBOL_NAMES: &str = "SELECT s.id, s.qualified_name, \
    (SELECT m.qualified_name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1), \
    (SELECT m.name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1) \
    FROM symbols s WHERE s.snapshot_id = ?1";
/// Names of the symbols of a JSON list of ids: snapshot, ids.
pub const SYMBOL_NAMES_OF: &str = "SELECT s.id, s.qualified_name, \
    (SELECT m.qualified_name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1), \
    (SELECT m.name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1) \
    FROM json_each(?2) j CROSS JOIN symbols s ON s.id = j.value WHERE s.snapshot_id = ?1";
/// The ends of the references of a snapshot, as `REFERENCE_ENDS` but only those that start in
/// one of the given symbols (a JSON list): snapshot, excluded kind, confidence, symbols.
pub const REFERENCE_ENDS_FROM: &str = "SELECT r.from_symbol, r.to_symbol \
    FROM json_each(?4) c CROSS JOIN symbol_references r ON r.from_symbol = c.value \
    CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = r.file_id \
    CROSS JOIN symbol_rows t ON t.id = r.to_symbol \
    CROSS JOIN files tf ON tf.snapshot_id = ?1 AND tf.id = t.file_id \
    WHERE r.first_snapshot <= ?1 AND r.kind <> ?2 AND r.confidence = ?3";
/// Ends of the references of a snapshot that are not of the given kind and have the given
/// confidence: snapshot, excluded kind (`test`), confidence (`certain`). References whose name
/// matches several symbols are no layer edges (issue #464).
pub const REFERENCE_ENDS: &str = "SELECT from_symbol, to_symbol FROM snapshot_references \
    WHERE snapshot_id = ?1 AND kind <> ?2 AND confidence = ?3";
/// The ends of the references of a snapshot with a given confidence, one place after the other
/// (the candidates of one place are adjacent): snapshot, excluded kind, confidence.
pub const PROBABLE_ENDS: &str = "SELECT file_id, start_line, start_column, end_line, end_column, \
    from_symbol, to_symbol FROM snapshot_references \
    WHERE snapshot_id = ?1 AND kind <> ?2 AND confidence = ?3 \
    ORDER BY file_id, start_line, start_column, end_line, end_column, from_symbol, id";
/// The certain references of a snapshot that start in one file, with both ends named:
/// snapshot, excluded kind (`test`), confidence (`certain`), path.
pub const REFERENCE_SITES: &str = "SELECT f.path, a.qualified_name, a.start_line, a.start_column, \
    a.end_line, a.end_column, b.qualified_name FROM snapshot_references r \
    JOIN symbols a ON a.snapshot_id = r.snapshot_id AND a.id = r.from_symbol \
    JOIN files f ON f.snapshot_id = a.snapshot_id AND f.id = a.file_id \
    JOIN symbols b ON b.snapshot_id = r.snapshot_id AND b.id = r.to_symbol \
    WHERE r.snapshot_id = ?1 AND r.kind <> ?2 AND r.confidence = ?3 \
    AND f.path = ?4 \
    ORDER BY a.start_line, a.start_column, r.id";
/// Every reference of the given confidence of a snapshot that is not of kind `test`, with the place of the
/// reference itself (ADR 0104): snapshot, kind to leave out, confidence.
pub const REFERENCE_PLACES: &str = "SELECT f.path, r.start_line, r.start_column, \
    r.end_line, r.end_column, a.qualified_name, b.qualified_name FROM snapshot_references r \
    JOIN symbols a ON a.snapshot_id = r.snapshot_id AND a.id = r.from_symbol \
    JOIN files f ON f.snapshot_id = r.snapshot_id AND f.id = r.file_id \
    JOIN symbols b ON b.snapshot_id = r.snapshot_id AND b.id = r.to_symbol \
    WHERE r.snapshot_id = ?1 AND r.kind <> ?2 AND r.confidence = ?3 \
    ORDER BY f.path, r.start_line, r.start_column, r.end_line, r.end_column, r.from_symbol, r.id";
/// The probable references that level 2 did not check, of every kind, in the order of their
/// places: snapshot, confidence.
pub const AMBIGUOUS_REFERENCES: &str = "SELECT f.path, r.start_line, r.start_column, \
    r.end_line, r.end_column, a.qualified_name, b.qualified_name FROM snapshot_references r \
    JOIN symbols a ON a.snapshot_id = r.snapshot_id AND a.id = r.from_symbol \
    JOIN files f ON f.snapshot_id = r.snapshot_id AND f.id = r.file_id \
    JOIN symbols b ON b.snapshot_id = r.snapshot_id AND b.id = r.to_symbol \
    WHERE r.snapshot_id = ?1 AND r.confidence = ?2 AND r.verified = 0 \
    ORDER BY f.path, r.start_line, r.start_column, r.end_line, r.end_column, b.qualified_name, r.id";
/// The references between two different files, counted per pair: snapshot, test kind, confidence.
pub const FILE_EDGES: &str = "SELECT fa.path, fb.path, COUNT(*) FROM snapshot_references r \
    JOIN files fa ON fa.snapshot_id = r.snapshot_id AND fa.id = r.file_id \
    JOIN symbols b ON b.snapshot_id = r.snapshot_id AND b.id = r.to_symbol \
    JOIN files fb ON fb.snapshot_id = r.snapshot_id AND fb.id = b.file_id \
    WHERE r.snapshot_id = ?1 AND r.kind <> ?2 AND r.confidence = ?3 AND fa.id <> fb.id \
    GROUP BY fa.id, fb.id ORDER BY fa.path, fb.path";
/// The pairs of different files with a certain or a probable reference between them, for the
/// change coupling (ADR 0220): snapshot, test kind, certain, probable.
pub const FILE_LINKS: &str = "SELECT fa.path, fb.path, COUNT(*) FROM snapshot_references r \
    JOIN files fa ON fa.snapshot_id = r.snapshot_id AND fa.id = r.file_id \
    JOIN symbols b ON b.snapshot_id = r.snapshot_id AND b.id = r.to_symbol \
    JOIN files fb ON fb.snapshot_id = r.snapshot_id AND fb.id = b.file_id \
    WHERE r.snapshot_id = ?1 AND r.kind <> ?2 AND r.confidence IN (?3, ?4) AND fa.id <> fb.id \
    GROUP BY fa.id, fb.id ORDER BY fa.path, fb.path";
/// The top-level symbols of every file (no parent, or a namespace or module as parent), without namespaces, modules and the symbol that is named
/// like the file: snapshot, namespace label, module label.
pub const FILE_OWNERS: &str = "SELECT f.path, s.qualified_name FROM files f \
    JOIN symbols s ON s.snapshot_id = f.snapshot_id AND s.file_id = f.id \
    LEFT JOIN symbols p ON p.snapshot_id = s.snapshot_id AND p.id = s.parent_id \
    WHERE f.snapshot_id = ?1 AND s.qualified_name <> f.path AND s.kind NOT IN (?2, ?3) \
    AND (p.id IS NULL OR p.kind IN (?2, ?3)) ORDER BY f.path, s.qualified_name";
/// Adds a layer graph edge: snapshot, from, to, count, violates, in cycle.
pub const EDGE_INSERT: &str = "INSERT INTO layer_graph \
    (snapshot_id, from_layer, to_layer, edge_count, violates_layering, in_cycle) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

/// Usages of a symbol: snapshot, symbol.
pub const USAGES_OF: &str =
    "SELECT usages FROM usage_counts WHERE snapshot_id = ?1 AND symbol_id = ?2";
/// Fuzzy search: snapshot, subsequence pattern, exact text, prefix pattern, substring text,
/// limit. Exact matches come first, then prefix, substring and the rest, shorter names first. The
/// limit is applied before the join with `symbols`, which only the few hits need. Names that
/// are equal are told apart by the row id, which `SEARCH_REBUILD` hands out in symbol id order.
pub const SEARCH: &str = "SELECT i.symbol_id, i.name, i.qualified_name, i.kind, i.path, s.parent_id \
    FROM (SELECT x.rowid AS hit_row, x.name_lower, \
    CASE WHEN x.name_lower = ?3 THEN 0 WHEN x.name_lower LIKE ?4 ESCAPE '\\' THEN 1 \
    WHEN instr(x.name_lower, ?5) > 0 THEN 2 ELSE 3 END AS rank \
    FROM search_index x INDEXED BY search_by_name \
    WHERE x.snapshot_id = ?1 AND x.name_lower LIKE ?2 ESCAPE '\\' \
    ORDER BY rank, length(x.name_lower), x.name_lower, x.rowid LIMIT ?6) h \
    JOIN search_index i ON i.rowid = h.hit_row \
    JOIN symbols s ON s.snapshot_id = i.snapshot_id AND s.id = i.symbol_id \
    ORDER BY h.rank, length(h.name_lower), h.name_lower, i.symbol_id";
/// The symbol search for a query with a dot such as `Money.Of`: the names are ranked as in `SEARCH`
/// by the part after the last dot, and the qualified name must hold the whole query (?7).
pub const SEARCH_QUALIFIED: &str = "SELECT i.symbol_id, i.name, i.qualified_name, i.kind, i.path, s.parent_id \
    FROM (SELECT x.rowid AS hit_row, x.name_lower, \
    CASE WHEN x.name_lower = ?3 THEN 0 WHEN x.name_lower LIKE ?4 ESCAPE '\\' THEN 1 \
    WHEN instr(x.name_lower, ?5) > 0 THEN 2 ELSE 3 END AS rank \
    FROM search_index x INDEXED BY search_by_name \
    WHERE x.snapshot_id = ?1 AND x.name_lower LIKE ?2 ESCAPE '\\' \
    AND instr(lower(x.qualified_name), ?7) > 0 \
    ORDER BY rank, length(x.name_lower), x.name_lower, x.rowid LIMIT ?6) h \
    JOIN search_index i ON i.rowid = h.hit_row \
    JOIN symbols s ON s.snapshot_id = i.snapshot_id AND s.id = i.symbol_id \
    ORDER BY h.rank, length(h.name_lower), h.name_lower, i.symbol_id";
/// The content hash of the file of a snapshot with a path: snapshot, path.
pub const FILE_HASH: &str = "SELECT content_hash FROM files WHERE snapshot_id = ?1 AND path = ?2";
/// The paths of the files of a language in a snapshot: snapshot, language.
pub const LANGUAGE_FILES: &str = "SELECT path FROM files WHERE snapshot_id = ?1 AND language = ?2";
/// Whether a snapshot holds a file with an exact path: snapshot, path.
pub const FILE_EXISTS: &str = "SELECT 1 FROM files WHERE snapshot_id = ?1 AND path = ?2";
/// Fuzzy search over file paths: snapshot, subsequence pattern, substring text, limit. Only files
/// that declare a type count; the first type is the one with the lowest id.
pub const SEARCH_FILES: &str = "SELECT f.path, f.loc, MIN(t.symbol_id) FROM files f \
    JOIN symbol_rows s ON s.file_id = f.id \
    JOIN type_summary t ON t.snapshot_id = f.snapshot_id AND t.symbol_id = s.id \
    WHERE f.snapshot_id = ?1 AND lower(f.path) LIKE ?2 ESCAPE '\\' GROUP BY f.id \
    ORDER BY CASE WHEN instr(lower(f.path), ?3) > 0 THEN 0 ELSE 1 END, length(f.path), f.path \
    LIMIT ?4";
/// Layer graph of a snapshot: snapshot.
pub const EDGES: &str = "SELECT from_layer, to_layer, edge_count, violates_layering, in_cycle \
    FROM layer_graph WHERE snapshot_id = ?1 ORDER BY from_layer, to_layer";
/// Symbols outside a scope (a symbol and everything it contains) that the scope uses: snapshot,
/// scope symbol, whether tests count, label of the test kind.
pub const DEPENDENCIES_OUTGOING: &str = "WITH RECURSIVE scope(id) AS (SELECT ?2 UNION SELECT s.id FROM symbols s \
    JOIN scope c ON s.parent_id = c.id WHERE s.snapshot_id = ?1) \
    SELECT t.id, t.qualified_name, t.kind, f.path, COUNT(*) FROM snapshot_references r \
    JOIN symbols t ON t.snapshot_id = r.snapshot_id AND t.id = r.to_symbol \
    JOIN files f ON f.snapshot_id = t.snapshot_id AND f.id = t.file_id \
    WHERE r.snapshot_id = ?1 AND r.from_symbol IN (SELECT id FROM scope) \
    AND r.to_symbol NOT IN (SELECT id FROM scope) AND (?3 OR r.kind <> ?4) \
    GROUP BY t.id ORDER BY COUNT(*) DESC, t.qualified_name, t.id";
/// Symbols outside a scope (a symbol and everything it contains) that use the scope: snapshot,
/// scope symbol, whether tests count, label of the test kind.
pub const DEPENDENCIES_INCOMING: &str = "WITH RECURSIVE scope(id) AS (SELECT ?2 UNION SELECT s.id FROM symbols s \
    JOIN scope c ON s.parent_id = c.id WHERE s.snapshot_id = ?1) \
    SELECT t.id, t.qualified_name, t.kind, f.path, COUNT(*) FROM snapshot_references r \
    JOIN symbols t ON t.snapshot_id = r.snapshot_id AND t.id = r.from_symbol \
    JOIN files f ON f.snapshot_id = t.snapshot_id AND f.id = t.file_id \
    WHERE r.snapshot_id = ?1 AND r.to_symbol IN (SELECT id FROM scope) \
    AND r.from_symbol NOT IN (SELECT id FROM scope) AND (?3 OR r.kind <> ?4) \
    GROUP BY t.id ORDER BY COUNT(*) DESC, t.qualified_name, t.id";
/// The one-line references of a file in a range of lines: snapshot, path, first line, last line.
pub const SPANS_IN_LINES: &str = "SELECT r.to_symbol, r.start_line, r.start_column, r.end_line, \
    r.end_column FROM snapshot_references r \
    JOIN files f ON f.snapshot_id = r.snapshot_id AND f.id = r.file_id \
    WHERE r.snapshot_id = ?1 AND f.path = ?2 AND r.start_line >= ?3 AND r.start_line <= ?4 \
    AND r.end_line = r.start_line ORDER BY r.start_line, r.start_column, r.id";
/// Summary of one type: snapshot, symbol.
pub const TYPE_SUMMARY: &str = "SELECT member_count, loc, max_complexity, maintainability \
    FROM type_summary WHERE snapshot_id = ?1 AND symbol_id = ?2";

/// Start of the lookup of one symbol with its file path: snapshot. A condition from
/// `SYMBOL_BY_ID` or `SYMBOL_BY_NAME` follows.
pub const SYMBOL_SELECT: &str = "SELECT s.id, s.file_id, s.kind, s.name, s.qualified_name, \
    s.parent_id, s.visibility, s.is_static, s.start_line, s.start_column, s.end_line, \
    s.end_column, s.signature, s.doc, s.origin, s.is_test, s.is_entry, s.min_arguments, s.max_arguments, s.is_extension, s.return_type, s.type_parameters, f.path FROM symbols s \
    JOIN files f ON f.snapshot_id = s.snapshot_id AND f.id = s.file_id \
    WHERE s.snapshot_id = ?1 AND ";
/// Condition of `SYMBOL_SELECT`: symbol id.
pub const SYMBOL_BY_ID: &str = "s.id = ?2";
/// The other symbols of a snapshot with the same qualified name: snapshot id, name, own id.
pub const SYMBOL_SAME_NAME_COUNT: &str = "SELECT COUNT(*) FROM symbols \
    WHERE snapshot_id = ?1 AND qualified_name = ?2 AND id <> ?3";
/// Id and kind of the symbols with any of the qualified names in a JSON list, lowest id first:
/// snapshot, names.
pub const SYMBOLS_BY_NAMES: &str = "SELECT s.qualified_name, s.id, s.kind FROM symbols s \
    WHERE s.snapshot_id = ?1 AND s.qualified_name IN (SELECT value FROM json_each(?2)) \
    ORDER BY s.id";
/// Id and first line of the symbols with any of the ids in a JSON list: snapshot, ids.
pub const SYMBOL_START_LINES: &str = "SELECT s.id, s.start_line FROM json_each(?2) j \
    CROSS JOIN symbol_rows s ON s.id = CAST(j.value AS INTEGER) \
    CROSS JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1";
/// Condition of `SYMBOL_SELECT`: qualified name; the lowest id wins.
pub const SYMBOL_BY_NAME: &str = "s.qualified_name = ?2 ORDER BY s.id LIMIT 1";
/// Condition of `SYMBOL_SELECT`: the symbols of the file with this path (`?2`), in the order of
/// their start.
pub const SYMBOL_IN_FILE: &str = "f.path = ?2 ORDER BY s.start_line, s.start_column, s.id";
/// Condition of `SYMBOL_SELECT`: every symbol with this qualified name (`?2`), in the order of
/// their ids, at most `?3`.
pub const SYMBOLS_NAMED: &str = "s.qualified_name = ?2 ORDER BY s.id LIMIT ?3";
/// The paths of the files whose path ends with a text (`?2`), compared as text and never as a
/// pattern (ADR 0311): snapshot, tail, tail in lower case, whether case is ignored, limit.
pub const FILES_ENDING_WITH: &str = "SELECT path FROM files WHERE snapshot_id = ?1 AND \
    CASE WHEN ?4 = 0 THEN substr(path, -length(?2)) = ?2 \
    ELSE lower(substr(path, -length(?2))) = ?3 END ORDER BY path LIMIT ?5";
/// The ids of the symbols of the file with a path: snapshot, path.
pub const SYMBOL_IDS_IN_FILE: &str = "SELECT s.id FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id WHERE f.snapshot_id = ?1 AND f.path = ?2 ORDER BY s.id";
/// Condition of `SYMBOL_SELECT`: every symbol of the snapshot, in id order.
pub const SYMBOL_ALL: &str = "1 = 1 ORDER BY s.id";
/// The stored references that are not newer than a snapshot, in id order: snapshot. The caller
/// keeps those whose file and target the snapshot holds, which is what the view
/// `snapshot_references` does with four lookups per reference.
pub const REFERENCES_OF_SNAPSHOT: &str = "SELECT id, from_symbol, to_symbol, file_id, start_line, \
    start_column, end_line, end_column, kind, confidence, verified FROM symbol_references \
    WHERE first_snapshot <= ?1";
/// The types of a snapshot with their qualified names: snapshot, the kinds as a JSON list. The `+`
/// keeps the index on the kind out of it, like `OUTLINE_OF_KINDS`.
pub const TYPE_NAMES: &str = "SELECT s.id, s.qualified_name FROM symbols s \
    WHERE s.snapshot_id = ?1 AND +s.kind IN (SELECT value FROM json_each(?2))";
/// The members of a snapshot that a type may own and whose parent is no type: id, simple name,
/// qualified name:
/// snapshot, the kinds as a JSON list, the kinds of types as a JSON list.
pub const MEMBER_CANDIDATES: &str = "SELECT s.id, s.name, s.qualified_name \
    FROM symbols s LEFT JOIN symbol_rows p ON p.id = s.parent_id \
    WHERE s.snapshot_id = ?1 AND +s.kind IN (SELECT value FROM json_each(?2)) \
    AND (p.kind IS NULL OR p.kind NOT IN (SELECT value FROM json_each(?3)))";
/// Counts again the members and the highest complexity of the types that members were linked to,
/// in `type_summary` (which reads the shared rows and so misses them): snapshot, complexity metric.
pub const TYPE_SUMMARY_LINKED: &str = "UPDATE type_summary SET \
    member_count = (SELECT COUNT(*) FROM symbols m WHERE m.snapshot_id = type_summary.snapshot_id \
        AND m.parent_id = type_summary.symbol_id), \
    max_complexity = (SELECT MAX(c.value) FROM symbols m \
        JOIN metric_rows c ON c.symbol_id = m.id AND c.kind = ?2 \
        WHERE m.snapshot_id = type_summary.snapshot_id AND m.parent_id = type_summary.symbol_id) \
    WHERE snapshot_id = ?1 AND symbol_id IN \
        (SELECT parent_id FROM member_links WHERE snapshot_id = ?1)";
/// Forgets the links of a snapshot: snapshot.
pub const MEMBER_LINKS_DELETE: &str = "DELETE FROM member_links WHERE snapshot_id = ?1";
/// Links a member to the type it is written apart from: snapshot, symbol, type.
pub const MEMBER_LINK_INSERT: &str =
    "INSERT OR REPLACE INTO member_links (snapshot_id, symbol_id, parent_id) VALUES (?1, ?2, ?3)";
/// Direct members of a symbol: snapshot, symbol.
pub const MEMBERS_OF: &str =
    "SELECT id, name, kind FROM symbols WHERE snapshot_id = ?1 AND parent_id = ?2 ORDER BY id";
/// Metrics of a symbol: snapshot, symbol.
pub const METRICS_OF: &str =
    "SELECT kind, value FROM metrics WHERE snapshot_id = ?1 AND symbol_id = ?2 ORDER BY kind";
/// Whether a snapshot is stored: snapshot.
pub const SNAPSHOT_EXISTS: &str = "SELECT COUNT(*) FROM snapshots WHERE id = ?1";

/// Ids of all registered projects in registration order.
pub const PROJECT_IDS: &str = "SELECT id FROM projects ORDER BY id";
/// Languages of a snapshot with files and lines of code, most lines first: snapshot.
pub const LANGUAGE_SHARES: &str = "SELECT language, COUNT(*), COALESCE(SUM(loc), 0) FROM files \
    WHERE snapshot_id = ?1 GROUP BY language ORDER BY SUM(loc) DESC, language";
/// Symbols of a snapshot by the language of their file, in one pass over the symbols: snapshot.
pub const LANGUAGE_SYMBOLS: &str = "SELECT f.language, COUNT(*) FROM symbol_rows s \
    JOIN files f ON s.file_id = f.id WHERE f.snapshot_id = ?1 GROUP BY f.language";
/// The files of a snapshot that were read with syntax errors, in the order of their paths, each with
/// the qualified name and kind of its first symbol that is not of the kinds in the JSON list (the
/// explorer opens namespaces and modules as rows of its tree, not as a symbol): snapshot, the kinds
/// to skip as a JSON list.
pub const SYNTAX_ERROR_FILES: &str = "SELECT f.id, f.path, f.language, f.loc, s.id, s.qualified_name, s.kind \
    FROM files f LEFT JOIN symbol_rows s ON s.id = (SELECT c.id FROM symbol_rows c \
    WHERE c.file_id = f.id AND c.kind NOT IN (SELECT value FROM json_each(?2)) \
    ORDER BY c.start_line, c.id LIMIT 1) \
    WHERE f.snapshot_id = ?1 AND f.syntax_errors = 1 ORDER BY f.path";
/// The room of every table and index of the file in bytes, the largest first, read from the pages
/// of the file (`dbstat`): name, kind, table, bytes, unused bytes, cells.
pub const DATABASE_SIZES: &str = "SELECT d.name, COALESCE(s.type, 'table'), \
    COALESCE(s.tbl_name, d.name), SUM(d.pgsize), SUM(d.unused), SUM(d.ncell) \
    FROM dbstat d LEFT JOIN sqlite_master s ON s.name = d.name \
    GROUP BY d.name ORDER BY SUM(d.pgsize) DESC, d.name";
/// Number of types of a snapshot: snapshot.
pub const TYPE_COUNT: &str = "SELECT COUNT(*) FROM type_summary WHERE snapshot_id = ?1";

/// Namespaces, modules and types of some kinds with their member count: snapshot, the kinds as a
/// JSON list. The `+` keeps the index on the kind out of it: that index holds the symbols of
/// every project, so a small project next to a large one would read all of the large one's
/// symbols of those kinds. Without it the rows are read through the files of the snapshot, in
/// one pass for all kinds. The members are counted on the rows themselves through the index on
/// the parent, plus the links of members written apart from their type (migration 0046): through
/// the view `symbols` the count walks the files of the snapshot for every node, which took
/// minutes for a project of thousands of types (the explorer opened slowly).
pub const OUTLINE_OF_KINDS: &str = "SELECT s.kind, s.id, s.name, s.qualified_name, s.parent_id, \
    (SELECT COUNT(*) FROM symbol_rows m WHERE m.parent_id = s.id AND m.id NOT IN \
        (SELECT l.symbol_id FROM member_links l WHERE l.snapshot_id = s.snapshot_id)) + \
    (SELECT COUNT(*) FROM member_links l WHERE l.snapshot_id = s.snapshot_id \
        AND l.parent_id = s.id), \
    (SELECT f.language FROM files f WHERE f.snapshot_id = s.snapshot_id AND f.id = s.file_id), \
    (SELECT f.path FROM files f WHERE f.snapshot_id = s.snapshot_id AND f.id = s.file_id), \
    (SELECT m.qualified_name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1), \
    (SELECT m.name FROM symbol_rows m WHERE s.kind = 'module' AND m.parent_id = s.id \
        ORDER BY m.id LIMIT 1) \
    FROM symbols s WHERE s.snapshot_id = ?1 AND +s.kind IN (SELECT value FROM json_each(?2))";
/// The facts of every symbol of a snapshot that a bridge rule matches on (ADR 0126): id, language,
/// path, qualified name. The symbols of all projects share one table, so the file is read for each
/// symbol of the snapshot, like the outline does.
pub const BRIDGE_SYMBOLS: &str = "SELECT s.id, \
    (SELECT f.language FROM files f WHERE f.snapshot_id = s.snapshot_id AND f.id = s.file_id), \
    (SELECT f.path FROM files f WHERE f.snapshot_id = s.snapshot_id AND f.id = s.file_id), \
    s.qualified_name FROM symbols s WHERE s.snapshot_id = ?1";
/// The language of a file: snapshot, file id.
pub const FILE_LANGUAGE: &str = "SELECT language FROM files WHERE snapshot_id = ?1 AND id = ?2";
/// Member table of a symbol: snapshot, symbol, complexity metric.
pub const MEMBER_ROWS: &str = "SELECT s.id, s.name, s.kind, s.visibility, s.signature, \
    s.start_line, s.end_line, s.qualified_name, \
    (SELECT x.value FROM metrics x WHERE x.snapshot_id = s.snapshot_id AND x.symbol_id = s.id \
        AND x.kind = ?3), \
    COALESCE((SELECT u.usages FROM usage_counts u WHERE u.snapshot_id = s.snapshot_id \
        AND u.symbol_id = s.id), 0) \
    FROM symbols s WHERE s.snapshot_id = ?1 AND s.parent_id = ?2 ORDER BY s.start_line, s.start_column, s.id";

/// The consent of a project: project id; yields enabled and confirmed, where confirmed holds only
/// while the project still has the source it had at the confirmation, and no other source in
/// between (the counter, ADR 0203).
pub const CONSENT_BY_PROJECT: &str = "SELECT c.enabled, \
    c.confirmed AND c.source_kind = p.source_kind AND c.location = p.location AND c.branch = p.branch \
    AND c.source_generation = p.source_generation \
    FROM level2_consent c JOIN projects p ON p.id = c.project_id WHERE c.project_id = ?1";
/// Replaces the consent of a project and binds it to the current source: project id, enabled,
/// confirmed. Inserts nothing for a project that does not exist.
pub const CONSENT_UPSERT: &str = "INSERT INTO level2_consent \
    (project_id, enabled, confirmed, source_kind, location, branch, source_generation) \
    SELECT id, ?2, ?3, source_kind, location, branch, source_generation FROM projects WHERE id = ?1 \
    ON CONFLICT (project_id) DO UPDATE SET enabled = excluded.enabled, \
    confirmed = excluded.confirmed, source_kind = excluded.source_kind, \
    location = excluded.location, branch = excluded.branch, \
    source_generation = excluded.source_generation";
/// The container choice of a project: project id; yields engine and root release, only while the
/// project still has the source it had when the owner wrote the choice.
pub const CONTAINER_BY_PROJECT: &str = "SELECT c.engine, c.root_release \
    FROM level2_container c JOIN projects p ON p.id = c.project_id \
    WHERE c.project_id = ?1 AND c.source_kind = p.source_kind AND c.location = p.location \
    AND c.branch = p.branch AND c.source_generation = p.source_generation";
/// Replaces the container choice of a project and binds it to the current source: project id,
/// engine, root release. Inserts nothing for a project that does not exist.
pub const CONTAINER_UPSERT: &str = "INSERT INTO level2_container \
    (project_id, engine, root_release, source_kind, location, branch, source_generation) \
    SELECT id, ?2, ?3, source_kind, location, branch, source_generation FROM projects WHERE id = ?1 \
    ON CONFLICT (project_id) DO UPDATE SET engine = excluded.engine, \
    root_release = excluded.root_release, source_kind = excluded.source_kind, \
    location = excluded.location, branch = excluded.branch, \
    source_generation = excluded.source_generation";
/// Removes the container choice of a project: project id.
pub const CONTAINER_DELETE: &str = "DELETE FROM level2_container WHERE project_id = ?1";
/// The languages a project leaves out: project id.
pub const SCOPE_LANGUAGES: &str =
    "SELECT language FROM scope_languages WHERE project_id = ?1 ORDER BY language";
/// The folders a project leaves out: project id.
pub const SCOPE_FOLDERS: &str =
    "SELECT folder FROM scope_folders WHERE project_id = ?1 ORDER BY folder";
/// Forgets the languages a project leaves out: project id.
pub const SCOPE_LANGUAGES_DELETE: &str = "DELETE FROM scope_languages WHERE project_id = ?1";
/// Makes sure the project has its salt for author keys (ADR 0263).
pub const GIT_SALT_ENSURE: &str =
    "INSERT OR IGNORE INTO git_salt (id, salt) VALUES (1, randomblob(32))";
/// Erases the stored names of the authors (ADR 0263).
pub const GIT_NAMES_ERASE: &str = "UPDATE git_authors SET display_name = NULL";
/// The number of stored commits.
pub const GIT_COMMIT_COUNT: &str = "SELECT COUNT(*) FROM git_commits";
/// The number of stored commits that name no ticket.
pub const GIT_COMMITS_WITHOUT_TICKET: &str = "SELECT COUNT(*) FROM git_commits c WHERE NOT EXISTS (SELECT 1 FROM git_tickets t WHERE t.commit_hash = c.hash)";
/// The number of stored authors.
pub const GIT_AUTHOR_COUNT: &str = "SELECT COUNT(*) FROM git_authors";
/// Deletes everything the Git history stored; the order keeps the foreign keys satisfied.
pub const GIT_HISTORY_DELETE: [&str; 9] = [
    "DELETE FROM git_knowledge_persons",
    "DELETE FROM git_knowledge_modules",
    "DELETE FROM git_knowledge_state",
    "DELETE FROM git_blame_hunks",
    "DELETE FROM git_blame_files",
    "DELETE FROM git_tickets",
    "DELETE FROM git_file_changes",
    "DELETE FROM git_commits",
    "DELETE FROM git_authors",
];
/// The salt of the project (ADR 0263).
pub const GIT_SALT_SELECT: &str = "SELECT salt FROM git_salt WHERE id = 1";
/// Adds an author who is not stored yet: key, pseudonym, name (null if names are not kept).
pub const GIT_AUTHOR_INSERT: &str =
    "INSERT OR IGNORE INTO git_authors (key, pseudonym, display_name) VALUES (?1, ?2, ?3)";
/// Gives a stored author the name, if there is none: key, name.
pub const GIT_AUTHOR_NAME_FILL: &str =
    "UPDATE git_authors SET display_name = ?2 WHERE key = ?1 AND display_name IS NULL";
/// The key of the author who has a pseudonym: pseudonym.
pub const GIT_AUTHOR_BY_PSEUDONYM: &str = "SELECT key FROM git_authors WHERE pseudonym = ?1";
/// Adds a commit that is not stored yet: hash, time, author key, subject.
pub const GIT_COMMIT_INSERT: &str = "INSERT OR IGNORE INTO git_commits (hash, committed, author_key, subject) VALUES (?1, ?2, ?3, ?4)";
/// Adds a file a commit changed; the line counts are not read yet and stay 0: hash, path.
pub const GIT_CHANGE_INSERT: &str = "INSERT OR IGNORE INTO git_file_changes (commit_hash, path, added, removed, ranges) VALUES (?1, ?2, ?3, ?4, ?5)";
/// Stores a ticket number of a commit and the pattern that found it; a number stands once for a
/// commit: hash, ticket, pattern.
pub const GIT_TICKET_INSERT: &str =
    "INSERT OR IGNORE INTO git_tickets (commit_hash, ticket, pattern) VALUES (?1, ?2, ?3)";
/// The ticket patterns and the link template of the project.
pub const GIT_TICKET_SETTINGS_SELECT: &str =
    "SELECT patterns, link FROM git_ticket_settings WHERE id = 1";
/// Stores the ticket patterns and the link template: patterns, link.
pub const GIT_TICKET_SETTINGS_UPSERT: &str = "INSERT INTO git_ticket_settings (id, patterns, link) VALUES (1, ?1, ?2) ON CONFLICT (id) DO UPDATE SET patterns = excluded.patterns, link = excluded.link";
/// Every stored commit with its subject, for the new reading of the tickets.
pub const GIT_COMMIT_SUBJECTS: &str = "SELECT hash, subject FROM git_commits";
/// Forgets the tickets of all commits before they are read anew.
pub const GIT_TICKETS_DELETE: &str = "DELETE FROM git_tickets";
/// The number a project chose for a setting: key.
pub const PROJECT_SETTING_SELECT: &str = "SELECT value FROM project_settings WHERE key = ?1";
/// Sets a setting of the project: key, value.
pub const PROJECT_SETTING_UPSERT: &str = "INSERT INTO project_settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value";
/// Forgets a setting of the project: key.
pub const PROJECT_SETTING_DELETE: &str = "DELETE FROM project_settings WHERE key = ?1";
/// Forgets the folders a project leaves out: project id.
pub const SCOPE_FOLDERS_DELETE: &str = "DELETE FROM scope_folders WHERE project_id = ?1";
/// Adds a language that a project leaves out: project id, language.
pub const SCOPE_LANGUAGE_INSERT: &str =
    "INSERT INTO scope_languages (project_id, language) VALUES (?1, ?2)";
/// Adds a folder that a project leaves out: project id, folder.
pub const SCOPE_FOLDER_INSERT: &str =
    "INSERT INTO scope_folders (project_id, folder) VALUES (?1, ?2)";
/// Removes the report of a project (its findings go with it): project id.
pub const TOOL_REPORT_DELETE: &str = "DELETE FROM tool_reports WHERE project_id = ?1";
/// Adds the report header: project id, time of the check.
pub const TOOL_REPORT_INSERT: &str =
    "INSERT INTO tool_reports (project_id, checked_at) VALUES (?1, ?2)";
/// Adds one finding: project id, position, language, tool, role, state, found, required, purpose
/// key, install key.
pub const TOOL_FINDING_INSERT: &str = "INSERT INTO tool_findings \
    (project_id, position, language, tool, role, state, found, required, purpose_key, install_key) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";
/// The time of the report of a project: project id.
pub const TOOL_REPORT_TIME: &str = "SELECT checked_at FROM tool_reports WHERE project_id = ?1";
/// The findings of a project in order: project id.
pub const TOOL_FINDINGS: &str = "SELECT language, tool, role, state, found, required, purpose_key, \
    install_key FROM tool_findings WHERE project_id = ?1 ORDER BY position";

/// Records the naming rules of the packs a snapshot was scanned with.
pub const SNAPSHOT_NAMING_SET: &str = "UPDATE snapshots SET naming_rules = ?1 WHERE id = ?2";
/// The naming rules of one snapshot; no row without the snapshot, `NULL` for one from before the
/// record existed: snapshot.
pub const SNAPSHOT_NAMING_OF: &str = "SELECT naming_rules FROM snapshots WHERE id = ?1";
/// The symbols of a snapshot that take part in a comparison, with the file that declares them: snapshot,
/// JSON list of kind labels, origin of level 1. Only symbols of level 1, so a scan with level 2
/// against one without shows no false change; in the order of the ids.
pub const COMPARISON_FACTS: &str = "SELECT s.id, s.kind, s.qualified_name, s.signature, \
    s.visibility, f.path, s.content_hash \
    FROM symbol_rows s CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = s.file_id \
    WHERE s.origin = ?3 AND +s.kind IN (SELECT value FROM json_each(?2)) ORDER BY s.id";
/// The measured values of the comparable objects of a snapshot, one row per object and metric, in
/// the order of the object (ADR 0114): snapshot, kinds as a JSON list, origin.
pub const METRIC_FACTS: &str = "SELECT s.id, s.kind, s.qualified_name, s.signature, f.path, \
    m.kind, m.value \
    FROM metrics m CROSS JOIN symbol_rows s ON s.id = m.symbol_id \
    CROSS JOIN files f ON f.snapshot_id = ?1 AND f.id = s.file_id \
    WHERE m.snapshot_id = ?1 AND s.origin = ?3 AND +s.kind IN (SELECT value FROM json_each(?2)) \
    ORDER BY s.id, m.kind";
/// The version of the program that made the newest scan of a project (`NULL` before it was kept).
pub const SCAN_LOG_LATEST_VERSION: &str = "SELECT l.program_version FROM scan_log l JOIN snapshots s ON s.id = l.snapshot_id WHERE s.project_id = ?1 AND s.base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1) ORDER BY l.id DESC LIMIT 1";
/// The naming rules of the newest snapshot of a project; no row without a snapshot, `NULL` for one
/// from before the record existed.
pub const SNAPSHOT_NAMING_LATEST: &str = "SELECT naming_rules FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1) ORDER BY id DESC LIMIT 1";

/// Records the parse time of one language of a snapshot: snapshot, language, microseconds.
pub const PARSE_TIME_INSERT: &str =
    "INSERT INTO parse_times (snapshot_id, language, micros) VALUES (?1, ?2, ?3)";
/// Copies the parse times of the previous snapshot to the new one: previous, new.
pub const PARSE_TIME_CARRY: &str = "INSERT INTO parse_times (snapshot_id, language, micros) \
    SELECT ?2, language, micros FROM parse_times WHERE snapshot_id = ?1";
/// The parse times of a snapshot: snapshot.
pub const PARSE_TIMES: &str = "SELECT language, micros FROM parse_times WHERE snapshot_id = ?1";

/// Records one warning of a snapshot: snapshot, code, count.
pub const WARNING_INSERT: &str =
    "INSERT INTO snapshot_warnings (snapshot_id, code, count) VALUES (?1, ?2, ?3)";
/// Removes the warning of one code of a snapshot: snapshot, code.
pub const WARNING_DELETE: &str =
    "DELETE FROM snapshot_warnings WHERE snapshot_id = ?1 AND code = ?2";
/// How many places of a snapshot have several probable references that level 2 did not check
/// (`RES-301`): snapshot, confidence. One place is one file and range.
pub const AMBIGUOUS_PLACES_COUNT: &str = "SELECT COUNT(*) FROM (SELECT 1 FROM snapshot_references \
    WHERE snapshot_id = ?1 AND confidence = ?2 AND verified = 0 \
    GROUP BY file_id, start_line, start_column, end_line, end_column HAVING COUNT(*) > 1)";
/// The warnings of a snapshot: snapshot.
pub const WARNINGS: &str =
    "SELECT code, count FROM snapshot_warnings WHERE snapshot_id = ?1 ORDER BY code";

/// Records a file the scan left out for good: snapshot, path, language, content hash, code.
pub const SKIPPED_FILE_INSERT: &str = "INSERT INTO snapshot_skipped_files \
    (snapshot_id, path, language, content_hash, code) VALUES (?1, ?2, ?3, ?4, ?5)";
/// The files a snapshot's scan left out for good, as path, language, content hash and code:
/// snapshot.
pub const SKIPPED_FILES: &str = "SELECT path, language, content_hash, code \
    FROM snapshot_skipped_files WHERE snapshot_id = ?1 ORDER BY path";
/// Records one file that a scan left out: snapshot, path, code, whether the snapshot kept it.
pub const LEFT_OUT_INSERT: &str =
    "INSERT INTO snapshot_left_out (snapshot_id, path, code, kept) VALUES (?1, ?2, ?3, ?4)";
/// The files a scan left out, in the order of their paths: snapshot.
pub const LEFT_OUT: &str =
    "SELECT path, code, kept FROM snapshot_left_out WHERE snapshot_id = ?1 ORDER BY path";

/// Adds a name as written: file, from, start line and column, end line and column, kind, target,
/// receiver kind, receiver name, number of arguments, number of type arguments.
pub const PENDING_INSERT: &str = "INSERT INTO pending_references (file_id, from_symbol, \
    start_line, start_column, end_line, end_column, kind, target, receiver_kind, receiver_name, \
    arguments, type_arguments) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
/// The base lists of the files of a snapshot: snapshot. The kinds are written out so that the
/// partial index `pending_references_bases` serves the query.
pub const PENDING_BASES: &str = "SELECT file_id, from_symbol, start_line, start_column, end_line, \
    end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE kind IN ('inherit', 'implement') AND file_id IN \
    (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// The imports of some files of a snapshot: snapshot, JSON list of file ids, import label.
pub const PENDING_IMPORTS_OF: &str = "SELECT file_id, from_symbol, start_line, start_column, \
    end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE file_id IN (SELECT value FROM json_each(?2)) AND kind = ?3 AND file_id IN \
    (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// The names written inside some symbols of some files of a snapshot: snapshot, JSON list of file
/// ids, JSON list of symbol ids.
pub const PENDING_OF_CALLERS: &str = "SELECT file_id, from_symbol, start_line, start_column, \
    end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE file_id IN (SELECT value FROM json_each(?2)) \
    AND from_symbol IN (SELECT value FROM json_each(?3)) AND file_id IN \
    (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// The names of a snapshot, imports excepted, whose target or named receiver is one of some simple
/// names: snapshot, names joined by the unit separator, import label, the unit separator.
pub const PENDING_TARGETING: &str = "SELECT file_id, from_symbol, start_line, start_column, \
    end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE kind <> ?3 AND (instr(?2, ?4 || target || ?4) > 0 \
    OR instr(?2, ?4 || receiver_name || ?4) > 0) AND file_id IN \
    (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// The imports of a snapshot whose target is one of some qualified names: snapshot, names joined by
/// the unit separator, import label, the unit separator.
pub const PENDING_IMPORTS_TARGETING: &str = "SELECT file_id, from_symbol, start_line, \
    start_column, end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments \
    FROM pending_references WHERE kind = ?3 AND instr(?2, ?4 || target || ?4) > 0 \
    AND file_id IN (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// All names of some files of a snapshot: snapshot, JSON list of file ids.
pub const PENDING_OF_FILES: &str = "SELECT file_id, from_symbol, start_line, start_column, \
    end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE file_id IN (SELECT value FROM json_each(?2)) AND file_id IN \
    (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// All names of the files of a snapshot: snapshot.
pub const PENDING_OF_SNAPSHOT: &str = "SELECT file_id, from_symbol, start_line, start_column, \
    end_line, end_column, kind, target, receiver_kind, receiver_name, arguments, type_arguments FROM pending_references \
    WHERE file_id IN (SELECT id FROM files WHERE snapshot_id = ?1) ORDER BY rowid";
/// Marks a snapshot as one that holds the names as written: snapshot.
pub const SNAPSHOT_NAMES_SET: &str = "UPDATE snapshots SET names_stored = 1 WHERE id = ?1";
/// Whether the snapshot holds the names as written: snapshot.
pub const SNAPSHOT_NAMES_STORED: &str = "SELECT names_stored FROM snapshots WHERE id = ?1";
/// Records how many places of a snapshot match several symbols, `NULL` for unknown: count,
/// snapshot.
pub const SNAPSHOT_AMBIGUOUS_SET: &str = "UPDATE snapshots SET ambiguous_places = ?1 WHERE id = ?2";
/// The program version of the scan that wrote a snapshot (its oldest row of the log): snapshot.
pub const SNAPSHOT_WRITER_VERSION: &str =
    "SELECT program_version FROM scan_log WHERE snapshot_id = ?1 ORDER BY id LIMIT 1";
/// How many places of the snapshot match several symbols, `NULL` if not known: snapshot.
pub const SNAPSHOT_AMBIGUOUS: &str = "SELECT ambiguous_places FROM snapshots WHERE id = ?1";
/// The references that point at some symbols, in the column order of `REFERENCES_OF_SNAPSHOT`:
/// snapshot, JSON list of symbol ids.
pub const REFERENCES_TO: &str = "SELECT id, from_symbol, to_symbol, file_id, start_line, \
    start_column, end_line, end_column, kind, confidence, verified FROM symbol_references \
    WHERE first_snapshot <= ?1 AND to_symbol IN (SELECT value FROM json_each(?2))";
/// The references that start in some symbols, in the column order of `REFERENCES_OF_SNAPSHOT`:
/// snapshot, JSON list of symbol ids.
pub const REFERENCES_FROM: &str = "SELECT id, from_symbol, to_symbol, file_id, start_line, \
    start_column, end_line, end_column, kind, confidence, verified FROM symbol_references \
    WHERE first_snapshot <= ?1 AND from_symbol IN (SELECT value FROM json_each(?2))";
/// The references that stand in some files, in the column order of `REFERENCES_OF_SNAPSHOT`:
/// snapshot, JSON list of file ids.
pub const REFERENCES_IN: &str = "SELECT id, from_symbol, to_symbol, file_id, start_line, \
    start_column, end_line, end_column, kind, confidence, verified FROM symbol_references \
    WHERE first_snapshot <= ?1 AND file_id IN (SELECT value FROM json_each(?2))";
/// File and target of every verified reference that is not newer than a snapshot: snapshot.
pub const VERIFIED_REFERENCE_FILES: &str = "SELECT DISTINCT file_id, to_symbol \
    FROM symbol_references WHERE verified = 1 AND first_snapshot <= ?1";
/// File, start and target of every reference that is not newer than a snapshot and not of the
/// given kind: snapshot, excluded kind (`test`).
pub const REFERENCE_PAIRS: &str = "SELECT file_id, from_symbol, to_symbol FROM symbol_references \
    WHERE first_snapshot <= ?1 AND kind <> ?2";
/// Removes a reference that the new snapshot does not contain: id.
pub const REFERENCE_DELETE: &str = "DELETE FROM symbol_references WHERE id = ?1";

/// Whether the newest snapshot of the project holds a symbol: project, kind, qualified name.
pub const ANNOTATION_TARGET_EXISTS: &str = "SELECT COUNT(*) FROM symbols WHERE snapshot_id = \
    (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0 AND NOT EXISTS (SELECT 1 FROM projects p WHERE p.id = ?1 AND p.removing = 1)) AND +kind = ?2 AND qualified_name = ?3";
/// The number of annotations of a kind on a symbol other than the given one: project, target kind,
/// name, parameters, annotation kind, annotation id (0 for a new one).
pub const ANNOTATION_KIND_COUNT: &str = "SELECT COUNT(*) FROM annotation WHERE project_id = ?1 \
    AND target_kind = ?2 AND target_name = ?3 AND target_params = ?4 AND kind = ?5 AND id <> ?6";
/// Adds an annotation: project, target kind, name, parameters, kind, title, text, status, due,
/// assignee, author, created, updated, origin.
pub const ANNOTATION_INSERT: &str = "INSERT INTO annotation (project_id, target_kind, target_name, \
    target_params, kind, title, text, status, due, assignee, author, created, updated, origin) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";
/// One annotation: id.
pub const ANNOTATION_BY_ID: &str = "SELECT id, project_id, target_kind, target_name, target_params, kind, title, text, status, \
    due, assignee, author, created, updated, without_target, origin \
    FROM annotation WHERE id = ?1";
/// Replaces target and content of an annotation: id, target kind, name, parameters, title, text,
/// status, due, assignee, updated, without target.
pub const ANNOTATION_UPDATE: &str = "UPDATE annotation SET target_kind = ?2, target_name = ?3, \
    target_params = ?4, title = ?5, text = ?6, status = ?7, due = ?8, assignee = ?9, updated = ?10, \
    without_target = ?11 WHERE id = ?1";
/// Whether the project has an annotation at all: project.
pub const ANNOTATION_ANY: &str = "SELECT EXISTS (SELECT 1 FROM annotation WHERE project_id = ?1)";
/// Marks the annotations of a project whose symbol the snapshot lacks: project, snapshot.
pub const ANNOTATION_LOSE_TARGET: &str = "UPDATE annotation SET without_target = 1 \
    WHERE project_id = ?1 AND without_target = 0 AND NOT EXISTS \
    (SELECT 1 FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?2 \
     WHERE s.qualified_name = annotation.target_name AND +s.kind = annotation.target_kind)";
/// Unmarks the annotations of a project whose symbol the snapshot has: project, snapshot.
pub const ANNOTATION_FIND_TARGET: &str = "UPDATE annotation SET without_target = 0, \
    accepted_loss = NULL, accepted_closest = NULL \
    WHERE project_id = ?1 AND without_target = 1 AND EXISTS \
    (SELECT 1 FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?2 \
     WHERE s.qualified_name = annotation.target_name AND +s.kind = annotation.target_kind)";
/// Remembers the loss the user dismissed: id, kind of the alert, closest symbol or null.
pub const ANNOTATION_ACCEPT_LOSS: &str =
    "UPDATE annotation SET accepted_loss = ?2, accepted_closest = ?3 WHERE id = ?1";
/// Forgets the accepted loss of an annotation: id.
pub const ANNOTATION_FORGET_LOSS: &str =
    "UPDATE annotation SET accepted_loss = NULL, accepted_closest = NULL WHERE id = ?1";
/// The accepted losses of a project: project.
pub const ANNOTATION_ACCEPTED_LOSSES: &str = "SELECT id, accepted_loss, accepted_closest \
    FROM annotation WHERE project_id = ?1 AND accepted_loss IS NOT NULL ORDER BY id";
/// Deletes an annotation with its baseline and alerts: id.
pub const ANNOTATION_DELETE: &str = "DELETE FROM annotation WHERE id = ?1";
/// The annotations of a project, optionally of one kind: project, kind or null.
pub const ANNOTATIONS_OF_PROJECT: &str = "SELECT id, project_id, target_kind, target_name, target_params, kind, title, text, status, \
    due, assignee, author, created, updated, without_target, origin \
    FROM annotation WHERE project_id = ?1 AND (?2 IS NULL OR kind = ?2) ORDER BY id";
/// The annotations of one symbol, optionally of one kind: project, kind or null, target kind, name,
/// parameters.
pub const ANNOTATIONS_OF_TARGET: &str = "SELECT id, project_id, target_kind, target_name, target_params, kind, title, text, status, \
    due, assignee, author, created, updated, without_target, origin \
    FROM annotation WHERE project_id = ?1 AND (?2 IS NULL OR kind = ?2) AND target_name = ?4 \
     AND target_kind = ?3 AND target_params = ?5 ORDER BY id";
/// The kind of an annotation: id.
pub const ANNOTATION_KIND: &str = "SELECT kind FROM annotation WHERE id = ?1";
/// The baseline of an annotation: annotation id.
pub const BASELINE_BY_ANNOTATION: &str = "SELECT content_hash, signature_hash, loc, cc \
    FROM annotation_baseline WHERE annotation_id = ?1";
/// Replaces the baseline of an annotation: annotation id, content hash, signature hash, loc, cc.
pub const BASELINE_UPSERT: &str = "INSERT INTO annotation_baseline \
    (annotation_id, content_hash, signature_hash, loc, cc) VALUES (?1, ?2, ?3, ?4, ?5) \
    ON CONFLICT (annotation_id) DO UPDATE SET content_hash = excluded.content_hash, \
    signature_hash = excluded.signature_hash, loc = excluded.loc, cc = excluded.cc";
/// Drops the baseline of an annotation that now has another symbol: annotation id.
pub const BASELINE_DELETE: &str = "DELETE FROM annotation_baseline WHERE annotation_id = ?1";
/// Counts the open alert of an annotation once more and keeps its latest sighting: annotation id,
/// now, kind, snapshot, commit, trigger, changes, references, closest, seen content, seen
/// signature, seen loc, seen cc.
pub const ALERT_RAISE_OPEN: &str = concat!(
    "UPDATE alert SET counter = counter + 1, last_seen = ?2, ",
    "kind = ?3, snapshot_id = ?4, commit_hash = ?5, trigger = ?6, changes = ?7, refs = ?8, ",
    "closest = ?9, seen_content = ?10, seen_signature = ?11, seen_loc = ?12, seen_cc = ?13 ",
    "WHERE annotation_id = ?1 AND state = 'open'"
);
/// Like `ALERT_RAISE_OPEN`, but the counter stays: the open alert only says what the symbol looks
/// like now (a symbol that came back after it was removed).
pub const ALERT_UPDATE_OPEN: &str = concat!(
    "UPDATE alert SET last_seen = ?2, ",
    "kind = ?3, snapshot_id = ?4, commit_hash = ?5, trigger = ?6, changes = ?7, refs = ?8, ",
    "closest = ?9, seen_content = ?10, seen_signature = ?11, seen_loc = ?12, seen_cc = ?13 ",
    "WHERE annotation_id = ?1 AND state = 'open'"
);
/// Adds an open alert with the counter one: annotation id, now, kind, snapshot, commit, trigger,
/// changes, references, closest, seen content, seen signature, seen loc, seen cc.
pub const ALERT_INSERT: &str = "INSERT INTO alert (annotation_id, state, counter, first_seen, \
    last_seen, kind, snapshot_id, commit_hash, trigger, changes, refs, closest, seen_content, \
    seen_signature, seen_loc, seen_cc) \
    VALUES (?1, 'open', 1, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)";
/// The open alert of an annotation: annotation id.
pub const ALERT_OPEN_OF_ANNOTATION: &str = "SELECT a.id, a.annotation_id, a.state, a.counter, a.first_seen, a.last_seen, a.dismissed, \
    a.kind, a.snapshot_id, a.commit_hash, a.trigger, a.changes, a.refs, a.closest, \
    a.seen_content, a.seen_signature, a.seen_loc, a.seen_cc \
    FROM alert a WHERE a.annotation_id = ?1 AND a.state = 'open'";
/// One alert: id.
pub const ALERT_BY_ID: &str = "SELECT a.id, a.annotation_id, a.state, a.counter, a.first_seen, a.last_seen, a.dismissed, \
    a.kind, a.snapshot_id, a.commit_hash, a.trigger, a.changes, a.refs, a.closest, \
    a.seen_content, a.seen_signature, a.seen_loc, a.seen_cc \
    FROM alert a WHERE a.id = ?1";
/// The alerts of a project, optionally in one state, newest sighting first: project, state or null.
pub const ALERTS_OF_PROJECT: &str = "SELECT a.id, a.annotation_id, a.state, a.counter, a.first_seen, a.last_seen, a.dismissed, \
    a.kind, a.snapshot_id, a.commit_hash, a.trigger, a.changes, a.refs, a.closest, \
    a.seen_content, a.seen_signature, a.seen_loc, a.seen_cc \
    FROM alert a JOIN annotation n ON n.id = a.annotation_id WHERE n.project_id = ?1 \
     AND (?2 IS NULL OR a.state = ?2) ORDER BY a.last_seen DESC, a.id DESC";
/// Dismisses an open alert: id, now.
pub const ALERT_DISMISS: &str =
    "UPDATE alert SET state = 'dismissed', dismissed = ?2 WHERE id = ?1 AND state = 'open'";
/// Deletes the dismissed alerts that were dismissed before a time: time.
pub const ALERT_PURGE: &str = "DELETE FROM alert WHERE state = 'dismissed' AND dismissed < ?1";

/// The symbols of a snapshot with a qualified name, with the content hash and the lines and
/// complexity: snapshot, name, origin of level 1, label of the lines metric, label of the complexity
/// metric.
pub const STATE_SYMBOLS: &str = "SELECT s.kind, s.qualified_name, s.signature, s.content_hash, \
    COALESCE((SELECT CAST(m.value AS INTEGER) FROM metric_rows m \
        WHERE m.symbol_id = s.id AND m.kind = ?4), 0), \
    COALESCE((SELECT CAST(m.value AS INTEGER) FROM metric_rows m \
        WHERE m.symbol_id = s.id AND m.kind = ?5), 0) \
    FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
    WHERE s.origin = ?3 AND s.qualified_name = ?2 ORDER BY s.id";
/// The content hashes below a namespace, through the symbols that have none (nested namespaces):
/// snapshot, kind of the namespace, its qualified name. `CROSS JOIN` fixes the order: from the
/// tree to its children through the index on the parent, never a pass over the symbols of every
/// project that looks each one up in the tree.
pub const STATE_CHILD_HASHES: &str = "WITH RECURSIVE tree(id) AS ( \
    SELECT s.id FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
        WHERE +s.kind = ?2 AND s.qualified_name = ?3 \
    UNION ALL \
    SELECT c.id FROM tree t CROSS JOIN symbol_rows c ON c.parent_id = t.id \
        WHERE c.content_hash IS NULL) \
    SELECT c.content_hash FROM tree t CROSS JOIN symbol_rows c ON c.parent_id = t.id \
    WHERE c.content_hash IS NOT NULL";
/// How many names written in the files of a snapshot are one of two texts: snapshot, qualified
/// name, simple name.
pub const STATE_REMAINING_NAMES: &str = "SELECT COUNT(*) FROM pending_references p \
    WHERE p.file_id IN (SELECT id FROM files WHERE snapshot_id = ?1) \
    AND (p.target = ?2 OR p.target = ?3)";
/// How many of the indexes of `ENSURE_STATE_INDEXES` exist.
pub const STATE_INDEX_PROBE: &str = "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND \
    name IN ('symbols_by_name', 'symbols_by_simple_name', 'pending_references_by_target')";
/// The indexes the alert step reads through: by qualified name and by simple name for the symbols of
/// an annotation, and by target for the names that still point at a vanished one. They are made
/// when the first critical annotation needs them and not with the schema, because every scan pays
/// for them on writing.
pub const ENSURE_STATE_INDEXES: &str = "\
    CREATE INDEX IF NOT EXISTS symbols_by_name ON symbol_rows (qualified_name); \
    CREATE INDEX IF NOT EXISTS symbols_by_simple_name ON symbol_rows (name); \
    CREATE INDEX IF NOT EXISTS pending_references_by_target ON pending_references (target);";
/// Kind and qualified name of the symbols of a snapshot with a simple name, of level 1: snapshot,
/// name, origin of level 1.
pub const STATE_SAME_NAME: &str = "SELECT s.kind, s.qualified_name FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
    WHERE s.name = ?2 AND s.origin = ?3 ORDER BY s.id";

/// Replaces the header of the newest scan: project id, time, time of the last change, level,
/// origin. Inserts nothing for a project that does not exist.
pub const SCAN_REPORT_UPSERT: &str = "INSERT INTO scan_reports \
    (project_id, scanned_at, changed_at, level, origin) \
    SELECT id, ?2, ?3, ?4, ?5 FROM projects WHERE id = ?1 \
    ON CONFLICT (project_id) DO UPDATE SET scanned_at = excluded.scanned_at, \
    changed_at = excluded.changed_at, level = excluded.level, origin = excluded.origin";
/// The header of the newest scan: project id.
pub const SCAN_REPORT_BY_PROJECT: &str =
    "SELECT scanned_at, changed_at, level, origin FROM scan_reports WHERE project_id = ?1";
/// Replaces the header of the newest second pass: project id, time, origin.
pub const LEVEL2_REPORT_UPSERT: &str = "INSERT INTO level2_reports (project_id, run_at, origin) \
    SELECT id, ?2, ?3 FROM projects WHERE id = ?1 \
    ON CONFLICT (project_id) DO UPDATE SET run_at = excluded.run_at, origin = excluded.origin";
/// The header of the newest second pass: project id.
pub const LEVEL2_REPORT_BY_PROJECT: &str =
    "SELECT run_at, origin FROM level2_reports WHERE project_id = ?1";
/// Removes the language lines of a project: project id.
pub const LEVEL2_LANGUAGES_DELETE: &str = "DELETE FROM level2_languages WHERE project_id = ?1";
/// Adds one language line: project id, language, outcome, files, stale, reason, code, failed
/// workspaces, time of the run.
pub const LEVEL2_LANGUAGE_INSERT: &str = "INSERT INTO level2_languages \
    (project_id, language, outcome, files, stale, reason, code, failed_workspaces, run_at) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)";
/// The language lines of a project in the order of the language id: project id.
pub const LEVEL2_LANGUAGES_BY_PROJECT: &str = "SELECT language, outcome, files, stale, reason, code, failed_workspaces, run_at \
    FROM level2_languages WHERE project_id = ?1 ORDER BY language";

/// Every symbol of a snapshot with its file, for the statistics: snapshot.
pub const STATISTICS_SYMBOLS: &str = "SELECT s.id, s.name, s.qualified_name, s.kind, s.parent_id, \
    s.visibility, s.file_id, f.path, f.language, s.is_test, s.is_entry \
    FROM symbols s JOIN files f ON f.snapshot_id = s.snapshot_id AND f.id = s.file_id \
    WHERE s.snapshot_id = ?1 ORDER BY s.id";
/// Every measured value of a snapshot: snapshot.
pub const STATISTICS_METRICS: &str =
    "SELECT symbol_id, kind, value FROM metrics WHERE snapshot_id = ?1";

/// The statistics rows of a snapshot, emptied before they are counted again: snapshot.
pub const STATISTICS_DELETE: &[&str] = &[
    "DELETE FROM symbol_statistics WHERE snapshot_id = ?1",
    "DELETE FROM statistics_facets WHERE snapshot_id = ?1",
    "DELETE FROM statistics_complexity WHERE snapshot_id = ?1",
    "DELETE FROM statistics_languages WHERE snapshot_id = ?1",
    "DELETE FROM snapshot_statistics WHERE snapshot_id = ?1",
    "DELETE FROM symbol_test_reach WHERE snapshot_id = ?1",
];
/// The statements that create a table of the file and its indexes: table name. Tables first.
pub const SCHEMA_OF_TABLE: &str = "SELECT sql FROM sqlite_master WHERE tbl_name = ?1 \
    AND sql IS NOT NULL ORDER BY type DESC";
/// One row of `symbol_statistics`: snapshot, symbol, place, kind, "is a type", language,
/// visibility, test code, overrides, reached indirectly, certain and all usages from production
/// code, the five measured values, and certain and all usages from test code.
pub const STATISTICS_ROW_INSERT: &str = "INSERT INTO symbol_statistics VALUES \
    (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)";
/// What the rows were counted for: snapshot, test key, certain and probable references from
/// production code, then from test code, and whether the count of the reach failed.
pub const STATISTICS_STATE_INSERT: &str =
    "INSERT INTO snapshot_statistics VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
/// Whether the count of the reach of a snapshot failed: snapshot; no row if not counted yet.
pub const STATISTICS_REACH_FAILED: &str =
    "SELECT reach_failed FROM snapshot_statistics WHERE snapshot_id = ?1";
/// The test key and the usages the rows of a snapshot were counted with; no row if they are not
/// counted yet: snapshot.
pub const STATISTICS_STATE: &str = "SELECT test_key, certain_references, probable_references, \
    test_certain_references, test_probable_references \
    FROM snapshot_statistics WHERE snapshot_id = ?1";
/// One row of `statistics_facets`: snapshot, "is a type", language, visibility, test code, used,
/// idle, has a complexity, has a size, has a coupling, how many rows, and used and idle with the
/// usages from test code.
pub const STATISTICS_FACET_INSERT: &str =
    "INSERT INTO statistics_facets VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)";
/// One row of `statistics_languages`: snapshot, language, certain and probable references to its
/// symbols from production code, then from test code.
pub const STATISTICS_LANGUAGE_INSERT: &str =
    "INSERT INTO statistics_languages VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
/// The sums per language of a snapshot, ordered by language: language, certain, probable, then the
/// same from test code.
pub const STATISTICS_LANGUAGES: &str = "SELECT language, certain, probable, test_certain, \
    test_probable FROM statistics_languages WHERE snapshot_id = ?1 ORDER BY language";
/// One row of `statistics_complexity`: snapshot, test, complexity, n.
pub const STATISTICS_COMPLEXITY_INSERT: &str =
    "INSERT INTO statistics_complexity VALUES (?1, ?2, ?3, ?4)";

/// The ids of the most used symbols by their certain usages, then by all.
pub const RANKED_MOST_USED_CERTAIN: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_certain WHERE \
    snapshot_id = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS \
    NULL OR language = :language) AND (:tests = 1 OR test = 0) AND total > 0 ORDER BY \
    certain DESC, total DESC, place LIMIT :limit";
/// The ids of the most used symbols by all their usages, then by the certain ones.
pub const RANKED_MOST_USED_ALL: &str = "SELECT symbol_id FROM symbol_statistics WHERE snapshot_id = :snapshot AND (:is_type IS \
    NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) AND (:tests \
    = 1 OR test = 0) AND total > 0 ORDER BY total DESC, certain DESC, place LIMIT :limit";
/// The ids of the most used symbols when tests are included, by the certain usages of production
/// and test code together, then by all.
pub const RANKED_MOST_USED_CERTAIN_WITH_TESTS: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_certain_with_tests WHERE \
    snapshot_id = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS \
    NULL OR language = :language) AND total + test_total > 0 ORDER BY \
    certain + test_certain DESC, total + test_total DESC, place LIMIT :limit";
/// The ids of the most used symbols when tests are included, by all usages of production and test
/// code together, then by the certain ones.
pub const RANKED_MOST_USED_ALL_WITH_TESTS: &str = "SELECT symbol_id FROM symbol_statistics WHERE snapshot_id = :snapshot AND (:is_type IS \
    NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) AND \
    total + test_total > 0 ORDER BY total + test_total DESC, certain + test_certain DESC, place \
    LIMIT :limit";
/// The ids of the symbols without usages that have the assessment `:assessment`, in the order of
/// their place: the ranking asks for the very likely unused ones first, then the others. The
/// assessment is a number in the order of `Assessment`: the languages whose usages are an
/// approximation (their ids, each between two unit separators, `:approximate`), then the
/// visibilities that are not public (`:hidden_first`, `:hidden_second`, `:hidden_third`).
pub const RANKED_UNUSED: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_place WHERE snapshot_id \
    = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR \
    language = :language) AND (:tests = 1 OR test = 0) AND total = 0 AND indirect = 0 AND \
    CASE WHEN instr(:approximate, char(31) || language || char(31)) > 0 THEN 2 WHEN \
    visibility IN (:hidden_first, :hidden_second, :hidden_third) THEN 0 ELSE 1 END = \
    :assessment ORDER BY place LIMIT :limit";
/// The same when tests are included: a symbol that test code uses is not unused.
pub const RANKED_UNUSED_WITH_TESTS: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_place WHERE snapshot_id \
    = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR \
    language = :language) AND (:tests = 1 OR test = 0) AND total = 0 AND indirect = 0 AND \
    test_total = 0 AND \
    CASE WHEN instr(:approximate, char(31) || language || char(31)) > 0 THEN 2 WHEN \
    visibility IN (:hidden_first, :hidden_second, :hidden_third) THEN 0 ELSE 1 END = \
    :assessment ORDER BY place LIMIT :limit";
/// The ids of the most complex callables.
pub const RANKED_COMPLEXITY: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_complexity WHERE \
    snapshot_id = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS \
    NULL OR language = :language) AND (:tests = 1 OR test = 0) AND is_type = 0 AND \
    complexity IS NOT NULL ORDER BY complexity DESC, place LIMIT :limit";
/// The ids of the symbols with the most lines of code.
pub const RANKED_SIZE: &str = "SELECT symbol_id FROM symbol_statistics WHERE snapshot_id = :snapshot AND (:is_type IS \
    NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) AND (:tests \
    = 1 OR test = 0) AND loc IS NOT NULL ORDER BY loc DESC, place LIMIT :limit";
/// The ids of the symbols that depend on the most others.
pub const RANKED_COUPLING: &str = "SELECT symbol_id FROM symbol_statistics INDEXED BY statistics_by_efferent WHERE \
    snapshot_id = :snapshot AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS \
    NULL OR language = :language) AND (:tests = 1 OR test = 0) AND efferent IS NOT NULL \
    ORDER BY efferent DESC, place LIMIT :limit";
/// The facts of every symbol without usages that counts as unused (the columns of
/// `STATISTICS_FACTS`), of the kinds and the language asked for, in the order of their place.
pub const UNUSED_FACTS: &str = "SELECT st.symbol_id, s.name, s.qualified_name, st.kind, s.parent_id, \
    st.visibility, s.file_id, f.path, st.language, st.test, st.overrides, st.certain, st.total, \
    st.test_certain, st.test_total, \
    st.complexity, st.loc, st.maintainability, st.efferent, st.afferent \
    FROM symbol_statistics st INDEXED BY statistics_by_place \
    JOIN symbol_rows s ON s.id = st.symbol_id JOIN files f ON f.id = s.file_id \
    AND f.snapshot_id = st.snapshot_id \
    WHERE st.snapshot_id = :snapshot AND st.total = 0 AND st.indirect = 0 \
    AND (:is_type IS NULL OR st.is_type = :is_type) \
    AND (:language IS NULL OR st.language = :language) ORDER BY st.place";
/// The same when tests are included: a symbol that test code uses is not unused.
pub const UNUSED_FACTS_WITH_TESTS: &str = "SELECT st.symbol_id, s.name, s.qualified_name, st.kind, s.parent_id, \
    st.visibility, s.file_id, f.path, st.language, st.test, st.overrides, st.certain, st.total, \
    st.test_certain, st.test_total, \
    st.complexity, st.loc, st.maintainability, st.efferent, st.afferent \
    FROM symbol_statistics st INDEXED BY statistics_by_place \
    JOIN symbol_rows s ON s.id = st.symbol_id JOIN files f ON f.id = s.file_id \
    AND f.snapshot_id = st.snapshot_id \
    WHERE st.snapshot_id = :snapshot AND st.total = 0 AND st.indirect = 0 \
    AND st.test_total = 0 \
    AND (:is_type IS NULL OR st.is_type = :is_type) \
    AND (:language IS NULL OR st.language = :language) ORDER BY st.place";
/// How many symbols the most used ranking holds.
pub const COUNT_MOST_USED: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND (:tests = 1 OR test = 0) AND used = 1";
/// How many symbols the most used ranking holds when tests are included: the symbols that test
/// code uses count, too.
pub const COUNT_MOST_USED_WITH_TESTS: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND used_any = 1";
/// How many callables the complexity ranking holds.
pub const COUNT_COMPLEXITY: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND (:tests = 1 OR test = 0) AND is_type = 0 AND has_complexity = 1";
/// How many symbols the size ranking holds.
pub const COUNT_SIZE: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND (:tests = 1 OR test = 0) AND has_loc = 1";
/// How many symbols the coupling ranking holds.
pub const COUNT_COUPLING: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND (:tests = 1 OR test = 0) AND has_efferent = 1";
/// How many types and callables there are.
pub const COUNT_RANKED: &str = "SELECT COALESCE(SUM(n), 0) FROM statistics_facets WHERE snapshot_id = :snapshot AND \
    (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    AND (:tests = 1 OR test = 0) AND 1";
/// The symbols without usages by visibility, language and test code, with how many there are:
/// the group of kinds and the language as in the rankings.
pub const UNUSED_GROUPS: &str = "SELECT visibility, language, test, SUM(n) \
    FROM statistics_facets WHERE snapshot_id = :snapshot \
    AND idle = 1 \
    AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    GROUP BY visibility, language, test";
/// The same when tests are included: a symbol that test code uses is not unused.
pub const UNUSED_GROUPS_WITH_TESTS: &str = "SELECT visibility, language, test, SUM(n) \
    FROM statistics_facets WHERE snapshot_id = :snapshot \
    AND idle_any = 1 \
    AND (:is_type IS NULL OR is_type = :is_type) AND (:language IS NULL OR language = :language) \
    GROUP BY visibility, language, test";
/// The callables with a complexity and how many have each, test code only if `:tests` is 1.
pub const COMPLEXITY_GROUPS: &str = "SELECT complexity, SUM(n) FROM statistics_complexity \
    WHERE snapshot_id = :snapshot AND (:tests = 1 OR test = 0) GROUP BY complexity";
/// The same for the callables of one language, read from the rows of the symbols: the table of the
/// groups holds no language.
pub const COMPLEXITY_GROUPS_IN_LANGUAGE: &str = "SELECT complexity, COUNT(*) FROM symbol_statistics \
    WHERE snapshot_id = :snapshot AND language = :language AND is_type = 0 \
    AND complexity IS NOT NULL AND (:tests = 1 OR test = 0) GROUP BY complexity";
/// The rows of the symbols in a JSON list of ids (`:ids`) of a snapshot: id, name, qualified
/// name, parent, path, and the columns of `symbol_statistics` the facts need (kind, language,
/// visibility, test, overrides, certain, total, complexity, loc, maintainability, efferent,
/// afferent).
pub const STATISTICS_FACTS: &str = "SELECT st.symbol_id, s.name, s.qualified_name, st.kind, s.parent_id, \
    st.visibility, s.file_id, f.path, st.language, st.test, st.overrides, st.certain, st.total, \
    st.test_certain, st.test_total, \
    st.complexity, st.loc, st.maintainability, st.efferent, st.afferent \
    FROM symbol_statistics st \
    JOIN symbol_rows s ON s.id = st.symbol_id JOIN files f ON f.id = s.file_id \
    AND f.snapshot_id = st.snapshot_id \
    WHERE st.snapshot_id = :snapshot AND st.symbol_id IN (SELECT value FROM json_each(:ids))";

/// Narrows a statement over `symbol_references` (snapshot as `?1`) to the files of the snapshot.
/// The references of all projects share the table: without it a small project reads the
/// references of the largest project in the database. It is appended to the statement.
pub const IN_FILES_OF_SNAPSHOT: &str =
    " AND file_id IN (SELECT id FROM files WHERE snapshot_id = ?1)";
/// The number of files of a snapshot and of distinct files in the database: snapshot.
pub const FILE_SHARE: &str = "SELECT (SELECT COUNT(*) FROM files WHERE snapshot_id = ?1), \
    (SELECT COUNT(DISTINCT id) FROM files)";

/// Forgets the roots of the packages of a snapshot: snapshot.
pub const CRATE_ROOTS_DELETE: &str = "DELETE FROM crate_roots WHERE snapshot_id = ?1";
/// Records the root module of a package: snapshot, name, module symbol.
pub const CRATE_ROOT_INSERT: &str =
    "INSERT INTO crate_roots (snapshot_id, name, module_id) VALUES (?1, ?2, ?3)";
/// The imports that point to the root module of a package, per package with that module: snapshot,
/// kind `import`.
pub const CRATE_USES: &str = "SELECT c.name, s.qualified_name, COUNT(*) FROM crate_roots c \
    JOIN symbols s ON s.snapshot_id = c.snapshot_id AND s.id = c.module_id \
    JOIN snapshot_references r ON r.snapshot_id = c.snapshot_id AND r.to_symbol = c.module_id \
    WHERE c.snapshot_id = ?1 AND r.kind = ?2 GROUP BY c.name ORDER BY c.name";

/// Every instruction, oldest first.
pub const INSTRUCTION_LIST: &str = "SELECT id, title, body, scope_kind, scope_name, visibility, \
    status, origin, author_name, source_path, source_hash, reason, created_at, updated_at, \
    revision, approved_by, approval_recorded FROM instruction ORDER BY id";
/// One instruction: id.
pub const INSTRUCTION_BY_ID: &str = "SELECT id, title, body, scope_kind, scope_name, visibility, \
    status, origin, author_name, source_path, source_hash, reason, created_at, updated_at, \
    revision, approved_by, approval_recorded FROM instruction WHERE id = ?1";
/// Stores an instruction: title, body, scope kind, scope name, visibility, status, origin, author
/// name, source path, source hash, reason, created, approved by (updated and the revision follow).
pub const INSTRUCTION_INSERT: &str = "INSERT INTO instruction (title, body, scope_kind, \
    scope_name, visibility, status, origin, author_name, source_path, source_hash, reason, \
    created_at, updated_at, revision, approved_by, approval_recorded) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, 1, ?13, 1)";
/// Replaces the text of an instruction and counts its revision up: id, title, body, scope kind,
/// scope name, visibility, status, origin, author name, reason, updated, approved by.
pub const INSTRUCTION_REPLACE: &str = "UPDATE instruction SET title = ?2, body = ?3, \
    scope_kind = ?4, scope_name = ?5, visibility = ?6, status = ?7, origin = ?8, \
    author_name = ?9, reason = ?10, updated_at = ?11, approved_by = ?12, \
    approval_recorded = 1, revision = revision + 1 WHERE id = ?1";
/// Approves the proposed text of a document that has none approved: id, status, updated, approved
/// by.
pub const INSTRUCTION_APPROVE: &str = "UPDATE instruction SET status = ?2, updated_at = ?3, \
    approved_by = ?4, approval_recorded = 1, revision = revision + 1 WHERE id = ?1";
/// Notes a decision of a person: title, result, time in milliseconds.
pub const INSTRUCTION_DECISION_INSERT: &str =
    "INSERT INTO instruction_decision (title, result, decided_at) VALUES (?1, ?2, ?3)";
/// Keeps the newest decisions only: how many.
pub const INSTRUCTION_DECISION_TRIM: &str = "DELETE FROM instruction_decision WHERE id NOT IN \
    (SELECT id FROM instruction_decision ORDER BY id DESC LIMIT ?1)";
/// The decisions, the newest first.
pub const INSTRUCTION_DECISION_LIST: &str =
    "SELECT title, result, decided_at FROM instruction_decision ORDER BY id DESC";
/// Deletes an instruction (its proposals go with it): id.
pub const INSTRUCTION_DELETE: &str = "DELETE FROM instruction WHERE id = ?1";
/// The number of instructions.
pub const INSTRUCTION_COUNT: &str = "SELECT COUNT(*) FROM instruction";
/// The number of instructions of one origin.
pub const INSTRUCTION_COUNT_OF_ORIGIN: &str = "SELECT COUNT(*) FROM instruction WHERE origin = ?1";
/// The number of instructions of one origin and author name.
pub const INSTRUCTION_COUNT_OF_ORIGIN_AND_AUTHOR: &str =
    "SELECT COUNT(*) FROM instruction WHERE origin = ?1 AND author_name = ?2";
/// The open proposals of all authors, a proposed document counted: status `proposed`.
pub const PROPOSAL_COUNT: &str = "SELECT (SELECT COUNT(*) FROM instruction WHERE status = ?1) \
    + (SELECT COUNT(*) FROM instruction_proposal)";
/// The open proposals of one author name, a proposed document counted: status `proposed`, name.
pub const PROPOSAL_COUNT_OF_AUTHOR: &str = "SELECT (SELECT COUNT(*) FROM instruction \
    WHERE status = ?1 AND author_name = ?2) \
    + (SELECT COUNT(*) FROM instruction_proposal WHERE author_name = ?2)";

/// Every proposal, oldest first.
pub const PROPOSAL_LIST: &str = "SELECT id, instruction_id, title, body, author_name, reason, \
    created_at, revision, base_revision FROM instruction_proposal ORDER BY id";
/// One proposal: id.
pub const PROPOSAL_BY_ID: &str = "SELECT id, instruction_id, title, body, author_name, reason, \
    created_at, revision, base_revision FROM instruction_proposal WHERE id = ?1";
/// The proposal of one author for one document: instruction, author name.
pub const PROPOSAL_BY_AUTHOR: &str = "SELECT id, instruction_id, title, body, author_name, reason, \
    created_at, revision, base_revision FROM instruction_proposal \
    WHERE instruction_id = ?1 AND author_name = ?2";
/// Stores a proposal: instruction, title, body, author name, reason, created, base revision.
pub const PROPOSAL_INSERT: &str = "INSERT INTO instruction_proposal (instruction_id, title, body, \
    author_name, reason, created_at, revision, base_revision) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)";
/// Replaces a proposal of the same author and counts its revision up: id, title, body, reason,
/// base revision.
pub const PROPOSAL_REPLACE: &str = "UPDATE instruction_proposal SET title = ?2, body = ?3, \
    reason = ?4, base_revision = ?5, revision = revision + 1 WHERE id = ?1";
/// Deletes one proposal: id.
pub const PROPOSAL_DELETE: &str = "DELETE FROM instruction_proposal WHERE id = ?1";
/// Deletes every proposal of an instruction: instruction.
pub const PROPOSAL_DELETE_OF: &str = "DELETE FROM instruction_proposal WHERE instruction_id = ?1";

/// Stores the key figures of the snapshot that a scan wrote (ADR 0189): snapshot, program version.
/// The size comes from the snapshot row, the measures from its callables (function, method,
/// constructor), the coupling from its own coupling rows, the syntax problems from its files.
pub const TREND_POINT_INSERT: &str = "INSERT INTO trend_points (project_id, snapshot_id, created, \
    commit_hash, mode, program_version, files, symbols, refs, callables, loc, cc_sum, cc_max, \
    mi_avg, ce_sum, ce_max, instability_avg, syntax_problems) \
    SELECT s.project_id, s.id, s.created, s.commit_hash, s.mode, ?2, s.files, s.symbols, s.refs, \
    COALESCE(m.callables, 0), COALESCE(m.loc, 0), COALESCE(m.cc_sum, 0), COALESCE(m.cc_max, 0), \
    m.mi_avg, COALESCE(c.ce_sum, 0), COALESCE(c.ce_max, 0), c.instability_avg, \
    (SELECT COUNT(*) FROM file_syntax_problems WHERE snapshot_id = s.id) \
    FROM snapshots s \
    LEFT JOIN (SELECT SUM(x.kind = 'cc') AS callables, \
        CAST(SUM(CASE WHEN x.kind = 'loc' THEN x.value END) AS INTEGER) AS loc, \
        CAST(SUM(CASE WHEN x.kind = 'cc' THEN x.value END) AS INTEGER) AS cc_sum, \
        CAST(MAX(CASE WHEN x.kind = 'cc' THEN x.value END) AS INTEGER) AS cc_max, \
        AVG(CASE WHEN x.kind = 'mi' THEN x.value END) AS mi_avg \
        FROM files f JOIN symbol_rows r ON r.file_id = f.id \
        AND r.kind IN ('function', 'method', 'constructor') \
        JOIN metric_rows x ON x.symbol_id = r.id AND x.kind IN ('loc', 'cc', 'mi') \
        WHERE f.snapshot_id = ?1) m \
    LEFT JOIN (SELECT CAST(SUM(CASE WHEN kind = 'ce' THEN value END) AS INTEGER) AS ce_sum, \
        CAST(MAX(CASE WHEN kind = 'ce' THEN value END) AS INTEGER) AS ce_max, \
        AVG(CASE WHEN kind = 'instability' THEN value END) AS instability_avg \
        FROM coupling_rows WHERE snapshot_id = ?1) c \
    WHERE s.id = ?1 AND s.base_only = 0";
/// Brings the symbol and reference counts of the points of a project's kept snapshots up to the
/// totals of their snapshot rows, which level 2 has counted again (it adds symbols and changes
/// references after the point was written): project.
pub const TREND_POINT_SIZES: &str = "UPDATE trend_points SET \
    symbols = (SELECT s.symbols FROM snapshots s WHERE s.id = trend_points.snapshot_id), \
    refs = (SELECT s.refs FROM snapshots s WHERE s.id = trend_points.snapshot_id) \
    WHERE project_id = ?1 AND snapshot_id IN (SELECT id FROM snapshots WHERE project_id = ?1)";
/// Stores a point for a scan that found nothing changed: a copy of the newest point of the snapshot
/// it confirmed with the time, commit and mode of this scan: snapshot, created, commit, mode.
pub const TREND_POINT_CONFIRM: &str = "INSERT INTO trend_points (project_id, snapshot_id, created, \
    commit_hash, mode, program_version, files, symbols, refs, callables, loc, cc_sum, cc_max, \
    mi_avg, ce_sum, ce_max, instability_avg, syntax_problems, layer_violations_new, \
    layer_violations_old, module_cycles, rules_digest, convention_new, convention_held, \
    convention_errors, convention_warnings) \
    SELECT project_id, snapshot_id, ?2, ?3, ?4, program_version, files, symbols, refs, callables, \
    loc, cc_sum, cc_max, mi_avg, ce_sum, ce_max, instability_avg, syntax_problems, \
    layer_violations_new, layer_violations_old, module_cycles, rules_digest, convention_new, \
    convention_held, convention_errors, convention_warnings \
    FROM trend_points WHERE snapshot_id = ?1 ORDER BY id DESC LIMIT 1";

/// Every point of a project, oldest first (ADR 0219): project.
pub const DRIFT_POINTS: &str = "SELECT created, program_version, layer_violations_new, \
    layer_violations_old, module_cycles, ce_sum, rules_digest FROM trend_points \
    WHERE project_id = ?1 ORDER BY created, id";

/// The digest of the rules that the newest point of a snapshot was judged with: snapshot.
pub const DRIFT_DIGEST: &str = "SELECT rules_digest FROM trend_points WHERE snapshot_id = ?1 \
    ORDER BY id DESC LIMIT 1";

/// Writes the drift figures into the newest point of a snapshot (ADR 0219): snapshot, layer
/// violations new, layer violations old, rings, digest.
pub const DRIFT_RECORD: &str = "UPDATE trend_points SET layer_violations_new = ?2, \
    layer_violations_old = ?3, module_cycles = ?4, rules_digest = ?5 WHERE id = \
    (SELECT MAX(id) FROM trend_points WHERE snapshot_id = ?1)";

/// Tells that the convention step ran for a snapshot: snapshot.
pub const CONVENTION_CHECKED_INSERT: &str =
    "INSERT OR IGNORE INTO convention_checked (snapshot_id) VALUES (?1)";
/// Forgets the places of the findings of a snapshot before they are written again: snapshot.
pub const CONVENTION_PLACES_DELETE: &str = "DELETE FROM convention_places WHERE snapshot_id = ?1";
/// Stores one place of a finding that the baseline did not hold: snapshot, path, name.
pub const CONVENTION_PLACE_INSERT: &str =
    "INSERT OR IGNORE INTO convention_places (snapshot_id, path, name) VALUES (?1, ?2, ?3)";
/// Whether the convention step ran for a snapshot: snapshot.
pub const CONVENTION_CHECKED_COUNT: &str =
    "SELECT COUNT(*) FROM convention_checked WHERE snapshot_id = ?1";
/// The places of the findings of a snapshot: snapshot.
pub const CONVENTION_PLACES: &str =
    "SELECT path, name FROM convention_places WHERE snapshot_id = ?1";
/// Writes the convention figures into the newest point of a snapshot (issue #1457): snapshot, new
/// findings, held findings, new errors, new warnings.
pub const CONVENTION_RECORD: &str = "UPDATE trend_points SET convention_new = ?2, \
    convention_held = ?3, convention_errors = ?4, convention_warnings = ?5 WHERE id = \
    (SELECT MAX(id) FROM trend_points WHERE snapshot_id = ?1)";

/// The check data of a file: path, content hash, analysis key.
pub const CHECK_DATA_SELECT: &str = "SELECT data FROM file_check_data WHERE path = ?1 AND \
    content_hash = ?2 AND analysis_key = ?3";
/// Stores the check data of a file, replacing a row of the same path, content and key: path,
/// content hash, analysis key, data.
pub const CHECK_DATA_UPSERT: &str = "INSERT OR REPLACE INTO file_check_data (path, content_hash, \
    analysis_key, data) VALUES (?1, ?2, ?3, ?4)";
/// Deletes the rows of another analysis key and the rows of a path and content that no snapshot
/// holds: analysis key.
pub const CHECK_DATA_SWEEP: &str = "DELETE FROM file_check_data WHERE analysis_key <> ?1 OR \
    (path, content_hash) NOT IN (SELECT path, content_hash FROM files)";

/// Stores a row for every file of the snapshot whose content hash differs from the newest row of
/// its path (or that has no row yet, then it is the baseline), with the highest cyclomatic
/// complexity of its callables (ADR 0194): snapshot.
pub const FILE_TREND_INSERT: &str = "INSERT INTO file_trend (project_id, path, snapshot_id, created, \
    content_hash, loc, cc_max, baseline) \
    SELECT s.project_id, f.path, s.id, s.created, f.content_hash, f.loc, COALESCE(m.cc_max, 0), \
    NOT EXISTS (SELECT 1 FROM file_trend p WHERE p.project_id = s.project_id AND p.path = f.path) \
    FROM files f JOIN snapshots s ON s.id = f.snapshot_id \
    LEFT JOIN (SELECT r.file_id AS file_id, CAST(MAX(x.value) AS INTEGER) AS cc_max \
        FROM symbol_rows r JOIN metric_rows x ON x.symbol_id = r.id AND x.kind = 'cc' \
        WHERE r.kind IN ('function', 'method', 'constructor') GROUP BY r.file_id) m \
        ON m.file_id = f.id \
    WHERE f.snapshot_id = ?1 AND s.base_only = 0 AND COALESCE((SELECT p.content_hash FROM file_trend p \
        WHERE p.project_id = s.project_id AND p.path = f.path ORDER BY p.id DESC LIMIT 1), '') \
        <> f.content_hash";

/// The number of scans (at most the window) that have a recorded history: project, window.
pub const HOTSPOT_SCANS: &str = "SELECT COUNT(*) FROM (SELECT 1 FROM trend_points \
    WHERE project_id = ?1 AND created >= (SELECT COALESCE(MIN(created), 9223372036854775807) \
    FROM file_trend WHERE project_id = ?1) ORDER BY id DESC LIMIT ?2)";
/// The number of files of the newest snapshot that changed in the window: project, window, language
/// (`NULL` for all).
pub const HOTSPOT_TOTAL: &str = "WITH win AS (SELECT MIN(created) AS start FROM (SELECT created \
    FROM trend_points WHERE project_id = ?1 AND created >= (SELECT COALESCE(MIN(created), \
    9223372036854775807) FROM file_trend WHERE project_id = ?1) ORDER BY id DESC LIMIT ?2)) \
    SELECT COUNT(*) FROM files, win WHERE snapshot_id = \
    (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) AND path IN \
    (SELECT path FROM file_trend WHERE project_id = ?1 AND baseline = 0 AND created >= win.start) \
    AND (?3 IS NULL OR language = ?3)";
/// The files of the newest snapshot with their changes in the window, largest changes times complexity first: project, window, limit, language (`NULL` for all) (ADR 0194). The window starts at the time of the oldest of
/// the last scans that have a point; a file's complexity before is the one of its last row before
/// it, or of its oldest row if it has none before the window.
pub const HOTSPOT_FILES: &str = "WITH win AS (SELECT MIN(created) AS start FROM (SELECT created \
    FROM trend_points WHERE project_id = ?1 AND created >= (SELECT COALESCE(MIN(created), \
    9223372036854775807) FROM file_trend WHERE project_id = ?1) ORDER BY id DESC LIMIT ?2)) \
    SELECT t.path, \
    (SELECT COUNT(*) FROM file_trend c WHERE c.project_id = ?1 AND c.path = t.path \
        AND c.baseline = 0 AND c.created >= win.start) AS changes, \
    t.cc_max, \
    COALESCE((SELECT p.cc_max FROM file_trend p WHERE p.project_id = ?1 AND p.path = t.path \
        AND p.created < win.start ORDER BY p.id DESC LIMIT 1), \
        (SELECT o.cc_max FROM file_trend o WHERE o.project_id = ?1 AND o.path = t.path \
        ORDER BY o.id ASC LIMIT 1)), \
    t.loc, \
    (SELECT MIN(y.symbol_id) FROM files f JOIN symbol_rows s ON s.file_id = f.id \
        JOIN type_summary y ON y.snapshot_id = f.snapshot_id AND y.symbol_id = s.id \
        WHERE f.snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
        AND f.path = t.path) \
    FROM file_trend t, win \
    WHERE t.id IN (SELECT MAX(id) FROM file_trend WHERE project_id = ?1 GROUP BY path) \
    AND t.path IN (SELECT path FROM files WHERE snapshot_id = \
        (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) AND (?4 IS NULL OR language = ?4)) \
    AND changes > 0 \
    ORDER BY changes * t.cc_max DESC, changes DESC, t.path LIMIT ?3";
/// The files that changed in each of the last scans, oldest scan first: project, window. The
/// window starts like the one of the hotspots; each row says whether the file still exists in the
/// newest snapshot (ADR 0220).
pub const SCAN_CHANGES: &str = "WITH win AS (SELECT MIN(created) AS start FROM (SELECT created \
    FROM trend_points WHERE project_id = ?1 AND created >= (SELECT COALESCE(MIN(created), \
    9223372036854775807) FROM file_trend WHERE project_id = ?1) ORDER BY id DESC LIMIT ?2)) \
    SELECT t.snapshot_id, t.created, t.path, t.path IN (SELECT path FROM files WHERE \
    snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0)), \
    t.path IN (SELECT path FROM files WHERE \
    snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
    AND (?3 IS NULL OR language = ?3)) \
    FROM file_trend t, win WHERE t.project_id = ?1 AND t.baseline = 0 AND t.created >= win.start \
    ORDER BY t.created, t.snapshot_id";
/// The program version of the scan that wrote each snapshot of a project, oldest first: project
/// (ADR 0220).
pub const SCAN_VERSIONS: &str = "SELECT l.snapshot_id, l.program_version FROM scan_log l \
    JOIN snapshots s ON s.id = l.snapshot_id WHERE s.project_id = ?1 AND s.base_only = 0 \
    AND l.id = (SELECT MIN(id) FROM scan_log WHERE snapshot_id = l.snapshot_id) \
    ORDER BY l.snapshot_id";
/// The first type of a file in the newest snapshot: project, path.
pub const FILE_FIRST_TYPE: &str = "SELECT MIN(y.symbol_id) FROM files f \
    JOIN symbol_rows s ON s.file_id = f.id JOIN type_summary y \
    ON y.snapshot_id = f.snapshot_id AND y.symbol_id = s.id \
    WHERE f.snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) AND f.path = ?2";
/// The series of one file over the last scans, oldest first: project, path, window.
pub const FILE_SERIES: &str = "SELECT tp.created, \
    (SELECT f.cc_max FROM file_trend f WHERE f.project_id = ?1 AND f.path = ?2 \
        AND f.created <= tp.created ORDER BY f.id DESC LIMIT 1), \
    EXISTS (SELECT 1 FROM file_trend f WHERE f.project_id = ?1 AND f.path = ?2 \
        AND f.created = tp.created AND f.baseline = 0) \
    FROM (SELECT created FROM trend_points WHERE project_id = ?1 AND created >= \
    (SELECT COALESCE(MIN(created), 9223372036854775807) FROM file_trend WHERE project_id = ?1) \
    ORDER BY id DESC LIMIT ?3) tp \
    ORDER BY tp.created";

/// The largest files of the newest snapshot of a project with their highest complexity and first
/// type: project, limit (ADR 0195).
pub const CODE_MAP_FILES: &str = "SELECT f.path, f.language, f.loc, COALESCE(m.cc_max, 0), \
    (SELECT MIN(y.symbol_id) FROM symbol_rows s JOIN type_summary y \
        ON y.snapshot_id = f.snapshot_id AND y.symbol_id = s.id WHERE s.file_id = f.id) \
    FROM files f \
    LEFT JOIN (SELECT r.file_id AS file_id, CAST(MAX(x.value) AS INTEGER) AS cc_max \
        FROM symbol_rows r JOIN metric_rows x ON x.symbol_id = r.id AND x.kind = 'cc' \
        WHERE r.kind IN ('function', 'method', 'constructor') GROUP BY r.file_id) m \
        ON m.file_id = f.id \
    WHERE f.snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
    ORDER BY f.loc DESC, f.path LIMIT ?2";
/// The number of files, their lines and the id of the newest snapshot of a project: project.
pub const CODE_MAP_TOTALS: &str = "SELECT COUNT(*), COALESCE(SUM(loc), 0), \
    (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) FROM files \
    WHERE snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0)";

/// The kept answer of a project: project id, key; yields the answer text and the model.
pub const EXPLAIN_ANSWER_GET: &str =
    "SELECT answer, model FROM explain_answers WHERE project_id = ?1 AND answer_key = ?2";
/// Keeps an answer, replacing the one with the same key: project id, key, qualified name, path,
/// text digest, output, level, language, model, answer, time. Inserts nothing for a project that
/// does not exist.
pub const EXPLAIN_ANSWER_UPSERT: &str = "INSERT INTO explain_answers \
    (project_id, answer_key, qualified_name, path, text_digest, output, level, lang, model, answer, created_at) \
    SELECT id, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11 FROM projects WHERE id = ?1 \
    ON CONFLICT (project_id, answer_key) DO UPDATE SET qualified_name = excluded.qualified_name, \
    path = excluded.path, text_digest = excluded.text_digest, output = excluded.output, \
    level = excluded.level, lang = excluded.lang, model = excluded.model, \
    answer = excluded.answer, created_at = excluded.created_at";
/// Deletes the oldest answers of a project beyond a limit: project id, limit.
pub const EXPLAIN_ANSWER_TRIM: &str = "DELETE FROM explain_answers WHERE project_id = ?1 AND id NOT IN \
    (SELECT id FROM explain_answers WHERE project_id = ?1 ORDER BY created_at DESC, id DESC LIMIT ?2)";
/// The explanation texts of a project, newest first: project id, output label; yields name, path,
/// level, language, digest and text.
pub const EXPLAIN_ANSWER_LIST: &str = "SELECT qualified_name, path, level, lang, text_digest, answer \
    FROM explain_answers WHERE project_id = ?1 AND output = ?2 ORDER BY created_at DESC, id DESC";
/// Number of answers of a project: project id.
pub const EXPLAIN_ANSWER_COUNT: &str = "SELECT COUNT(*) FROM explain_answers WHERE project_id = ?1";
/// Deletes every answer of a project: project id.
pub const EXPLAIN_ANSWER_DELETE_PROJECT: &str = "DELETE FROM explain_answers WHERE project_id = ?1";
/// Number of answers of the whole file.
pub const EXPLAIN_ANSWER_COUNT_ALL: &str = "SELECT COUNT(*) FROM explain_answers";
/// Deletes every answer of the whole file.
pub const EXPLAIN_ANSWER_DELETE_ALL: &str = "DELETE FROM explain_answers";

/// One row of `symbol_test_reach`: snapshot, symbol, distance, checked, test, first step.
pub const TEST_REACH_INSERT: &str = "INSERT INTO symbol_test_reach VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

/// The number of references a snapshot holds, as the scan wrote it: snapshot.
pub const SNAPSHOT_REFERENCES: &str = "SELECT refs FROM snapshots WHERE id = ?1";
/// A page of the list: id, distance, checked. The statement is made of three parts in `queries/`:
/// the callables with the distance of the nearest test (parameters: snapshot 1, only certain reach
/// 2, direct reach limit 3, visibility or NULL 5, language or NULL 6), the filter (4: 0 all, 1 not
/// reached, 2 indirect only, 3 both) and the order of ADR 0205 (9: column, 10: 1 for the largest
/// first; 7 and 8: limit and offset).
pub const TEST_REACH_LIST: &str = concat!(
    include_str!("../../queries/reach_cte.sql"),
    "SELECT id, dist, checked FROM reach ",
    include_str!("../../queries/reach_filter.sql"),
    include_str!("../../queries/reach_order.sql")
);
/// How many symbols the filter keeps.
pub const TEST_REACH_MATCHING: &str = concat!(
    include_str!("../../queries/reach_cte.sql"),
    "SELECT COUNT(*) FROM reach ",
    include_str!("../../queries/reach_filter.sql")
);
/// The sums over the callables: all, direct, indirect, not reached, not reached and public.
pub const TEST_REACH_TOTALS: &str = concat!(
    include_str!("../../queries/reach_cte.sql"),
    "SELECT COUNT(*), COALESCE(SUM(dist <= ?3), 0), COALESCE(SUM(dist > ?3), 0), \
     COALESCE(SUM(dist IS NULL), 0), COALESCE(SUM(dist IS NULL AND visibility = 'public'), 0) \
     FROM reach"
);
/// The callables of test code: snapshot.
pub const TEST_REACH_TESTS: &str = "SELECT COUNT(*) FROM symbol_statistics WHERE snapshot_id = ?1 \
    AND test = 1 AND is_type = 0 AND kind IN ('function', 'method', 'constructor')";
/// The symbols among `?2` (a JSON list) that are test code: snapshot, ids.
pub const TEST_SYMBOLS_AMONG: &str = "SELECT symbol_id FROM symbol_statistics \
    WHERE snapshot_id = ?1 AND test = 1 AND symbol_id IN (SELECT value FROM json_each(?2))";

/// The id of a kept answer: project id, key.
pub const EXPLAIN_ANSWER_ID: &str =
    "SELECT id FROM explain_answers WHERE project_id = ?1 AND answer_key = ?2";
/// Replaces the index entry of an answer: id, text, language.
pub const EXPLAIN_FTS_INSERT: &str =
    "INSERT OR REPLACE INTO explain_answers_fts (rowid, answer, lang) VALUES (?1, ?2, ?3)";
/// Deletes the index entries of answers that are gone.
pub const EXPLAIN_FTS_DELETE_ORPHANS: &str =
    "DELETE FROM explain_answers_fts WHERE rowid NOT IN (SELECT id FROM explain_answers)";
/// Merges the segments of the index into one, so no old text stays in a segment that was
/// deleted from.
pub const EXPLAIN_FTS_OPTIMIZE: &str =
    "INSERT INTO explain_answers_fts (explain_answers_fts) VALUES ('optimize')";
/// The answers of a project that hold the words, best first: match, project id, language, open
/// and close marker, words of the snippet, limit. With the order by rank and the limit the index
/// gives the snippet to the best answers only, which is the costly part.
pub const EXPLAIN_ANSWER_SEARCH: &str = "SELECT a.qualified_name, a.path, a.output, a.level, a.lang, \
    snippet(explain_answers_fts, 0, ?4, ?5, '…', ?6), a.text_digest, a.created_at \
    FROM explain_answers_fts f JOIN explain_answers a ON a.id = f.rowid \
    WHERE explain_answers_fts MATCH ?1 AND a.project_id = ?2 AND a.lang = ?3 \
    ORDER BY rank LIMIT ?7";
/// The commits that changed a file, newest first, with author, lines and tickets: path, limit.
/// The tickets are joined with a blank, which no ticket number holds.
pub const GIT_FILE_COMMITS: &str = "SELECT c.hash, c.committed, c.subject, a.pseudonym, a.display_name, f.added, f.removed, f.ranges, (SELECT group_concat(t.ticket, ' ') FROM git_tickets t WHERE t.commit_hash = c.hash) FROM git_file_changes f JOIN git_commits c ON c.hash = f.commit_hash JOIN git_authors a ON a.key = c.author_key WHERE f.path = ?1 ORDER BY c.committed DESC, c.hash LIMIT ?2";
/// The tickets named by stored commits, the newest first, with the number of commits, the last
/// commit, the number of files and of authors, and the subject of the oldest commit (the time is
/// put in front of the subject as 20 digits, so that `MIN` picks the oldest and the subject starts
/// at character 21): limit. The list is cut first, so
/// that the files are joined only for the tickets that are answered.
pub const GIT_TICKETS: &str = "SELECT l.ticket, COUNT(DISTINCT c.hash), MAX(c.committed), COUNT(DISTINCT f.path), COUNT(DISTINCT c.author_key), substr(MIN(printf('%020d%s', c.committed, c.subject)), 21) FROM (SELECT t.ticket AS ticket FROM git_tickets t JOIN git_commits c ON c.hash = t.commit_hash WHERE (?2 IS NULL OR t.pattern = ?2) GROUP BY t.ticket ORDER BY MAX(c.committed) DESC, t.ticket LIMIT ?1) l JOIN git_tickets t ON t.ticket = l.ticket JOIN git_commits c ON c.hash = t.commit_hash LEFT JOIN git_file_changes f ON f.commit_hash = c.hash GROUP BY l.ticket ORDER BY MAX(c.committed) DESC, l.ticket";
/// The commits that name a ticket, newest first, with author and all their tickets: ticket, limit.
pub const GIT_TICKET_COMMITS: &str = "SELECT c.hash, c.committed, c.subject, a.pseudonym, a.display_name, (SELECT group_concat(u.ticket, ' ') FROM git_tickets u WHERE u.commit_hash = c.hash) FROM git_tickets t JOIN git_commits c ON c.hash = t.commit_hash JOIN git_authors a ON a.key = c.author_key WHERE t.ticket = ?1 ORDER BY c.committed DESC, c.hash LIMIT ?2";
/// The changed lines of each file of each commit that names a ticket, the newest commit first;
/// files without known lines are left out: ticket, limit.
pub const GIT_TICKET_RANGES: &str = "SELECT f.path, f.commit_hash, f.ranges FROM git_tickets t JOIN git_commits c ON c.hash = t.commit_hash JOIN git_file_changes f ON f.commit_hash = c.hash WHERE t.ticket = ?1 AND f.ranges IS NOT NULL AND f.ranges <> '' ORDER BY c.committed DESC, c.hash, f.path LIMIT ?2";
/// The files a commit changed: commit hash.
pub const GIT_COMMIT_CHANGES: &str =
    "SELECT path, added, removed FROM git_file_changes WHERE commit_hash = ?1 ORDER BY path";

/// Removes the stored blame of a file: path.
pub const GIT_BLAME_DELETE: &str = "DELETE FROM git_blame_files WHERE path = ?1";
/// Stores the blame of a file: path, head, lines, time.
pub const GIT_BLAME_FILE_INSERT: &str =
    "INSERT INTO git_blame_files (path, head, lines, blamed) VALUES (?1, ?2, ?3, ?4)";
/// Stores a run of lines: path, first line, lines, author key (null if no person counts).
pub const GIT_BLAME_HUNK_INSERT: &str =
    "INSERT INTO git_blame_hunks (path, first_line, lines, author_key) VALUES (?1, ?2, ?3, ?4)";
/// Keeps the newest blames and removes the rest: how many to keep.
pub const GIT_BLAME_TRIM: &str = "DELETE FROM git_blame_files WHERE path NOT IN (SELECT path FROM git_blame_files ORDER BY blamed DESC, path LIMIT ?1)";
/// The stored blame of a file: path.
pub const GIT_BLAME_FILE_SELECT: &str = "SELECT head, lines FROM git_blame_files WHERE path = ?1";
/// The runs of lines of a stored blame with the author: path.
pub const GIT_BLAME_HUNKS_SELECT: &str = "SELECT h.first_line, h.lines, a.pseudonym, a.display_name FROM git_blame_hunks h LEFT JOIN git_authors a ON a.key = h.author_key WHERE h.path = ?1 ORDER BY h.first_line";
/// Removes every stored blame of the project.
pub const GIT_BLAME_DELETE_ALL: [&str; 2] =
    ["DELETE FROM git_blame_hunks", "DELETE FROM git_blame_files"];

/// Removes the stored knowledge distribution, persons first.
pub const GIT_KNOWLEDGE_DELETE_ALL: [&str; 3] = [
    "DELETE FROM git_knowledge_persons",
    "DELETE FROM git_knowledge_modules",
    "DELETE FROM git_knowledge_state",
];
/// Removes the persons of the stored knowledge distribution; the sums per module stay.
pub const GIT_KNOWLEDGE_DELETE_PERSONS: &str = "DELETE FROM git_knowledge_persons";
/// Stores the state: head, depth in months (0 for all), time, partial, files left out.
pub const GIT_KNOWLEDGE_STATE_INSERT: &str = "INSERT INTO git_knowledge_state (id, head, depth_months, computed, partial, files_left_out) VALUES (1, ?1, ?2, ?3, ?4, ?5)";
/// Stores a module: name, lines, files, files left out, lines of nobody, bus factor.
pub const GIT_KNOWLEDGE_MODULE_INSERT: &str = "INSERT INTO git_knowledge_modules (name, lines, files, files_left_out, nobody_lines, bus_factor) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
/// Stores a person of a module: module, author key, lines.
pub const GIT_KNOWLEDGE_PERSON_INSERT: &str =
    "INSERT INTO git_knowledge_persons (module, author_key, lines) VALUES (?1, ?2, ?3)";
/// The state: head, depth, time, partial, files left out.
pub const GIT_KNOWLEDGE_STATE_SELECT: &str = "SELECT head, depth_months, computed, partial, files_left_out FROM git_knowledge_state WHERE id = 1";
/// The modules by name: name, lines, files, files left out, lines of nobody, bus factor.
pub const GIT_KNOWLEDGE_MODULES_SELECT: &str = "SELECT name, lines, files, files_left_out, nobody_lines, bus_factor FROM git_knowledge_modules ORDER BY name";
/// The persons of the modules: module, author key, name, lines.
pub const GIT_KNOWLEDGE_PERSONS_SELECT: &str = "SELECT p.module, p.author_key, a.display_name, p.lines FROM git_knowledge_persons p JOIN git_authors a ON a.key = p.author_key";

/// The files of the newest snapshot with their commits since a time, the most commits times
/// complexity first: project, since, limit, language (`NULL` for all) (ADR 0263, package 4).
/// Commits that changed more files than the import compares carry no files and do not count.
pub const GIT_HOTSPOT_FILES: &str = "WITH n AS (SELECT f.path AS path, COUNT(*) AS commits \
    FROM git_commits c JOIN git_file_changes f ON f.commit_hash = c.hash \
    WHERE c.committed >= ?2 GROUP BY f.path) \
    SELECT t.path, n.commits, t.cc_max, NULL, t.loc, \
    (SELECT MIN(y.symbol_id) FROM files f JOIN symbol_rows s ON s.file_id = f.id \
        JOIN type_summary y ON y.snapshot_id = f.snapshot_id AND y.symbol_id = s.id \
        WHERE f.snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
        AND f.path = t.path) \
    FROM file_trend t JOIN n ON n.path = t.path \
    WHERE t.id IN (SELECT MAX(id) FROM file_trend WHERE project_id = ?1 GROUP BY path) \
    AND t.path IN (SELECT path FROM files WHERE snapshot_id = \
        (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) AND (?4 IS NULL OR language = ?4)) \
    ORDER BY n.commits * t.cc_max DESC, n.commits DESC, t.path LIMIT ?3";
/// How many files of the newest snapshot commits changed since a time: project, since, language.
pub const GIT_HOTSPOT_TOTAL: &str = "SELECT COUNT(*) FROM files WHERE snapshot_id = \
    (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
    AND path IN (SELECT f.path FROM git_commits c JOIN git_file_changes f ON f.commit_hash = c.hash \
        WHERE c.committed >= ?2) AND (?3 IS NULL OR language = ?3)";

/// The files of the newest commits since a time, oldest commit first: project, since, number of
/// commits (one more than wanted, to see a cut), language (`NULL` for all). The last column says
/// whether the file counts for the language (ADR 0263, package 4).
pub const GIT_COUPLING_COMMITS: &str = "WITH k AS (SELECT c.hash AS hash, c.committed AS committed \
    FROM git_commits c WHERE c.committed >= ?2 AND EXISTS \
        (SELECT 1 FROM git_file_changes x WHERE x.commit_hash = c.hash) \
    ORDER BY c.committed DESC, c.hash LIMIT ?3) \
    SELECT k.hash, k.committed, f.path, (?4 IS NULL OR f.path IN (SELECT path FROM files \
        WHERE snapshot_id = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) \
        AND language = ?4)) \
    FROM k JOIN git_file_changes f ON f.commit_hash = k.hash \
    ORDER BY k.committed, k.hash, f.path";
/// Whether a snapshot of a project is kept (not hidden for deletion): snapshot, project.
pub const SNAPSHOT_KEPT: &str = "SELECT COUNT(*) FROM snapshots WHERE id = ?1 AND project_id = ?2 AND base_only = 0 AND expired = 0";
/// Names a snapshot and sets its note, `null` takes them off: name, note, snapshot.
pub const SNAPSHOT_RELEASE_SET: &str =
    "UPDATE snapshots SET release_name = ?1, release_note = ?2 WHERE id = ?3";
/// Whether another snapshot of the project has this name: project, name, snapshot.
pub const RELEASE_NAME_TAKEN: &str = "SELECT COUNT(*) FROM snapshots WHERE project_id = ?1 \
    AND release_name = ?2 AND expired = 0 AND id <> ?3";
/// The releases of a project, newest first, with their totals and note: project.
pub const RELEASES: &str = "SELECT id, commit_hash, created, mode, files, symbols, refs, \
    release_name, release_note FROM snapshots WHERE project_id = ?1 \
    AND release_name IS NOT NULL AND expired = 0 ORDER BY id DESC";
/// The snapshot that has a name: project, name.
pub const RELEASE_SNAPSHOT: &str = "SELECT id FROM snapshots WHERE project_id = ?1 \
    AND release_name = ?2 AND expired = 0";

/// The naming rules of the newest snapshot of a project before another one: project, snapshot.
pub const SNAPSHOT_NAMING_BEFORE: &str = "SELECT naming_rules FROM snapshots \
    WHERE project_id = ?1 AND base_only = 0 AND id < ?2 ORDER BY id DESC LIMIT 1";
/// The annotations of a project with the kind and the name of their target: project.
pub const ANNOTATION_NAMES: &str =
    "SELECT id, target_kind, target_name FROM annotation WHERE project_id = ?1";
/// Gives an annotation another target name, unless that would clash with another annotation: name,
/// id.
pub const ANNOTATION_RENAME: &str =
    "UPDATE OR IGNORE annotation SET target_name = ?1 WHERE id = ?2";
/// The instructions that are about a module or a symbol, with the kind and name of their scope.
pub const INSTRUCTION_NAMES: &str = "SELECT id, scope_kind, scope_name FROM instruction \
    WHERE scope_kind IN ('module', 'symbol')";
/// Gives an instruction another scope name: name, id.
pub const INSTRUCTION_RENAME: &str =
    "UPDATE OR IGNORE instruction SET scope_name = ?1 WHERE id = ?2";
/// The symbol items of the reviews of a project, with the kind and name of their target.
pub const REVIEW_ITEM_NAMES: &str = "SELECT item.id, item.target_kind, item.target_name \
    FROM review_item item JOIN review ON review.id = item.review_id \
    WHERE review.project_id = ?1 AND item.item_kind = 'symbol'";
/// Gives a review item another target name, unless that would clash with another item of the
/// review: name, id.
pub const REVIEW_ITEM_RENAME: &str =
    "UPDATE OR IGNORE review_item SET target_name = ?1 WHERE id = ?2";

/// Adds a review: project, name, base, targets, base label, target label, author, created, work,
/// follows the work (0 or 1).
pub const REVIEW_INSERT: &str = "INSERT INTO review (project_id, name, base_snapshot, \
    target_snapshots, base_label, target_label, author, created, updated, work_id, follows_work) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10)";
/// Whether a project has a review of this name: project, name.
pub const REVIEW_NAME_TAKEN: &str =
    "SELECT COUNT(*) FROM review WHERE project_id = ?1 AND name = ?2";
/// One review of a project: project, id.
pub const REVIEW_BY_ID: &str = "SELECT id, project_id, name, base_snapshot, target_snapshots, \
    base_label, target_label, author, created, updated, work_id, follows_work FROM review \
    WHERE project_id = ?1 AND id = ?2";
/// The reviews of a project, newest first: project.
pub const REVIEWS: &str = "SELECT id, project_id, name, base_snapshot, target_snapshots, \
    base_label, target_label, author, created, updated, work_id, follows_work FROM review \
    WHERE project_id = ?1 ORDER BY id DESC";
/// How many items each review of a project has and how many of them are checked: project.
pub const REVIEW_COUNTS: &str = "SELECT review.id, COUNT(item.id), \
    COALESCE(SUM(item.state = 'checked'), 0) FROM review \
    LEFT JOIN review_item item ON item.review_id = review.id \
    WHERE review.project_id = ?1 GROUP BY review.id ORDER BY review.id DESC";
/// Deletes a review with its items: project, id.
pub const REVIEW_DELETE: &str = "DELETE FROM review WHERE project_id = ?1 AND id = ?2";
/// Adds an item that nobody has looked at (one that is listed twice is added once): review, item kind, target kind, name, parameters.
pub const REVIEW_ITEM_INSERT: &str = "INSERT OR IGNORE INTO review_item (review_id, item_kind, \
    target_kind, target_name, target_params, state, freshness) \
    VALUES (?1, ?2, ?3, ?4, ?5, 'open', 'current')";
/// The items of a review in the order they were added: review.
pub const REVIEW_ITEMS: &str = "SELECT item_kind, target_kind, target_name, target_params, \
    state, freshness, content_hash, signature_hash, loc, cc, checked_at, author, note, \
    env_hash FROM review_item WHERE review_id = ?1 ORDER BY id";
/// Sets what the person did with an item: state, freshness, hashes, loc, cc, checked time, author,
/// note, environment hash, review, item kind, target kind, name, parameters.
pub const REVIEW_ITEM_SET: &str = "UPDATE review_item SET state = ?1, freshness = ?2, \
    content_hash = ?3, signature_hash = ?4, loc = ?5, cc = ?6, checked_at = ?7, author = ?8, \
    note = ?9, env_hash = ?10 WHERE review_id = ?11 AND item_kind = ?12 AND target_kind = ?13 \
    AND target_name = ?14 AND target_params = ?15";
/// Gives a review another scope and marks it as changed: base, target ids, base label, target
/// label, time, review.
pub const REVIEW_SCOPE_SET: &str = "UPDATE review SET base_snapshot = ?1, target_snapshots = ?2, \
    base_label = ?3, target_label = ?4, updated = ?5 WHERE id = ?6";
/// Marks a review as changed: time, review.
pub const REVIEW_TOUCH: &str = "UPDATE review SET updated = ?1 WHERE id = ?2";
// The candidate queries share their six first parameters: snapshot, project, label of the origin
// of level 1, whether tests count (0 or 1), path prefix (empty for none) and the kinds as JSON
// (`[]` for all). Both also take the older snapshot that "changed" is measured against (0 for
// none) as their last parameter: a symbol is changed if that snapshot has no symbol with the
// same name, path, signature and content hash.
/// A page of the work list, most important first (symbols in hotspot files in their order, then
/// public symbols, then the longest): the six shared parameters, then the states as JSON numbers
/// (0 missing, 1 outdated, 2 current), the limit, the offset, the older snapshot (see above) and
/// the hotspot paths as a JSON array of strings (`[]` for none). Yields id, kind, name, path,
/// first line, last line, hash, state and the kept text, note, hash, client, revision and time.
pub const AGENT_CANDIDATES: &str = "SELECT s.id, s.kind, s.qualified_name, f.path, s.start_line, \
    s.end_line, s.content_hash, \
    CASE WHEN a.id IS NULL THEN 0 WHEN a.content_hash <> s.content_hash THEN 1 ELSE 2 END, \
    a.body, a.change_note, a.content_hash, a.client_name, a.revision, a.written_at \
    FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
    LEFT JOIN agent_explanations a ON a.project_id = ?2 AND a.qualified_name = s.qualified_name \
        AND a.path = f.path AND a.signature = COALESCE(s.signature, '') \
    WHERE s.origin = ?3 AND s.content_hash IS NOT NULL AND (?4 <> 0 OR s.is_test = 0) \
    AND (?5 = '' OR substr(f.path, 1, length(?5)) = ?5) \
    AND (?6 = '[]' OR s.kind IN (SELECT value FROM json_each(?6))) \
    AND (?10 = 0 OR NOT EXISTS (SELECT 1 FROM symbol_rows b \
        JOIN files bf ON bf.id = b.file_id AND bf.snapshot_id = ?10 \
        WHERE b.origin = ?3 AND b.qualified_name = s.qualified_name AND bf.path = f.path \
        AND COALESCE(b.signature, '') = COALESCE(s.signature, '') AND b.content_hash = s.content_hash)) \
    AND CASE WHEN a.id IS NULL THEN 0 WHEN a.content_hash <> s.content_hash THEN 1 ELSE 2 END \
        IN (SELECT value FROM json_each(?7)) \
    ORDER BY COALESCE((SELECT MIN(h.key) FROM json_each(?11) h WHERE h.value = f.path), 1000000), \
    (s.visibility = 'public') DESC, (s.end_line - s.start_line) DESC, s.id \
    LIMIT ?8 OFFSET ?9";
/// How many symbols stand in each state, for the filters of `AGENT_CANDIDATES` without the states:
/// the six shared parameters; yields the state and the count.
pub const AGENT_CANDIDATE_COUNTS: &str = "SELECT \
    CASE WHEN a.id IS NULL THEN 0 WHEN a.content_hash <> s.content_hash THEN 1 ELSE 2 END, \
    COUNT(*) FROM symbol_rows s \
    JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
    LEFT JOIN agent_explanations a ON a.project_id = ?2 AND a.qualified_name = s.qualified_name \
        AND a.path = f.path AND a.signature = COALESCE(s.signature, '') \
    WHERE s.origin = ?3 AND s.content_hash IS NOT NULL AND (?4 <> 0 OR s.is_test = 0) \
    AND (?5 = '' OR substr(f.path, 1, length(?5)) = ?5) \
    AND (?6 = '[]' OR s.kind IN (SELECT value FROM json_each(?6))) \
    AND (?7 = 0 OR NOT EXISTS (SELECT 1 FROM symbol_rows b \
        JOIN files bf ON bf.id = b.file_id AND bf.snapshot_id = ?7 \
        WHERE b.origin = ?3 AND b.qualified_name = s.qualified_name AND bf.path = f.path \
        AND COALESCE(b.signature, '') = COALESCE(s.signature, '') AND b.content_hash = s.content_hash)) GROUP BY 1";
/// One symbol of a snapshot by its id: snapshot, id, label of the origin of level 1; yields name,
/// path, signature (empty if none), kind and content hash. A symbol without a hash has no text of
/// its own and is not found.
pub const AGENT_TARGET: &str = "SELECT s.qualified_name, f.path, COALESCE(s.signature, ''), s.kind, \
    s.content_hash FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?1 \
    WHERE s.id = ?2 AND s.origin = ?3 AND s.content_hash IS NOT NULL";
/// Deletes the texts of symbols that the snapshot does not have: project, snapshot. Only the newest
/// snapshot of the project counts, so no other snapshot can make it delete the texts of a project.
pub const AGENT_PRUNE: &str = "DELETE FROM agent_explanations WHERE project_id = ?1 \
    AND ?2 = (SELECT MAX(id) FROM snapshots WHERE project_id = ?1 AND base_only = 0) AND NOT EXISTS \
    (SELECT 1 FROM symbol_rows s JOIN files f ON f.id = s.file_id AND f.snapshot_id = ?2 \
     WHERE s.qualified_name = agent_explanations.qualified_name AND f.path = agent_explanations.path \
     AND COALESCE(s.signature, '') = agent_explanations.signature)";
/// The kept text of a symbol: project, name, path, signature; yields id, hash, client, text, note
/// and revision.
pub const AGENT_EXISTING: &str = "SELECT id, content_hash, client_name, body, change_note, revision \
    FROM agent_explanations WHERE project_id = ?1 AND qualified_name = ?2 AND path = ?3 AND signature = ?4";
/// Number of texts of a project: project id.
pub const AGENT_COUNT: &str = "SELECT COUNT(*) FROM agent_explanations WHERE project_id = ?1";
/// Stores a new text: project, name, path, signature, kind, hash, text, note, client, revision, time.
/// Inserts nothing for a project that does not exist.
pub const AGENT_INSERT: &str = "INSERT INTO agent_explanations \
    (project_id, qualified_name, path, signature, kind, content_hash, body, change_note, client_name, revision, written_at) \
    SELECT id, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11 FROM projects WHERE id = ?1";
/// Replaces the text of a row: id, hash, text, note, client, revision, time.
pub const AGENT_REPLACE: &str = "UPDATE agent_explanations SET content_hash = ?2, body = ?3, \
    change_note = ?4, client_name = ?5, revision = ?6, written_at = ?7 WHERE id = ?1";
/// The text kept for a symbol: project, name, path, signature; yields hash, client, text, note,
/// revision and time.
pub const AGENT_KEPT: &str = "SELECT content_hash, client_name, body, change_note, revision, written_at \
    FROM agent_explanations WHERE project_id = ?1 AND qualified_name = ?2 AND path = ?3 AND signature = ?4";
/// Deletes the text kept for a symbol: project, name, path, signature.
pub const AGENT_FORGET: &str = "DELETE FROM agent_explanations \
    WHERE project_id = ?1 AND qualified_name = ?2 AND path = ?3 AND signature = ?4";

/// The content hash of a file in a snapshot: snapshot, path.
pub const FILE_HASH_BY_PATH: &str =
    "SELECT content_hash FROM files WHERE snapshot_id = ?1 AND path = ?2";

/// Marks a snapshot as a state of a work (ADR 0315): it becomes a base snapshot of that work:
/// work id, snapshot id, project id. Only a snapshot of the project that no work owns yet.
pub const WORK_STATE_MARK: &str = "UPDATE snapshots SET base_only = 1, work_id = ?1 \
    WHERE id = ?2 AND project_id = ?3 AND work_id IS NULL";
/// Hides the states of one work beyond its newest ones: work id, number to keep.
/// The state of the fork commit of the work is no newest state: it stays until the work is swept
/// (a work without fork commit has none).
pub const WORK_STATES_EXPIRE: &str = "UPDATE snapshots SET expired = 1 \
    WHERE work_id = ?1 AND expired = 0 AND id NOT IN \
    (SELECT id FROM snapshots WHERE work_id = ?1 AND expired = 0 AND (commit_hash IS NOT \
    (SELECT fork_commit FROM agent_work WHERE id = ?1) OR \
    (SELECT fork_commit FROM agent_work WHERE id = ?1) IS NULL) ORDER BY id DESC LIMIT ?2) \
    AND (commit_hash IS NOT (SELECT fork_commit FROM agent_work WHERE id = ?1) OR \
    (SELECT fork_commit FROM agent_work WHERE id = ?1) IS NULL)";
/// Hides the states of the works of a project that ended before a time: project id, time.
pub const WORK_STATES_EXPIRE_ENDED: &str = "UPDATE snapshots SET expired = 1 \
    WHERE project_id = ?1 AND expired = 0 AND work_id IN \
    (SELECT id FROM agent_work WHERE project_id = ?1 AND ended IS NOT NULL AND ended < ?2)";
/// Adds a work in the phase `work`: project id, kind, name, time.
pub const WORK_INSERT: &str = "INSERT INTO agent_work (project_id, kind, name, phase, created, updated) \
    VALUES (?1, ?2, ?3, 'work', ?4, ?4)";
/// The work of a project by kind and name: project id, kind, name.
pub const WORK_BY_NAME: &str = "SELECT id, project_id, kind, name, phase, fork_commit, task_text, \
    task_source, created, updated, ended, end_commit FROM agent_work WHERE project_id = ?1 AND kind = ?2 AND name = ?3 \
    ORDER BY (phase IN ('done', 'dropped')), id DESC LIMIT 1";
/// One work of a project: project id, work id.
pub const WORK_BY_ID: &str = "SELECT id, project_id, kind, name, phase, fork_commit, task_text, \
    task_source, created, updated, ended, end_commit FROM agent_work WHERE project_id = ?1 AND id = ?2";
/// The works of a project, the newest change first: project id.
pub const WORKS: &str = "SELECT id, project_id, kind, name, phase, fork_commit, task_text, \
    task_source, created, updated, ended, end_commit FROM agent_work WHERE project_id = ?1 \
    ORDER BY updated DESC, id DESC";
/// Sets the phase and the end time of a work: phase, end time or NULL, time, project id, work id.
pub const WORK_PHASE_SET: &str = "UPDATE agent_work SET phase = ?1, ended = ?2, updated = ?3 \
    WHERE project_id = ?4 AND id = ?5";
/// Sets the tip a work ended on: commit, time, project id, work id.
pub const WORK_END_SET: &str = "UPDATE agent_work SET end_commit = ?1, updated = ?2 \
    WHERE project_id = ?3 AND id = ?4";
/// Sets the fork point of a work: commit, time, project id, work id.
pub const WORK_FORK_SET: &str = "UPDATE agent_work SET fork_commit = ?1, updated = ?2 \
    WHERE project_id = ?3 AND id = ?4";
/// Sets the task of a work: text or NULL, source or NULL, time, project id, work id.
pub const WORK_TASK_SET: &str = "UPDATE agent_work SET task_text = ?1, task_source = ?2, updated = ?3 \
    WHERE project_id = ?4 AND id = ?5";

/// Sets or replaces the objection to an item: kind, reason, content hash, signature hash, loc, cc,
/// author, created, review, item kind, target kind, name, parameters.
pub const REVIEW_OBJECTION_SET: &str = "INSERT OR REPLACE INTO review_objection (item_id, kind, \
    reason, content_hash, signature_hash, loc, cc, author, created) \
    SELECT id, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8 FROM review_item WHERE review_id = ?9 AND item_kind = ?10 \
    AND target_kind = ?11 AND target_name = ?12 AND target_params = ?13";
/// Takes the objection to an item away: review, item kind, target kind, name, parameters.
pub const REVIEW_OBJECTION_DELETE: &str = "DELETE FROM review_objection WHERE item_id IN \
    (SELECT id FROM review_item WHERE review_id = ?1 AND item_kind = ?2 AND target_kind = ?3 \
    AND target_name = ?4 AND target_params = ?5)";
/// Makes a checked item open again, keeping its note: review, item kind, target kind, name,
/// parameters.
pub const REVIEW_ITEM_REOPEN: &str = "UPDATE review_item SET state = 'open', freshness = 'current', \
    content_hash = NULL, signature_hash = NULL, loc = NULL, cc = NULL, checked_at = NULL, \
    env_hash = NULL WHERE review_id = ?1 AND item_kind = ?2 AND target_kind = ?3 \
    AND target_name = ?4 AND target_params = ?5 AND state = 'checked'";
/// The objections of a review in the order of its items: review.
pub const REVIEW_OBJECTIONS: &str = "SELECT item.item_kind, item.target_kind, item.target_name, \
    item.target_params, o.kind, o.reason, o.content_hash, o.signature_hash, o.loc, o.cc, o.author, o.created \
    FROM review_objection o JOIN review_item item ON item.id = o.item_id \
    WHERE item.review_id = ?1 ORDER BY item.id";
