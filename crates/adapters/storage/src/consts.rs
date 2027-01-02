//! Fixed values of the storage adapter. SQL statements live in `sql`.

use codeskimr_application::ports::ReachFilter;

/// Schema migrations in order; the position plus one is the schema version.
pub const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    include_str!("../migrations/0002_credential_reference.sql"),
    include_str!("../migrations/0003_fingerprints.sql"),
    include_str!("../migrations/0004_shared_rows.sql"),
    include_str!("../migrations/0005_reference_verified.sql"),
    include_str!("../migrations/0006_level2_consent.sql"),
    include_str!("../migrations/0007_tool_reports.sql"),
    include_str!("../migrations/0008_naming_rules.sql"),
    include_str!("../migrations/0009_parse_times.sql"),
    include_str!("../migrations/0010_coupling_rows.sql"),
    include_str!("../migrations/0011_pending_references.sql"),
    include_str!("../migrations/0012_layer_directions.sql"),
    include_str!("../migrations/0013_scan_warnings.sql"),
    include_str!("../migrations/0014_symbol_origin.sql"),
    include_str!("../migrations/0015_annotations.sql"),
    include_str!("../migrations/0016_symbol_content_hash.sql"),
    include_str!("../migrations/0017_scan_reports.sql"),
    include_str!("../migrations/0018_snapshot_left_out.sql"),
    include_str!("../migrations/0019_ambiguous_places.sql"),
    include_str!("../migrations/0020_symbol_statistics.sql"),
    include_str!("../migrations/0021_snapshot_skipped_files.sql"),
    include_str!("../migrations/0022_project_removing.sql"),
    include_str!("../migrations/0023_level2_failed_workspaces.sql"),
    include_str!("../migrations/0024_project_scope.sql"),
    include_str!("../migrations/0025_scan_history.sql"),
    include_str!("../migrations/0026_scan_log.sql"),
    include_str!("../migrations/0027_scan_steps.sql"),
    include_str!("../migrations/0028_accepted_loss.sql"),
    include_str!("../migrations/0029_file_syntax_errors.sql"),
    include_str!("../migrations/0030_statistics_by_source.sql"),
    include_str!("../migrations/0031_file_syntax_problems.sql"),
    include_str!("../migrations/0032_project_settings.sql"),
    include_str!("../migrations/0033_crate_roots.sql"),
    include_str!("../migrations/0034_symbol_is_test.sql"),
    include_str!("../migrations/0035_scan_program_version.sql"),
    include_str!("../migrations/0036_symbol_is_entry.sql"),
    include_str!("../migrations/0037_instructions.sql"),
    include_str!("../migrations/0038_instruction_approved_by.sql"),
    include_str!("../migrations/0039_snapshot_expired.sql"),
    include_str!("../migrations/0040_statistics_languages.sql"),
    include_str!("../migrations/0041_level2_container.sql"),
    include_str!("../migrations/0042_trend_points.sql"),
    include_str!("../migrations/0043_file_trend.sql"),
    include_str!("../migrations/0044_pending_arguments.sql"),
    include_str!("../migrations/0045_extension_methods.sql"),
    include_str!("../migrations/0046_member_links.sql"),
    include_str!("../migrations/0047_source_generation.sql"),
    include_str!("../migrations/0048_level2_language_time.sql"),
    include_str!("../migrations/0049_drift_figures.sql"),
    include_str!("../migrations/0050_file_legacy_text.sql"),
    include_str!("../migrations/0051_symbol_test_reach.sql"),
    include_str!("../migrations/0052_explain_answers.sql"),
    include_str!("../migrations/0053_scan_report_changed_at.sql"),
    include_str!("../migrations/0054_explain_answers_fts.sql"),
    include_str!("../migrations/0055_reach_count_failed.sql"),
    include_str!("../migrations/0056_convention_figures.sql"),
    include_str!("../migrations/0057_symbol_return_type.sql"),
    include_str!("../migrations/0058_annotation_origin.sql"),
    include_str!("../migrations/0059_annotation_origin_check.sql"),
    include_str!("../migrations/0060_scan_refs.sql"),
    include_str!("../migrations/0061_git_history.sql"),
    include_str!("../migrations/0062_git_ticket_settings.sql"),
    include_str!("../migrations/0063_generic_arity.sql"),
    include_str!("../migrations/0064_layer_level.sql"),
    include_str!("../migrations/0065_git_blame.sql"),
    include_str!("../migrations/0066_snapshot_release.sql"),
    include_str!("../migrations/0068_agent_explanations.sql"),
    include_str!("../migrations/0069_review.sql"),
    include_str!("../migrations/0070_git_knowledge.sql"),
    include_str!("../migrations/0071_git_tickets_ticket_index.sql"),
    include_str!("../migrations/0072_git_tickets_pattern.sql"),
    include_str!("../migrations/0073_convention_places.sql"),
    include_str!("../migrations/0074_scan_origin.sql"),
    include_str!("../migrations/0075_instruction_decision.sql"),
    include_str!("../migrations/0076_file_check_data.sql"),
    include_str!("../migrations/0077_snapshot_base_only.sql"),
    include_str!("../migrations/0078_agent_work.sql"),
    include_str!("../migrations/0079_review_work.sql"),
    include_str!("../migrations/0080_work_name_reuse.sql"),
];

/// The value of `layers.level` for a layer in the side lane (ADR 0280); row numbers start at 1.
pub const SIDE_LEVEL_COLUMN: i64 = 0;

/// The keys of the Git history settings in `project_settings` (ADR 0263).
pub const SETTING_GIT_ENABLED: &str = "git_history_enabled";
/// The depth in months; 0 reads all of the history.
pub const SETTING_GIT_DEPTH: &str = "git_history_depth_months";
/// The position of the author display in `AuthorDisplay::ALL`.
pub const SETTING_GIT_DISPLAY: &str = "git_history_author_display";
/// Whether names may leave in REST, MCP and exports.
pub const SETTING_GIT_NAMES_OUT: &str = "git_history_names_in_exports";
/// What the key of a person in one module starts with (ADR 0263, package 5).
pub const GIT_KNOWLEDGE_KEY_PREFIX: &str = "M-";
/// How many hexadecimal characters of the keyed hash that key holds.
pub const GIT_KNOWLEDGE_KEY_HEX: usize = 8;
/// The byte between the author key and the module name when the key of a person in a module is
/// made.
pub const GIT_KNOWLEDGE_KEY_SEPARATOR: u8 = 0;
/// What a pseudonym of an author starts with.
pub const GIT_PSEUDONYM_PREFIX: &str = "P-";
/// How many hexadecimal characters of the author key a pseudonym starts with.
pub const GIT_PSEUDONYM_MIN_HEX: usize = 8;
/// How many more characters a pseudonym takes when another author has the same one.
pub const GIT_PSEUDONYM_STEP_HEX: usize = 4;
/// The most characters of the author key a pseudonym takes (the key itself has 64).
pub const GIT_PSEUDONYM_MAX_HEX: usize = 64;

/// The key of the number of last scans a project lists in `project_settings` (ADR 0155).
pub const SETTING_RECENT_COUNT: &str = "recent_count";
/// The number of last scans a store keeps when the caller sets none (`scans.recent_count`).
pub const RECENT_SCANS_DEFAULT: u32 = 5;

/// Files changed by a scan that found nothing changed (ADR 0093).
pub const UNCHANGED_FILES: u32 = 0;

/// Name of the pragma that holds the schema version.
pub const PRAGMA_USER_VERSION: &str = "user_version";
/// Name of the pragma that selects the journal mode.
pub const PRAGMA_JOURNAL_MODE: &str = "journal_mode";
/// Write-ahead logging: readers do not block the single writer (blueprint 6.2).
pub const JOURNAL_MODE_WAL: &str = "WAL";
/// Name of the pragma that turns on foreign key checks.
pub const PRAGMA_FOREIGN_KEYS: &str = "foreign_keys";
/// Name of the pragma that sets the durability level.
pub const PRAGMA_SYNCHRONOUS: &str = "synchronous";
/// With WAL, `NORMAL` is durable enough and much faster than `FULL`.
pub const SYNCHRONOUS_NORMAL: &str = "NORMAL";
/// Name of the pragma that sets the page cache size.
pub const PRAGMA_CACHE_SIZE: &str = "cache_size";
/// Page cache of 64 MiB (a negative value is a size in KiB): a scan writes many rows and their
/// indexes in one transaction, and the default cache of 2 MiB spills to the file.
pub const CACHE_SIZE_KIB: i64 = -65_536;
/// Name of the pragma that selects where temporary tables and indexes live.
pub const PRAGMA_TEMP_STORE: &str = "temp_store";
/// Temporary structures of a statement stay in memory.
pub const TEMP_STORE_MEMORY: i64 = 2;
/// How long a connection waits for a lock before reporting a conflict.
/// Fixed time (ADR 0221): a lock that stays is reported as a conflict.
pub const BUSY_TIMEOUT_MS: u64 = 5_000;
/// Name of the pragma that changes when another connection commits.
pub const PRAGMA_DATA_VERSION: &str = "data_version";
/// Name of the pragma that reports how many pages the database file has.
pub const PRAGMA_PAGE_COUNT: &str = "page_count";
/// Name of the pragma that reports the size of a page of the database file in bytes.
pub const PRAGMA_PAGE_SIZE: &str = "page_size";
/// Name of the pragma that reports how many pages of the database file nothing uses.
pub const PRAGMA_FREELIST_COUNT: &str = "freelist_count";
/// Name of the pragma that caps how many pages the database file may have.
pub const PRAGMA_MAX_PAGE_COUNT: &str = "max_page_count";
/// How often switching a new file to the write-ahead log is tried again while another connection
/// holds the file. `SQLite` reports that case at once, without calling the busy handler.
/// Fixed limit (ADR 0221): bounds the tries to switch the journal mode.
pub const WAL_SWITCH_ATTEMPTS: u32 = 100;
/// Pause between two tries to switch to the write-ahead log.
/// Fixed time (ADR 0221): pause between two tries.
pub const WAL_SWITCH_PAUSE_MS: u64 = 20;
/// Name of the pragma that limits the size the write-ahead log keeps after a checkpoint.
pub const PRAGMA_JOURNAL_SIZE_LIMIT: &str = "journal_size_limit";
/// The size the write-ahead log file keeps once it is reset: 256 MiB (ADR 0133). Without a limit the
/// file keeps the size of the largest write, which was more than 10 GB for a large full scan.
/// Fixed limit (ADR 0221): ADR 0133 sets it.
pub const WAL_SIZE_LIMIT_BYTES: i64 = 256 * 1024 * 1024;
/// Name of the pragma that moves the write-ahead log into the file.
pub const PRAGMA_WAL_CHECKPOINT: &str = "wal_checkpoint";
/// The mode that also cuts the write-ahead log file to nothing.
pub const WAL_CHECKPOINT_TRUNCATE: &str = "TRUNCATE";
/// How long the cut of the write-ahead log waits for a reader that holds it, in milliseconds.
/// Fixed time (ADR 0221): a reader that holds the log is given up.
pub const WAL_TRUNCATE_WAIT_MS: u64 = 5_000;
/// Free disk space that shrinking a file needs, as a multiple of its used bytes: the new file and
/// the log that grows while it is written (ADR 0133).
pub const COMPACT_SPACE_FACTOR: u64 = 2;
/// Free disk space that shrinking a file needs besides that: 1 GiB.
pub const COMPACT_SPACE_RESERVE: u64 = 1024 * 1024 * 1024;
/// The statement that writes the file anew without its free pages.
pub const VACUUM: &str = "VACUUM";
/// Log event: the write-ahead log could not be cut after the scan (a reader holds it; no error).
pub const LOG_WAL_NOT_TRUNCATED: &str = "wal_not_truncated";

/// Stored form of `ProjectSource::Folder`.
pub const SOURCE_FOLDER: &str = "folder";
/// Stored form of `ProjectSource::Git`.
pub const SOURCE_GIT: &str = "git";

/// Between the address and the sub path in the stored location of a Git sub project: a control
/// character, which neither an address nor a sub path can hold.
pub const SUB_LOCATION_SEPARATOR: char = '\u{1f}';
/// Stored branch of a folder source, which has none.
pub const NO_BRANCH: &str = "";
/// Stored credential name of a source that uses none (a folder, or Git with the system's helper).
pub const NO_CREDENTIAL: &str = "";

/// Escapes `LIKE` wildcards in search queries.
pub const LIKE_ESCAPE: char = '\\';
/// `LIKE` wildcard for any run of characters.
pub const LIKE_ANY: char = '%';
/// `LIKE` wildcard for exactly one character.
pub const LIKE_ONE: char = '_';
/// Every separator that may stand between the parts of a qualified name in a search text: the dot
/// of most languages and the `::` of Rust and C++.
/// A search text with one of them also looks at the owner.
pub const QUALIFIED_SEPARATORS: [&str; 2] = [".", "::"];

/// The first id of an empty database.
pub const FIRST_ID: u64 = 1;
/// Distance between the highest stored id and the next free one.
pub const ID_STEP: u64 = 1;
/// Id of the first project of a fresh database.
pub const FIRST_PROJECT_ID: u64 = 1;
/// Position of the first layer, namespace or migration in their lists.
pub const FIRST_POSITION: i64 = 0;
/// Version of the first schema migration.
pub const FIRST_VERSION: i64 = 1;

/// Index of the first column of a row.
pub const FIRST_COLUMN: usize = 0;
/// Distance between two neighbouring columns.
pub const COLUMN_STEP: usize = 1;
/// Kinds that get an entry in `type_summary`.
pub const TYPE_KINDS: &[codeskimr_domain::SymbolKind] = &[
    codeskimr_domain::SymbolKind::Class,
    codeskimr_domain::SymbolKind::Interface,
    codeskimr_domain::SymbolKind::Trait,
    codeskimr_domain::SymbolKind::Record,
    codeskimr_domain::SymbolKind::Struct,
    codeskimr_domain::SymbolKind::Enum,
    codeskimr_domain::SymbolKind::Union,
];
/// Checks foreign keys at commit instead of per statement, so new rows may refer to carried ones.
pub const PRAGMA_DEFER_FOREIGN_KEYS: &str = "defer_foreign_keys";
/// Value that turns a boolean pragma on.
pub const PRAGMA_ON: bool = true;
/// Weight of one reference in the layer graph.
pub const EDGE_STEP: u32 = 1;
/// How many columns give the range of a reference: start line and column, end line and column.
pub const SPAN_COLUMN_COUNT: usize = 4;

/// Bits of a fingerprint hash; the column holds them as a signed integer of the same width.
pub const HASH_BYTES: usize = 8;
/// A percentage is this many percent points of the whole.
pub const PERCENT_BASE: u64 = 100;
/// How far the stored frequency of a hash is counted when the rarest hashes of a query are picked;
/// above it a hash is common enough, and counting on would only cost time.
pub const FREQUENCY_CAP: i64 = 200;
/// The smallest number of hashes a function must hold to be counted, when every one counts.
pub const NO_MINIMUM: i64 = 0;
/// Opens the JSON list that carries the values of an `IN` condition.
pub const JSON_LIST_OPEN: char = '[';
/// Closes the JSON list.
pub const JSON_LIST_CLOSE: char = ']';
/// Separates the values of the JSON list.
pub const JSON_LIST_SEPARATOR: char = ',';
/// Around a text in a JSON list.
pub const JSON_TEXT_QUOTE: char = '"';
/// The letter after the escape that starts a four-digit hexadecimal code in JSON text.
pub const JSON_UNICODE_MARKER: char = 'u';
/// The shifts that pick the four hexadecimal digits of a code, highest first.
pub const HEX_DIGIT_SHIFTS: [u32; 4] = [12, 8, 4, 0];
/// The base of the hexadecimal digits.
pub const HEX_RADIX: u32 = 16;
/// The value of one hexadecimal digit, as a mask.
pub const HEX_DIGIT_MASK: u32 = 0xF;
/// The character that starts an escape in JSON text.
pub const JSON_ESCAPE: char = '\\';
/// Kinds of members that are written apart from their type and found again by their name (a method
/// of an `impl` or a local class in another file).
pub const APART_MEMBER_KINDS: &[codeskimr_domain::SymbolKind] = &[
    codeskimr_domain::SymbolKind::Method,
    codeskimr_domain::SymbolKind::Property,
];
/// The longest separator between the name of a type and of its member (`::`, `=>`, `.`), in
/// characters.
/// Fixed limit (ADR 0221): longest separator of the supported languages.
pub const MEMBER_SEPARATOR_MAX: usize = 2;
/// Containers that appear in the explorer tree next to the types of `TYPE_KINDS`.
pub const CONTAINER_KINDS: &[codeskimr_domain::SymbolKind] = &[
    codeskimr_domain::SymbolKind::Namespace,
    codeskimr_domain::SymbolKind::Module,
];

/// Stored label of `Receiver::Typed`.
pub const RECEIVER_TYPED: &str = "typed";
/// Stored label of `Receiver::Named`.
pub const RECEIVER_NAMED: &str = "named";
/// Stored label of `Receiver::Own`.
pub const RECEIVER_OWN: &str = "own";
/// Stored label of `Receiver::Base`.
pub const RECEIVER_BASE: &str = "base";
/// Stored label of `Receiver::Unknown`.
pub const RECEIVER_UNKNOWN: &str = "unknown";
/// Stored label of `Receiver::Root`.
pub const RECEIVER_ROOT: &str = "root";
/// Stored label of `Receiver::Call`.
pub const RECEIVER_CALL: &str = "call";
/// Stored label of `Receiver::Chain`; the names are joined by `NAME_SEPARATOR`.
pub const RECEIVER_CHAIN: &str = "chain";
/// Stored label of `Receiver::Page`; the names are joined by `NAME_SEPARATOR`.
pub const RECEIVER_PAGE: &str = "page";
/// Stored label of `Receiver::Namespace`.
pub const RECEIVER_NAMESPACE: &str = "namespace";
/// Stored label of `Receiver::Free`.
pub const RECEIVER_FREE: &str = "free";

/// Below this many new references the indexes stay in place while rows are added, unless no
/// reference is stored yet (the first scan of a project).
pub const BULK_REFERENCES_MIN: usize = 20_000;
/// The indexes are built again after the load when the new references are at least this share of
/// the stored ones, expressed as "one in N" (a load of half the table or more).
pub const BULK_REFERENCES_SHARE_DIVISOR: usize = 2;

/// Position of the kind in a row of `REFERENCE_TARGETS`.
pub const REFERENCE_KIND_COLUMN: usize = 2;

/// Below this many new fingerprints the index by hash stays in place while rows are added, unless
/// no fingerprint is stored yet (the first scan of a project).
pub const BULK_FINGERPRINTS_MIN: usize = 200_000;

/// Separates names in a text that is handed to SQL as a list of names (the unit separator, which
/// no name holds).
pub const NAME_SEPARATOR: char = '\u{1f}';
/// Separates the ids of the target snapshots of a review in the column `target_snapshots`.
pub const TARGET_IDS_SEPARATOR: char = ',';
/// Stored kind of a review item that is a symbol.
pub const ITEM_KIND_SYMBOL: &str = "symbol";
/// Stored kind of a review item that is a file.
pub const ITEM_KIND_FILE: &str = "file";

/// Seconds in a day, to turn the retention of dismissed alerts into a time.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Separates the labels of the changed parts of a symbol in the column `alert.changes`.
pub const CHANGE_SEPARATOR: char = ',';
/// The id that a new annotation has in the check for a second critical mark (no annotation has it).
pub const NO_ANNOTATION: i64 = 0;

/// How many indexes the alert step needs (`ENSURE_STATE_INDEXES`).
pub const STATE_INDEX_COUNT: i64 = 3;

/// Log event: the extra read connection of a long read could not be opened; the read runs on the
/// shared connection and holds up the other queries.
pub const LOG_READ_CONNECTION_UNAVAILABLE: &str = "read_connection_unavailable";

/// How many snapshots keep their namespace graph and their statistics facts in memory at once.
pub const KEPT_BUILDS: usize = 2;
/// How many walks of usages and impact keep their references in memory at once: the reads of one
/// question to the screen (both directions, the direct usages, the impact).
pub const KEPT_WALKS: usize = 4;

/// The names of the parameters of the statements over `symbol_statistics`.
pub const PARAM_SNAPSHOT: &str = ":snapshot";
/// The group of kinds of a ranking: 1 for types, 0 for callables, NULL for both.
pub const PARAM_IS_TYPE: &str = ":is_type";
/// The language of a ranking, NULL for all.
pub const PARAM_LANGUAGE: &str = ":language";
/// Whether test code counts: 1 if it does.
pub const PARAM_TESTS: &str = ":tests";
/// The wanted assessment of an unused symbol as a number, NULL for all.
pub const PARAM_ASSESSMENT: &str = ":assessment";
/// The languages whose usages are an approximation, each between two unit separators.
pub const PARAM_APPROXIMATE: &str = ":approximate";
/// The first visibility that makes an unused symbol "very likely unused".
pub const PARAM_HIDDEN_FIRST: &str = ":hidden_first";
/// The second visibility that makes an unused symbol "very likely unused".
pub const PARAM_HIDDEN_SECOND: &str = ":hidden_second";
/// The third visibility that makes an unused symbol "very likely unused".
pub const PARAM_HIDDEN_THIRD: &str = ":hidden_third";
/// The most rows of a ranking.
pub const PARAM_LIMIT: &str = ":limit";
/// The ids of the symbols to read, as a JSON list.
pub const PARAM_IDS: &str = ":ids";
/// The number of an assessment in the order of its variants: very likely unused.
pub const ASSESSMENT_NUMBER_LIKELY: i64 = 0;
/// The number of an assessment: public.
pub const ASSESSMENT_NUMBER_PUBLIC: i64 = 1;
/// The number of an assessment: approximate.
pub const ASSESSMENT_NUMBER_APPROXIMATE: i64 = 2;

/// How often the numbers of the statistics are counted on a connection of their own before they
/// are counted under the write lock: a write that comes in meanwhile makes the count useless.
pub const COUNT_ATTEMPTS: u32 = 3;

/// The tables that hold the counted numbers of the statistics (`symbol_statistics` and the ones
/// next to it), copied as temporary tables when the numbers cannot be stored.
pub const STATISTICS_TABLES: &[&str] = &[
    "symbol_statistics",
    "statistics_facets",
    "statistics_complexity",
    "statistics_languages",
    "snapshot_statistics",
    "symbol_test_reach",
];
/// How a table is created in the schema of the file, and how it is created as a temporary one.
pub const CREATE_TABLE_PREFIX: &str = "CREATE TABLE ";
/// How a temporary table is created: replaces [`CREATE_TABLE_PREFIX`] in a copied statement.
pub const CREATE_TEMP_TABLE_PREFIX: &str = "CREATE TEMP TABLE ";
/// The start of the statement that drops a temporary table, which the name follows.
pub const DROP_TEMP_TABLE_PREFIX: &str = "DROP TABLE IF EXISTS temp.";
/// Log event: the counted numbers of the statistics could not be stored because a write of
/// another connection holds the lock; the question is answered from numbers kept in memory.
pub const LOG_STATISTICS_NOT_STORED: &str = "statistics_not_stored";

/// How many measures a statistics row holds: complexity, lines, maintainability, efferent and
/// afferent coupling.
pub const MEASURES: usize = 5;
/// How many yes/no facts tell the groups of the counts apart: used, idle, has a complexity, has
/// a size, has a coupling, and used and idle with the usages from test code.
pub const FACET_FLAGS: usize = 7;
/// How many sums are kept per language: certain and probable references, then the same from test
/// code.
pub const LANGUAGE_SUMS: usize = 4;
/// The column of the first sum in the query of the references per language (after the language).
pub const LANGUAGE_FIRST_SUM_COLUMN: usize = 1;
/// The columns of `snapshot_statistics`, as the state query returns them.
pub const STATE_CERTAIN_COLUMN: usize = 1;
/// The probable references in the state query.
pub const STATE_PROBABLE_COLUMN: usize = 2;
/// The certain references from test code in the state query.
pub const STATE_TEST_CERTAIN_COLUMN: usize = 3;
/// The probable references from test code in the state query.
pub const STATE_TEST_PROBABLE_COLUMN: usize = 4;

/// How many read-only connections stay open between the reads that run apart.
pub const IDLE_READERS: usize = 4;

/// A snapshot that holds more than one in this many of the files of the database reads its
/// references in one pass over the table; a smaller one reads them through its files.
pub const WHOLE_TABLE_SHARE: i64 = 2;

/// Log event of one step of writing a snapshot.
pub const LOG_PERSIST_STEP: &str = "persist_step";
/// Log event of a hidden snapshot that was deleted by the sweep (ADR 0179).
pub const LOG_SNAPSHOT_SWEPT: &str = "snapshot_swept";
/// How many files of a hidden snapshot one write of the sweep takes the rows of (ADR 0179): small
/// enough that another writer waits only a moment, large enough that the sweep does not crawl.
pub const SWEEP_SLICE_FILES: i64 = 500;
/// From this many references a scan is a large load, for which the write gets a larger page cache.
pub const LARGE_LOAD_REFERENCES_MIN: usize = 500_000;
/// Page cache of 1 GiB (a negative value is a size in KiB) while a large scan is written. On a
/// test load of 6 million references into a database that held 18 million, 1 GiB and 2 GiB cut
/// the write from 96 s to 56 s and 59 s, so the larger one buys nothing; the cache counts against
/// the memory ceiling of the scan.
pub const LOAD_CACHE_SIZE_KIB: i64 = -1_048_576;
/// Page cache of 2 MiB (the `SQLite` default) while an index is built from a finished table: the
/// sort of its keys is faster in runs that stay small (see `with_sort_cache`).
pub const SORT_CACHE_SIZE_KIB: i64 = -2_000;
/// Log event: the cache size of the write connection could not be set back.
pub const LOG_CACHE_NOT_RESTORED: &str = "cache_size_not_restored";
/// Log event: a snapshot is too large for the count of the reach of the tests.
pub const LOG_REACH_SKIPPED: &str = "reach_skipped";
/// Log event: the count of the reach of the tests failed; the statistics go on without it.
pub const LOG_REACH_NOT_COUNTED: &str = "reach_not_counted";
/// Log event: the time of the commit could not be stored with the scan (the snapshot is stored).
pub const LOG_COMMIT_TIME_NOT_STORED: &str = "commit_time_not_stored";

/// Stored label of `SyntaxProblemKind::Unexpected`.
pub const PROBLEM_UNEXPECTED: &str = "unexpected";
/// Stored label of `SyntaxProblemKind::Missing`.
pub const PROBLEM_MISSING: &str = "missing";

/// Index of the column of the places that import a package in the rows of `CRATE_USES`.
pub const CRATE_USES_PLACES_COLUMN: usize = 2;

/// The version of the program that writes the scans; it goes with every row of the scan log.
pub const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Most ids that one statement removes when level 2 drops the references it contradicts (ADR 0182).
pub const DISOWNED_CHUNK: usize = 10_000;

/// The value of `level2_container.engine` for Docker.
pub const CONTAINER_ENGINE_DOCKER: &str = "docker";
/// The value of `level2_container.engine` for Podman.
pub const CONTAINER_ENGINE_PODMAN: &str = "podman";

/// How many steps the walk from the tests goes at most (ADR 0218).
/// Fixed limit (ADR 0221): bounds the walk from the tests (ADR 0218).
pub const TESTS_MAX_DEPTH: u32 = 8;
/// The most references of a snapshot the count of the reach of the tests walks (ADR 0218): the
/// walk holds them all in memory, so a larger snapshot is not counted and the screen says so.
/// Fixed limit (ADR 0221): the walk holds all references in memory.
pub const TESTS_MAX_REFERENCES: i64 = 4_000_000;

/// The number of the sort by file in the statement of the reach list (`reach_order!`).
pub const REACH_ORDER_PATH: i64 = 2;
/// The number of the sort by visibility in that statement.
pub const REACH_ORDER_VISIBILITY: i64 = 3;
/// The number of the sort by usages in that statement.
pub const REACH_ORDER_USAGES: i64 = 4;
/// The number of the sort by state in that statement.
pub const REACH_ORDER_STATE: i64 = 5;
/// The number of the sort by the qualified path in that statement.
pub const REACH_ORDER_QUALIFIED: i64 = 6;
/// The filters of the reach list in the order of their numbers in that statement (`reach_filter`).
pub const REACH_FILTERS: [ReachFilter; 4] = [
    ReachFilter::All,
    ReachFilter::NotReached,
    ReachFilter::IndirectOnly,
    ReachFilter::NeedsTest,
];
/// The third, fourth and fifth column of a row.
pub const COLUMN_THIRD: usize = 2;
/// The fourth column of a row.
pub const COLUMN_FOURTH: usize = 3;
/// The fifth column of a row.
pub const COLUMN_FIFTH: usize = 4;
/// Label of the output `explanation` in a kept answer.
pub const ANSWER_OUTPUT_EXPLANATION: &str = "explanation";
/// Label of the output `pseudocode` in a kept answer.
pub const ANSWER_OUTPUT_PSEUDOCODE: &str = "pseudocode";
/// Label of the level `simple` in a kept answer.
pub const ANSWER_LEVEL_SIMPLE: &str = "simple";
/// Label of the level `precise` in a kept answer.
pub const ANSWER_LEVEL_PRECISE: &str = "precise";
/// Label of the answer language German in a kept answer.
pub const ANSWER_LANGUAGE_DE: &str = "de";
/// Label of the answer language English in a kept answer.
pub const ANSWER_LANGUAGE_EN: &str = "en";

/// The pragma that overwrites deleted content with zeros.
pub const PRAGMA_SECURE_DELETE: &str = "secure_delete";

/// The character that quotes a word of a search over the kept answers.
pub const FTS_QUOTE: char = '"';
/// A quote inside a word, doubled as the match syntax wants it.
pub const FTS_QUOTE_DOUBLED: &str = "\"\"";
/// What joins the quoted words of a search, and what replaces a mark character in an answer.
pub const FTS_WORD_JOIN: &str = " ";

/// The columns of a row of the search over the kept answers, in the order of the query.
pub const HIT_COLUMN_NAME: usize = 0;
/// Column of the path of the symbol.
pub const HIT_COLUMN_PATH: usize = 1;
/// Column of the output (`explanation` or `pseudocode`).
pub const HIT_COLUMN_OUTPUT: usize = 2;
/// Column of the level of detail.
pub const HIT_COLUMN_LEVEL: usize = 3;
/// Column of the language of the answer.
pub const HIT_COLUMN_LANGUAGE: usize = 4;
/// Column of the snippet.
pub const HIT_COLUMN_SNIPPET: usize = 5;
/// Column of the digest of the text that was sent.
pub const HIT_COLUMN_DIGEST: usize = 6;
/// Column of the time the answer was kept.
pub const HIT_COLUMN_KEPT: usize = 7;
/// The columns of a row of the list of explanation texts, in the order of the query: name, path,
/// level, language, digest and text. The first two are `HIT_COLUMN_NAME` and `HIT_COLUMN_PATH`.
pub const LIST_COLUMN_LEVEL: usize = 2;
/// Column of the language of the answer in the list of explanation texts.
pub const LIST_COLUMN_LANGUAGE: usize = 3;
/// Column of the digest of the text that was sent in the list of explanation texts.
pub const LIST_COLUMN_DIGEST: usize = 4;
/// Column of the answer text in the list of explanation texts.
pub const LIST_COLUMN_TEXT: usize = 5;

/// The character other than letters and digits that a name may contain: what is left of a name
/// after the separator before its last part is cut off.
pub const NAME_UNDERSCORE: char = '_';
/// What the naming rules of a snapshot contain when packages name its symbols (ADR 0287).
pub const NAMING_PACKAGES_MARK: &str = ";packages=";

/// What joins the ticket numbers of one commit in the query of a file (no ticket holds a blank).
pub const TICKET_LIST_SEPARATOR: char = ' ';

/// Separates the ticket patterns in the stored text.
pub const TICKET_PATTERN_SEPARATOR: char = '\n';

/// How many stored blames a project keeps; past it the oldest go (ADR 0263, package 3d).
pub const GIT_BLAME_FILES_KEPT: i64 = 2_000;

/// Log event of the names that annotations and instructions were carried over to (ADR 0287).
pub const LOG_NAMES_CARRIED_OVER: &str = "names_carried_over";

/// The number of a symbol without an explanation of an agent in the work list queries (ADR 0292).
pub const AGENT_STATE_MISSING: i64 = 0;
/// The number of a symbol whose explanation is outdated.
pub const AGENT_STATE_OUTDATED: i64 = 1;
/// The number of a symbol whose explanation is current.
pub const AGENT_STATE_CURRENT: i64 = 2;

/// How many decisions on instructions the project file keeps (issue #2111).
pub const INSTRUCTION_DECISIONS_KEPT: i64 = 50;

/// The position of the time in a row of `INSTRUCTION_DECISION_LIST`.
pub const DECISION_TIME_COLUMN: usize = 2;
