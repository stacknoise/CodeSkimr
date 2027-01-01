//! Fixed texts of the application layer.

/// Label of `StageKind::Fetch`.
pub const STAGE_FETCH: &str = "fetch";
/// Label of `StageKind::Discover`.
pub const STAGE_DISCOVER: &str = "discover";
/// Label of `StageKind::Analyze`.
pub const STAGE_ANALYZE: &str = "analyze";
/// Label of `StageKind::Resolve`.
pub const STAGE_RESOLVE: &str = "resolve";
/// Label of `StageKind::Measure`.
pub const STAGE_MEASURE: &str = "measure";
/// Label of `StageKind::Persist`.
pub const STAGE_PERSIST: &str = "persist";
/// Label of `PersistStep::Header`, also the `step` of the log event of the write.
pub const STEP_HEADER: &str = "header";
/// Label of `PersistStep::Facts`.
pub const STEP_FACTS: &str = "facts";
/// Label of `PersistStep::References`.
pub const STEP_REFERENCES: &str = "references";
/// Label of `PersistStep::ReferenceIndexes`.
pub const STEP_REFERENCE_INDEXES: &str = "reference_indexes";
/// Label of `PersistStep::Fingerprints`.
pub const STEP_FINGERPRINTS: &str = "fingerprints";
/// Label of `PersistStep::Details`.
pub const STEP_DETAILS: &str = "details";
/// Label of `PersistStep::Integrity`.
pub const STEP_INTEGRITY: &str = "integrity";
/// Label of `PersistStep::ReadModels`.
pub const STEP_READ_MODELS: &str = "read_models";
/// Label of `PersistStep::Prune`.
pub const STEP_PRUNE: &str = "prune";
/// Label of `PersistStep::Commit`.
pub const STEP_COMMIT: &str = "commit";
/// The stage labels in execution order, the same order as `StageKind::ALL`.
pub const STAGE_LABELS: [&str; 6] = [
    STAGE_FETCH,
    STAGE_DISCOVER,
    STAGE_ANALYZE,
    STAGE_RESOLVE,
    STAGE_MEASURE,
    STAGE_PERSIST,
];

/// Separator of the parts of a project-relative path.
pub const PATH_SEPARATOR: char = '/';
/// The folder of a file that lies directly in the project root, as the pipeline writes it.
pub const PROJECT_ROOT_FOLDER: &str = "";
/// The text of a project file that has no content yet: the layers of a suggestion are written into it.
pub const EMPTY_PROJECT_FILE: &str = "";
/// The separator Windows users type; it is turned into [`PATH_SEPARATOR`].
pub const WINDOWS_SEPARATOR: char = '\\';
/// Name of the current folder; it selects the whole project.
pub const CURRENT_DIR: &str = ".";
/// Prefix that names the current folder and is dropped from a requested path.
pub const CURRENT_DIR_PREFIX: &str = "./";
/// Top-level folder of developer tooling; R-06 does not apply to its literals (blueprint 3, R-06).
pub const TOOLS_FOLDER: &str = "tools";
/// File name of a Rust build script; R-06 does not apply to its literals (blueprint 3, R-06).
pub const BUILD_SCRIPT: &str = "build.rs";
/// First id handed out for the throw-away ids of a check; nothing is stored.
pub const CHECK_FIRST_ID: u64 = 1;
/// How many stored functions a check asks for per function it compares against the project; a
/// few more than one, so that hits in the checked files themselves (their stored, older versions)
/// and in tests do not hide a real original.
pub const STORED_DUPLICATE_HITS: u32 = 20;
/// Snapshot id used for the throw-away analysis of a check; nothing is stored.
pub const CHECK_SNAPSHOT_ID: u64 = 0;
/// The first byte of the stored check data of a file (ADR 0303); a block with another first byte
/// is not read, so the file is analysed again.
pub const CHECK_DATA_FORMAT: u8 = 2;
/// The bits of a number that one byte of the stored check data carries.
pub const CHECK_DATA_PAYLOAD_BITS: u32 = 7;
/// The mask of those bits.
pub const CHECK_DATA_PAYLOAD_MASK: u8 = 0x7f;
/// The bit that tells another byte of the number follows.
pub const CHECK_DATA_MORE: u8 = 0x80;
/// The longest number of the stored check data: five bytes carry a `u32`.
pub const CHECK_DATA_MAX_BYTES: u32 = 5;
/// How many optional figures a stored callable has: cognitive complexity, parameters, literals.
pub const CHECK_DATA_FIGURES: usize = 3;
/// The flag bit of a constructor that only hands its parameters on.
pub const CHECK_DATA_PLAIN_CONSTRUCTOR: u8 = 1;
/// The flag bit of a constructor.
pub const CHECK_DATA_CONSTRUCTOR: u8 = 2;
/// The flag bit of a plain mapping function.
pub const CHECK_DATA_PLAIN_MAPPING: u8 = 4;
/// The flag bit of a function whose copy is excused by the marker (ADR 0070).
pub const CHECK_DATA_EXCUSED_COPY: u8 = 8;
/// The flag bit of a function whose parameters are excused by the marker (ADR 0150).
pub const CHECK_DATA_EXCUSED_PARAMETERS: u8 = 16;
/// The words in a comment directly above a pure mapping function that exempt it from `CHK-102`
/// (ADR 0070). A reason must follow.
pub const CHECK_ALLOW_MARKER: &str = "codeskimr: allow CHK-102";
/// The words in a comment directly above a function of pure wiring that exempt it from `CHK-106`
/// (ADR 0150). A reason must follow.
pub const CHECK_ALLOW_PARAMETERS_MARKER: &str = "codeskimr: allow CHK-106";
/// How many lines above its declaration a function is searched for the marker, attributes and
/// doc comments included.
pub const CHECK_MARKER_LOOKBACK: u32 = 12;
/// The number of the first line of a file, as the lines of an excerpt are counted.
pub const CHECK_MARKER_FIRST_LINE: u32 = 1;
/// The marker only counts with a reason of at least this many letters and digits after it.
pub const CHECK_MARKER_MIN_REASON: usize = 8;
/// Largest file that is read for the marker, in bytes.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const CHECK_MARKER_MAX_FILE_BYTES: u64 = 4_194_304;

/// At least one analysis worker, whatever the machine reports.
pub const MIN_WORKERS: usize = 1;
/// Index of the first file handed to the analysis workers.
pub const FIRST_INDEX: usize = 0;
/// Step between two file indexes handed to the analysis workers.
pub const INDEX_STEP: usize = 1;
/// Files analysed so far when the analysis starts.
pub const NONE_DONE: u32 = 0;
/// Files one worker adds to the progress after each file.
pub const DONE_STEP: u32 = 1;
/// Ids reserved for the file and symbols of one analysed file. A file that needs more fails the
/// scan instead of taking ids of its neighbour.
pub const FILE_ID_BLOCK: u64 = 1 << 24;

/// Bytes in one mebibyte, for the memory limit of an indexer.
pub const BYTES_PER_MIB: u64 = 1024 * 1024;
/// Separates the numbers of a tool version.
pub const VERSION_SEPARATOR: char = '.';
/// Characters that surround a version in the output of a tool, such as `v20.11.0` or `"17.0.9"`.
pub const VERSION_DECORATION: &[char] = &['"', '\'', 'v', 'V', '(', ')', ',', ';'];
/// Placeholder of an indexer argument for the project root.
pub const PLACEHOLDER_PROJECT: &str = "{project}";
/// Placeholder in the `env` of `[indexer.container]` for the address of the egress proxy in the
/// internal network of the run (ADR 0138).
pub const PLACEHOLDER_PROXY_HOST: &str = "{proxy_host}";
/// Placeholder in the `env` of `[indexer.container]` for the port of the egress proxy.
pub const PLACEHOLDER_PROXY_PORT: &str = "{proxy_port}";
/// Placeholder of an indexer argument for the index file the indexer writes.
pub const PLACEHOLDER_OUTPUT: &str = "{output}";
/// Placeholder in `args` for the copy of the embedded script of the pack (ADR 0180).
pub const PLACEHOLDER_SCRIPT: &str = "{script}";
/// Placeholder in `args` for the file with the list of the files of the language, one project
/// relative path per line (ADR 0180).
pub const PLACEHOLDER_FILES: &str = "{files}";
/// Placeholder in `args` for the configuration file that the runner writes for the files no other
/// run covered (ADR 0298).
pub const PLACEHOLDER_CONFIG: &str = "{config}";
/// Placeholder in `args` for the folder of the npm package that the pack asks for (ADR 0180).
pub const PLACEHOLDER_PACKAGE: &str = "{package}";
/// Placeholder in `args` for the separator of folders of the system, to name a folder with all
/// that is below it (`--allow-fs-read={project}{sep}` of the permission model of Node.js).
pub const PLACEHOLDER_SEPARATOR: &str = "{sep}";
/// The character that starts the prerelease part of a version (`9.0.100-preview.1`).
pub const PRERELEASE_MARK: char = '-';

/// The names of prerelease stages in the order of their age, oldest first (ADR 0177). Any other
/// suffix is not read as a prerelease.
pub const PRERELEASE_STAGES: &[&str] = &["alpha", "beta", "preview", "rc"];

/// The word before the version in the output of `java -version`.
pub const VERSION_WORD: &str = "version";
/// What the Go tools put before the number of a version (`go1.24.7`).
pub const GO_VERSION_PREFIX: &str = "go";

/// In front of the name of a tool in the message keys of its purpose and install hint.
pub const TOOL_KEY_PREFIX: &str = "tool-";
/// After the name of a tool: the message key of what the tool is needed for.
pub const TOOL_PURPOSE_SUFFIX: &str = "-purpose";
/// After the name of a tool: the message key of how to install it.
pub const TOOL_INSTALL_SUFFIX: &str = "-install";
/// The message key that tells what to do with a tool that is found but does not start: the
/// install hint of the tool does not help there, the tool is installed already.
pub const TOOL_NOT_RUNNABLE_INSTALL_KEY: &str = "tool-not-runnable-install";
/// The tool whose crash on Windows has a known cause and a known repair (see below).
pub const TOOL_SCIP_PYTHON: &str = "scip-python";
/// What `scip-python` 0.6.x says when it crashes on Windows: it builds a regular expression from
/// the path separator (`\`) without escaping it (upstream issue sourcegraph/scip-python#210).
pub const TOOL_SCIP_PYTHON_REGEX_MARKER: &str = "Invalid regular expression";
/// The message key with the repair of that crash, used instead of the general key above.
pub const TOOL_SCIP_PYTHON_REGEX_INSTALL_KEY: &str = "tool-scip-python-regex-install";
/// Separators of a date such as `2024-05-01` or `2024/05/01`.
pub const DATE_SEPARATORS: &[char] = &['-', '/'];
/// A number of this many digits or more is a date or an id (`20240501`), not a version.
pub const DATE_MIN_DIGITS: usize = 8;

/// The patch numbers of one feature band of the .NET SDK (8.0.100 to 8.0.199).
pub const FEATURE_BAND_SIZE: u32 = 100;

/// Between the naming rules of the packs and the starting folder of the project, in the record of
/// the naming rules (ADR 0119).
pub const NAMING_RULES_SEPARATOR: &str = ";";
/// Names the starting folder of the packages of a folder language in the record of the naming
/// rules (ADR 0119).
pub const NAMING_STARTING_FOLDER: &str = "starting_folder=";
/// Names the fingerprint of the configuration files of imports in the record of the naming rules
/// (ADR 0146).
pub const NAMING_MODULE_CONFIGS: &str = "module_configs=";
/// Marks the packages that name symbols in the naming rules (ADR 0287).
pub const NAMING_PACKAGES: &str = "packages=";
/// Separates the folder of a package from its name in the naming rules.
pub const NAMING_RULE_SEPARATOR: &str = "=";
/// Separates the packages in the naming rules.
pub const NAMING_PACKAGE_SEPARATOR: &str = ",";
/// Separates the folders of a package in the naming rules.
pub const NAMING_FOLDER_SEPARATOR: char = '/';
/// The part of a name that is left when nothing is left of it.
pub const NAME_EMPTY: &str = "";

/// The event name of the log line for a warning of a scan.
pub const LOG_SCAN_WARNING: &str = "scan_warning";
/// Log event of a scan whose naming rules differ from those of the newest snapshot.
pub const LOG_NAMING_RULES_CHANGED: &str = "naming_rules_changed";
/// Log event of a comparison refused because the two scans used other naming rules (`CMP-301`).
pub const LOG_NAMING_RULES_DIFFER: &str = "naming_rules_differ";
/// Log event: the import of a level 2 index failed; the line has the code and the counts behind it.
pub const LOG_LEVEL2_IMPORT_FAILED: &str = "level2_import_failed";
/// Log event: a further run of an indexer for the code of another operating system did not end
/// with an import (ADR 0266); the first run stands as it is.
pub const LOG_LEVEL2_SECOND_RUN_FAILED: &str = "level2_second_run_failed";
/// Log event of a run for the files that no other run covered that failed (ADR 0298).
pub const LOG_LEVEL2_REST_RUN_FAILED: &str = "level2_rest_run_failed";
/// Log event: the workspaces of one indexer were found; the line has their number (info).
pub const LOG_LEVEL2_WORKSPACES: &str = "level2_workspaces";
/// Log event: one workspace was run, imported and stored; the line has the time of each part (info).
pub const LOG_LEVEL2_WORKSPACE_DONE: &str = "level2_workspace_done";
/// Log event: a file was left out of the snapshot because it alone could not be analysed.
pub const LOG_FILE_SKIPPED: &str = "scan_file_skipped";
/// One more file left out under a code.
pub const LEFT_OUT_STEP: u64 = 1;
/// How many of the most ambiguous names the warning `RES-301` lists (ADR 0163).
pub const AMBIGUOUS_NAMES_LISTED: usize = 5;
/// The share of ambiguous places is counted in tenths of a percent.
pub const PER_MILLE_BASE: u64 = 1000;

/// Log event: references that level 2 had verified were discarded because their target is gone.
pub const LOG_VERIFIED_DISCARDED: &str = "verified_references_discarded";

/// Log event: the critical symbols were compared with their baselines after a snapshot (ADR 0068).
pub const LOG_ALERTS_CHECKED: &str = "alerts_checked";

/// Log event: the alert step failed; the snapshot stays as it is.
pub const LOG_ALERT_STEP_FAILED: &str = "alert_step_failed";
/// Log event: the project of a scan could not be read for the figures of its trend point.
pub const LOG_TREND_NOT_STORED: &str = "trend_not_stored";
/// Log event: the convention figures of a scan could not be counted or stored (issue #1457).
pub const LOG_CONVENTIONS_NOT_STORED: &str = "conventions_not_stored";
/// Log event: the drift figures of a scan could not be counted or stored (ADR 0219).
pub const LOG_DRIFT_NOT_STORED: &str = "drift_not_stored";
/// Log event: the report of a scan could not be stored (`PRJ-502`).
pub const LOG_REPORT_NOT_STORED: &str = "scan_report_not_stored";
/// Log event: the stored report could not be read, so a run for one language starts from none.
pub const LOG_REPORT_NOT_READ: &str = "scan_report_not_read";
/// Log event: the id sequence could not be moved up to the store before level 2 ran.
pub const LOG_IDS_NOT_CAUGHT_UP: &str = "ids_not_caught_up";
/// Log event: the second pass did not run because another program scans the project.
pub const LOG_SCAN_LOCK_TAKEN: &str = "scan_lock_taken";
/// Log event: a scan found its project scanned by another scan and waits for it (ADR 0223).
pub const LOG_SCAN_QUEUED: &str = "scan_queued";
/// How often a scan that waits for the lock of its project tries the lock again.
/// Fixed time (ADR 0221): internal timing of the wait for the scan lock.
pub const SCAN_LOCK_POLL: std::time::Duration = std::time::Duration::from_millis(250);
/// Log event: a snapshot stores fewer ambiguous places than its references show (ADR 0086).
pub const LOG_AMBIGUOUS_COUNT_TOO_LOW: &str = "ambiguous_count_too_low";
/// Log event: the system gave no memory reading, so the memory limit of a scan does not protect (ADR 0087).
pub const LOG_MEMORY_READING_MISSING: &str = "memory_reading_missing";
/// Log event: the memory watch thread could not be started, the scan runs unwatched (ADR 0087).
pub const LOG_MEMORY_WATCH_NOT_STARTED: &str = "memory_watch_not_started";
/// Log event: a scan passed the memory limit and is stopped (`PRJ-503`).
pub const LOG_MEMORY_LIMIT_PASSED: &str = "memory_limit_passed";
/// Name of the thread that watches the memory of a scan.
pub const MEMORY_WATCH_THREAD: &str = "scan-memory-watch";

/// Wire word of `TokenClass::Comment`.
pub const TOKEN_COMMENT: &str = "comment";
/// Wire word of `TokenClass::String`.
pub const TOKEN_STRING: &str = "string";
/// Wire word of `TokenClass::Number`.
pub const TOKEN_NUMBER: &str = "number";
/// Wire word of `TokenClass::Keyword`.
pub const TOKEN_KEYWORD: &str = "keyword";
/// Wire word of `TokenClass::Type`.
pub const TOKEN_TYPE: &str = "type";
/// Wire word of `TokenClass::Function`.
pub const TOKEN_FUNCTION: &str = "function";
/// Wire word of `TokenClass::Attribute`.
pub const TOKEN_ATTRIBUTE: &str = "attribute";

/// Characters besides the control characters that can hide or reorder text on a terminal: the
/// direction marks and overrides, the zero-width characters, the line and paragraph separators
/// and the byte order mark. A project whose name, location or branch holds one is never shown in a
/// prompt, and no window is opened for it (ADR 0033, decision 10; ADR 0071, decision 11).
pub const INVISIBLE_RANGES: [(char, char); 7] = [
    ('\u{061C}', '\u{061C}'),
    ('\u{200B}', '\u{200F}'),
    ('\u{2028}', '\u{202E}'),
    ('\u{2060}', '\u{2064}'),
    ('\u{2066}', '\u{2069}'),
    ('\u{FEFF}', '\u{FEFF}'),
    ('\u{00AD}', '\u{00AD}'),
];

/// The program that the command to copy names. The copy is for a person at a terminal, so it
/// uses the name the person types, not the path of the running file.
pub const COPY_COMMAND_PROGRAM: &str = codeskimr_shared::PROGRAM_NAME;
/// The words after the program in the command to copy: the command `level2 confirm`.
pub const COPY_COMMAND_WORDS: [&str; 2] = ["level2", "confirm"];
/// Separates the words of the command to copy.
pub const COPY_COMMAND_SEPARATOR: char = ' ';

/// The byte between the user name and the secret in the stored form of a credential (ADR 0077).
pub const FIELD_SEPARATOR: u8 = 0;
/// Length of [`FIELD_SEPARATOR`] in bytes.
pub const SEPARATOR_LEN: usize = 1;

/// Bits of a snapshot id that count the snapshots of one project; the project number sits above
/// them (ADR 0095). 20 + 33 = 53 bits, the largest integer range a browser reads exactly.
pub const COUNTER_BITS: u32 = 33;
/// The highest project number a snapshot id can carry.
/// Fixed limit (ADR 0221): a snapshot id has only so many bits for it.
pub const MAX_PROJECT_NUMBER: u64 = (1 << 20) - 1;
/// Start of a project file name that matches any prefix (`*.sln`).
pub const PROJECT_FILE_WILDCARD: char = '*';
/// Longest name of a language in a scope, in characters; the ids of the packs are far shorter.
/// Fixed limit (ADR 0221): bounds a name that a request may carry.
pub const SCOPE_LANGUAGE_MAX_CHARS: usize = 64;
/// Characters besides letters and digits that the name of a language may hold in a scope.
pub const SCOPE_LANGUAGE_EXTRA: [char; 3] = ['-', '_', '+'];
/// The part of a path that goes up one folder; it is never part of a folder of a scope.
pub const PARENT_DIR: &str = "..";
/// The mark of a drive in a Windows path (`C:`); a scope folder never names one.
pub const DRIVE_MARK: char = ':';

/// Most usages of one symbol that the rename preview reads; a symbol with more places than this
/// is renamed by a tool, not by a list.
/// Fixed limit (ADR 0221): bounds the memory of one rename preview.
pub const RENAME_MAX_SITES: u32 = 100_000;
/// Largest file the text search of the rename preview reads, in bytes.
/// Fixed limit (ADR 0221): a file that is searched as text must stay small.
pub const RENAME_MAX_FILE_BYTES: u64 = 2_097_152;
/// Most lines with the old name as text that the rename preview collects to order them by kind
/// before it cuts the list; the search goes on counting after that.
/// Fixed limit (ADR 0221, issue #1917): bounds the memory of one rename preview.
pub const RENAME_TEXT_COLLECT: usize = 5_000;
/// How many symbols of the name search are looked at for a name conflict.
/// Default, tunable (ADR 0221): how many symbols the conflict search looks at.
pub const RENAME_CONFLICT_SEARCH_LIMIT: u32 = 100;
/// Extensions of documentation files.
pub const RENAME_DOC_EXTENSIONS: [&str; 6] = ["md", "mdx", "markdown", "txt", "rst", "adoc"];
/// Extensions of configuration files.
pub const RENAME_CONFIG_EXTENSIONS: [&str; 11] = [
    "json",
    "toml",
    "yaml",
    "yml",
    "xml",
    "ini",
    "properties",
    "config",
    "env",
    "cfg",
    "conf",
];
/// What the compiler follows when a name changes: the argument of this call is a use of the name.
pub const RENAME_NAMEOF: &str = "nameof(";
/// Where a comment of a code file starts.
pub const RENAME_COMMENT_PREFIXES: [&str; 6] = ["//", "#", "/*", "*", "--", ";"];
/// Characters that open and close a string.
pub const RENAME_QUOTES: [char; 3] = ['"', '\'', '`'];
/// Quotes come in pairs: an odd number before a place means the place is inside a string.
pub const RENAME_QUOTE_PAIR: usize = 2;
/// Separates a file name from its extension.
pub const RENAME_EXTENSION_SEPARATOR: char = '.';
/// The extension of a file that has none.
pub const RENAME_NO_EXTENSION: &str = "";
/// The one character besides letters and digits that a name may hold.
pub const RENAME_UNDERSCORE: char = '_';
/// Label of a place that is a declaration.
pub const RENAME_SITE_DECLARATION: &str = "declaration";
/// Label of a place that uses the symbol.
pub const RENAME_SITE_USAGE: &str = "usage";
/// Label of a text line in a documentation file.
pub const RENAME_TEXT_DOCUMENTATION: &str = "documentation";
/// Label of a text line in a configuration file.
pub const RENAME_TEXT_CONFIGURATION: &str = "configuration";
/// Label of a text line inside quotes.
pub const RENAME_TEXT_STRING: &str = "string";
/// Label of a text line with `nameof`.
pub const RENAME_TEXT_NAMEOF: &str = "nameof";
/// Label of a text line that is a comment.
pub const RENAME_TEXT_COMMENT: &str = "comment";
/// Label of a text line that no usage explains.
pub const RENAME_TEXT_CODE: &str = "code";
/// Most characters of the code line of a place that a rename preview keeps.
pub const RENAME_CODE_CHARS: usize = 240;
/// Most lines one read of a file may span when the code lines of the places in it are read.
/// Fixed limit (ADR 0221): bounds one read of a file.
pub const RENAME_CODE_MAX_SPAN: u32 = 5_000;

/// Version of the JSON of a comparison, of the list of scans and of the impact (`"schema"`).
pub const COMPARE_SCHEMA: u32 = 1;

/// The fewest characters of a commit hash that name a base (ADR 0263).
pub const BASE_COMMIT_MIN_CHARS: usize = 7;
/// The most characters of a commit hash (a SHA-1 hash in hexadecimal).
pub const BASE_COMMIT_MAX_CHARS: usize = 40;
/// The most characters of the name of a tag or a branch that a base scan accepts (ADR 0305).
pub const BASE_NAME_MAX_CHARS: usize = 200;
/// Separates the parts of the name of a tag or a branch.
pub const BASE_NAME_SEPARATOR: char = '/';
/// Characters that no tag or branch name of a base scan may hold (rules of a Git reference name).
pub const BASE_NAME_FORBIDDEN_CHARS: [char; 8] = ['~', '^', ':', '?', '*', '[', '\\', '@'];
/// A name that starts with this would be read as an option of a program.
pub const BASE_NAME_OPTION_START: char = '-';
/// A part of a name may not start with this (hidden), and a name may not end with it.
pub const BASE_NAME_DOT: char = '.';
/// A part of a tag or branch name may not end with this (a lock file of Git).
pub const BASE_NAME_LOCK_SUFFIX: &str = ".lock";
/// Text that no tag or branch name of a base scan may hold.
pub const BASE_NAME_FORBIDDEN_PARTS: [&str; 2] = ["..", "//"];
/// Reason of a change: the signature text differs.
pub const REASON_SIGNATURE: &str = "signature";
/// Reason of a change: the visibility differs.
pub const REASON_VISIBILITY: &str = "visibility";
/// Reason of a change: only the content hash differs.
pub const REASON_CONTENT: &str = "content";
/// Reason of a change: a constant has another value of the same kind (ADR 0225).
pub const REASON_VALUE: &str = "value";
/// Cause of a listed symbol: only the target has it (ADR 0291).
pub const CAUSE_ADDED: &str = "added";
/// Cause of an impact: the symbol is removed.
pub const CAUSE_REMOVED: &str = "removed";
/// Cause of an impact: the signature or the visibility changed.
pub const CAUSE_CHANGED: &str = "changed";
/// Cause of an impact: the symbol moved to another name, found by name and shape (ADR 0225).
pub const CAUSE_MOVED: &str = "moved";
/// Status of a usage whose holder is changed, moved or removed too.
pub const STATUS_ADAPTED: &str = "adapted";
/// Status of a usage whose holder is untouched: it is on the checklist.
pub const STATUS_NOT_TOUCHED: &str = "not_touched";
/// Outcome for a critical symbol that is gone.
pub const OUTCOME_REMOVED: &str = "removed";
/// Outcome for a critical symbol that is in another file now.
pub const OUTCOME_MOVED: &str = "moved";
/// Outcome for a critical symbol that changed.
pub const OUTCOME_CHANGED: &str = "changed";

/// Thousandths in one: the thresholds of instability are configured in thousandths (ADR 0114).
pub const PERMILLE: f64 = 1000.0;

/// Name of the file that marks an abapGit repository, in the project folder (ADR 0113).
pub const ABAPGIT_CONFIG_FILE: &str = ".abapgit.xml";
/// The start of an opening tag in `.abapgit.xml`.
pub const ABAPGIT_TAG_OPEN: &str = "<";
/// The start of a closing tag in `.abapgit.xml`.
pub const ABAPGIT_TAG_CLOSE: &str = "</";
/// The end of a tag in `.abapgit.xml`.
pub const ABAPGIT_TAG_END: &str = ">";
/// Tag of the description of a package in `package.devc.xml`.
pub const ABAPGIT_DESCRIPTION_TAG: &str = "CTEXT";
/// The XML escapes of a text in `package.devc.xml` and what they stand for; `&amp;` comes last so
/// that `&amp;lt;` stays the text `&lt;`.
pub const ABAPGIT_XML_ESCAPES: [(&str, &str); 5] = [
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&apos;", "'"),
    ("&amp;", "&"),
];
/// Between the parts of the name of a package made from folders (ADR 0119).
pub const ABAPGIT_PACKAGE_JOIN: &str = ".";
/// Between the folders of a path made from the name of a package.
pub const ABAPGIT_FOLDER_JOIN: &str = "/";
/// The folder name of files directly below the starting folder.
pub const ABAPGIT_ROOT_FOLDER: &str = "";
/// Tag of the folder below which abapGit keeps the objects.
pub const ABAPGIT_STARTING_FOLDER_TAG: &str = "STARTING_FOLDER";
/// Tag of the rule that turns a package into a folder.
pub const ABAPGIT_FOLDER_LOGIC_TAG: &str = "FOLDER_LOGIC";
/// Value of the folder logic where the folder holds the full name of the package.
pub const ABAPGIT_FOLDER_LOGIC_FULL: &str = "FULL";
/// The starting folder of abapGit when the file does not name one.
pub const ABAPGIT_DEFAULT_STARTING_FOLDER: &str = "src";
/// Extensions of the files that hold the source of an abapGit object (code and CDS source).
pub const ABAPGIT_SOURCE_EXTENSIONS: [&str; 2] = ["abap", "asddls"];
/// Extension of the XML files that hold the metadata of an abapGit object.
pub const ABAPGIT_METADATA_EXTENSION: &str = "xml";
/// Object type of the description of a package (`package.devc.xml`), which is no object.
pub const ABAPGIT_PACKAGE_TYPE: &str = "devc";
/// abapGit writes the slash of a namespace as this character in a file name.
pub const ABAPGIT_NAMESPACE_MARK: char = '#';
/// The slash of a namespace, as ABAP writes it.
pub const ABAPGIT_NAMESPACE_SLASH: char = '/';
/// Separator of the parts of an abapGit file name.
pub const ABAPGIT_NAME_SEPARATOR: char = '.';
/// Longest description of a package that is shown, in characters; a longer one is dropped.
/// Fixed limit (ADR 0221): bounds text that comes from a repository file.
pub const ABAPGIT_DESCRIPTION_MAX_CHARS: usize = 120;
/// File name that describes the package of a folder.
pub const ABAPGIT_PACKAGE_FILE: &str = "package.devc.xml";
/// Label of the prefix folder logic in answers.
pub const ABAPGIT_LOGIC_PREFIX_LABEL: &str = "prefix";
/// Label of the full folder logic in answers.
pub const ABAPGIT_LOGIC_FULL_LABEL: &str = "full";

/// Label of the level `module` in the metric changes of a comparison (ADR 0114).
pub const LEVEL_MODULE: &str = "module";
/// Label of the level `type`.
pub const LEVEL_TYPE: &str = "type";
/// Label of the level `member`.
pub const LEVEL_MEMBER: &str = "member";
/// Verdict of an object whose metrics only got worse.
pub const VERDICT_WORSE: &str = "worse";
/// Verdict of an object whose metrics only got better.
pub const VERDICT_BETTER: &str = "better";
/// Verdict of an object whose metrics moved to both sides.
pub const VERDICT_MIXED: &str = "mixed";
/// A move of a metric to the worse.
pub const DIRECTION_WORSE: &str = "worse";
/// A move of a metric to the better.
pub const DIRECTION_BETTER: &str = "better";
/// Lines that grew by at least the growth limit.
pub const DIRECTION_GREW: &str = "grew";
/// A value that was not rated poor and is now.
pub const CROSSING_INTO_POOR: &str = "into_poor";
/// A value that was rated poor and is not any more.
pub const CROSSING_OUT_OF_POOR: &str = "out_of_poor";

/// A running row of the job register that was not updated for this long is lost, in milliseconds
/// (ADR 0120).
/// Fixed time (ADR 0221): internal timing of the job register.
pub const JOB_STALE_MS: i64 = 10_000;
/// A closed row of the job register is forgotten after this long: 24 hours, in milliseconds.
/// Default, tunable (ADR 0221): how long closed jobs stay in the list.
pub const JOB_KEEP_MS: i64 = 86_400_000;
/// At most this many closed rows stay in the job register.
pub const JOB_KEEP_COUNT: u32 = 50;

/// At most this many closed jobs of the server stay in its list, and are shown in the panel
/// (ADR 0123).
pub const JOBS_ENDED_KEEP: usize = 20;
/// The name of the taps of an event bus in its `Debug` text.
pub const TAPS_NAME: &str = "Taps";
/// The field of that text that counts them.
pub const TAPS_COUNT: &str = "count";
/// A statistics query or an export that ended well in less than this is not kept in the list of
/// closed jobs, in milliseconds: it would push the scans out of it (ADR 0123).
/// Fixed time (ADR 0221): internal timing of the job list.
pub const JOB_QUICK_MS: i64 = 2_000;
/// A job that reports its progress by itself is announced at most this often, in milliseconds.
/// Fixed time (ADR 0221): internal timing that keeps progress messages from flooding.
pub const JOB_PROGRESS_INTERVAL_MS: i64 = 500;
/// The bridge links of this many snapshots stay in memory, the newest ones (ADR 0126).
pub const BRIDGE_CACHE_SNAPSHOTS: usize = 4;
/// How many links of a rule the bridge report lists as a sample (ADR 0126); for a main project the
/// same number for each pair of sub projects.
pub const BRIDGE_SAMPLE_LINKS: usize = 5;

/// Label of `McpTransport::Stdio` (ADR 0131).
pub const MCP_TRANSPORT_STDIO: &str = "stdio";
/// Label of `McpTransport::Http`.
pub const MCP_TRANSPORT_HTTP: &str = "http";
/// Label of `McpAnswers::Discard` (ADR 0273).
pub const MCP_ANSWERS_DISCARD: &str = "discard";
/// Label of `McpAnswers::Keep`.
pub const MCP_ANSWERS_KEEP: &str = "keep";
/// Label of `McpLogLevel::Off`.
pub const MCP_LEVEL_OFF: &str = "off";
/// Label of `McpLogLevel::Metadata`.
pub const MCP_LEVEL_METADATA: &str = "metadata";
/// Label of `McpLogLevel::ParamsShort`.
pub const MCP_LEVEL_PARAMS_SHORT: &str = "params_short";
/// Label of `McpLogLevel::ParamsFull`.
pub const MCP_LEVEL_PARAMS_FULL: &str = "params_full";
/// Milliseconds in one day: `mcp_log.keep_days` counts in days, the log in milliseconds.
pub const MCP_MS_PER_DAY: i64 = 86_400_000;
/// How many calls `mcp_log.list` answers when the input names no limit.
pub const MCP_LOG_LIST_DEFAULT: u32 = 200;
/// The most calls `mcp_log.list` answers. Fixed limit (ADR 0221): bounds what a caller can ask for.
pub const MCP_LOG_LIST_MAX: u32 = 1_000;
/// Two calls of one client for one project that lie further apart than this (5 minutes, in
/// milliseconds) belong to different sessions of the usage report (ADR 0239). Fixed limit.
pub const MCP_SESSION_GAP_MS: i64 = 300_000;
/// Bytes that count as one token in the rough token figure of the usage report (ADR 0239).
pub const MCP_BYTES_PER_TOKEN: u64 = 4;
/// The denominator of the shares and percentiles of the usage report.
pub const MCP_PER_MILLE: u64 = 1_000;
/// The median, in thousandths.
pub const MCP_PERCENTILE_MEDIAN_PER_MILLE: u64 = 500;
/// The value that 95 of 100 stay under, in thousandths.
pub const MCP_PERCENTILE_HIGH_PER_MILLE: u64 = 950;
/// Column of the MCP log: when the call started.
pub const MCP_LOG_COLUMN_TIME: &str = "time";
/// Column of the MCP log: the client.
pub const MCP_LOG_COLUMN_CLIENT: &str = "client";
/// Column of the MCP log: the tool.
pub const MCP_LOG_COLUMN_TOOL: &str = "tool";
/// Column of the MCP log: the project.
pub const MCP_LOG_COLUMN_PROJECT: &str = "project";
/// Column of the MCP log: the symbol.
pub const MCP_LOG_COLUMN_SYMBOL: &str = "symbol";
/// Column of the MCP log: how long the call took.
pub const MCP_LOG_COLUMN_DURATION: &str = "duration";
/// Column of the MCP log: the size of the answer.
pub const MCP_LOG_COLUMN_SIZE: &str = "size";
/// Column of the MCP log: the main count of the answer.
pub const MCP_LOG_COLUMN_RESULTS: &str = "results";
/// Column of the MCP log: the result, `ok` or the code of a failure.
pub const MCP_LOG_COLUMN_STATUS: &str = "status";

/// Name of the file in the project folder that lists the known convention findings (ADR 0142).
pub const BASELINE_FILE: &str = ".codeskimr-conventions-baseline.toml";
/// Most lines of the baseline file that are read.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const BASELINE_MAX_LINES: u32 = 1_000_000;
/// The most lines of one side of the code of a review item.
/// Fixed limit: a symbol is rarely longer; a longer file is cut and says so.
pub const CODE_MAX_LINES: u32 = 2_000;
/// The largest file of one side of the code of a review item, in bytes.
/// Fixed limit: a file that is read whole must stay small.
pub const CODE_MAX_BYTES: u64 = 4_194_304;
/// The longest line of one side of the code of a review item, in bytes.
/// Fixed limit: a minified file has lines of megabytes; a longer line is cut and says so.
pub const CODE_MAX_LINE_BYTES: usize = 1_000;
/// The number of the first line of a file, and the offset between the lines of a span (counted
/// from 0) and the lines of a file (counted from 1).
pub const CODE_FIRST_LINE: u32 = 1;
/// Largest baseline file that is read, in bytes.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const BASELINE_MAX_BYTES: u64 = 33_554_432;
/// Line break of the written baseline file.
pub const BASELINE_LINE_BREAK: &str = "\n";

/// Most bytes of the text of an instruction (ADR 0153): 32 KiB holds a long `CLAUDE.md` and keeps
/// one document from filling the context of an agent.
/// Fixed limit (ADR 0221): bounds untrusted text that is stored.
pub const INSTRUCTION_BODY_MAX: usize = 32_768;

/// The part of the budget and of the number of documents that the text inherited from a main
/// project may take at most (one third, ADR 0269); the project's own text gets the rest.
pub const INHERITED_SHARE: usize = 3;
/// Most characters of the title of an instruction.
/// Fixed limit (ADR 0221): bounds untrusted text that is stored.
pub const INSTRUCTION_TITLE_MAX: usize = 200;
/// Most characters of the reason of an instruction or a proposal.
/// Fixed limit (ADR 0221): bounds untrusted text that is stored.
pub const INSTRUCTION_REASON_MAX: usize = 1_000;
/// Most characters of the author name that a client claims; it is free text and data.
/// Fixed limit (ADR 0221): bounds free text that a client claims.
pub const INSTRUCTION_AUTHOR_MAX: usize = 100;
/// Most characters of the name of a scope (a path, a module or a qualified name).
/// Fixed limit (ADR 0221): bounds untrusted text that is stored.
pub const INSTRUCTION_SCOPE_NAME_MAX: usize = 500;
/// The author name of a client that says none.
pub const INSTRUCTION_AUTHOR_UNKNOWN: &str = "unknown";
/// Most documents of a project.
/// Fixed limit (ADR 0221): bounds what one client can store.
pub const INSTRUCTION_COUNT_MAX: u32 = 500;
/// Most documents of all agents together: half of the project, so people keep room. Notes of
/// `own` text cost nothing to write, so without this limit an agent could fill all places.
pub const INSTRUCTION_AGENT_DOCUMENTS: u32 = 250;
/// Most documents of one agent name: ten names fill the share of all agents.
pub const INSTRUCTION_AGENT_DOCUMENTS_PER_AUTHOR: u32 = 25;
/// Most open proposals of one author name in a project: an agent that files its rules by topic
/// needs room for one proposal per topic (issue 2128).
pub const INSTRUCTION_PROPOSALS_PER_AUTHOR: u32 = 20;
/// Most open proposals of all authors together in a project: five authors that use their full
/// share. The author name is free text, so this is the limit that holds against invented names.
pub const INSTRUCTION_PROPOSALS_PER_PROJECT: u32 = 100;
/// Most writes of one author name in a minute.
pub const INSTRUCTION_WRITES_PER_MINUTE: u32 = 10;
/// Most writes of all agents together in a minute; the limit that holds against invented names.
pub const INSTRUCTION_WRITES_PER_MINUTE_ALL: u32 = 30;
/// The window of the write limits, in seconds.
/// Fixed limit (ADR 0221): the window of the write limit that protects the store.
pub const INSTRUCTION_RATE_WINDOW_SECONDS: i64 = 60;
/// Most bytes of unreviewed text (`own` text and proposals) in one answer, all documents together.
/// Fixed limit (ADR 0221): bounds the unreviewed text that reaches an agent.
pub const INSTRUCTION_UNREVIEWED_MAX: usize = 16_384;
/// Bytes of approved text that an answer with the budget `short` may hold.
pub const INSTRUCTION_BUDGET_SHORT: usize = 4_096;
/// Bytes of approved text that an answer with the budget `medium` may hold.
pub const INSTRUCTION_BUDGET_MEDIUM: usize = 16_384;
/// Bytes of approved text that an answer with the budget `long` may hold.
pub const INSTRUCTION_BUDGET_LONG: usize = 65_536;

/// Most bytes of a file that an import reads (ADR 0153): the file must fit into one document, so
/// it is the size of a text.
/// Fixed limit (ADR 0221): a file that is imported must fit into one document.
pub const INSTRUCTION_IMPORT_MAX: usize = INSTRUCTION_BODY_MAX;
/// The author name of the proposals that an import makes; they are no agent's text, but they are
/// text of a file that nobody has read yet.
pub const INSTRUCTION_IMPORT_AUTHOR: &str = "import";
/// The first line of an exported file: it says where the text comes from and what it holds.
pub const INSTRUCTION_EXPORT_HEADER: &str =
    "<!-- Exported by CodeSkimr: only approved instructions for all agents. -->";
/// The line break of an exported file.
pub const INSTRUCTION_EXPORT_BREAK: &str = "\n";
/// A blank line between the parts of a section of an exported file.
pub const INSTRUCTION_EXPORT_BLANK: &str = "\n\n";
/// The mark of a heading in an exported file.
pub const INSTRUCTION_EXPORT_HEADING: &str = "## ";
/// The label before the scope of a document in an exported file.
pub const INSTRUCTION_EXPORT_SCOPE_LABEL: &str = "Scope: ";
/// What stands between the kind and the name of a scope in an exported file.
pub const INSTRUCTION_EXPORT_SCOPE_JOIN: &str = " ";
/// What takes the place of a control character in the title of an exported section, so that a title
/// cannot break the heading line or hide text in it.
pub const INSTRUCTION_EXPORT_CONTROL_REPLACEMENT: char = ' ';

/// Rank of a folder scope: how far from the place an instruction applies (ADR 0153).
pub const SCOPE_RANK_FOLDER: u8 = 2;
/// Rank of a project scope: the widest place an instruction applies to (ADR 0153).
pub const SCOPE_RANK_PROJECT: u8 = 3;

/// The kinds of symbol that are types for the rules.
pub const TYPE_KINDS: [codeskimr_domain::SymbolKind; 5] = [
    codeskimr_domain::SymbolKind::Class,
    codeskimr_domain::SymbolKind::Interface,
    codeskimr_domain::SymbolKind::Trait,
    codeskimr_domain::SymbolKind::Struct,
    codeskimr_domain::SymbolKind::Record,
];

/// The languages in which the type in front of the name of a field counts as kept by a type (issue
/// #2446). Java only: its classes often get the constructor from a generator or the field from an
/// injection, so no constructor parameter shows what they keep; in C# a constructor is written, the
/// parameter already counts, and the field adds mainly chains of responsibility.
pub const DECLARED_FIELD_LANGUAGES: [&str; 1] = ["java"];

/// The kinds of symbol that are members of a type for the rules.
pub const MEMBER_KINDS: [codeskimr_domain::SymbolKind; 5] = [
    codeskimr_domain::SymbolKind::Method,
    codeskimr_domain::SymbolKind::Constructor,
    codeskimr_domain::SymbolKind::Property,
    codeskimr_domain::SymbolKind::Field,
    codeskimr_domain::SymbolKind::Function,
];

/// Folder of the copy of the project below the work folder of a container run.
pub const RUN_PROJECT_FOLDER: &str = "project";
/// Folder for the index below the work folder of a container run.
pub const RUN_OUTPUT_FOLDER: &str = "output";

/// Prefix of the names the files get in the graph that finds the rings of files: the numbers of
/// the files, because a path may hold characters that a name does not.
pub const RING_NODE: &str = "f";

/// Deepest path of `symbols.path` that is searched when the caller names no depth (ADR 0217).
/// Default, tunable (ADR 0221): the depth of a path search without an explicit depth.
pub const PATH_DEFAULT_DEPTH: u32 = 8;
/// Largest depth a path search may be asked for (ADR 0217).
/// Fixed limit (ADR 0221): bounds the cost of a path search.
pub const PATH_MAX_DEPTH: u32 = 12;
/// How many paths a search lists when the caller names no number (ADR 0217).
pub const PATH_DEFAULT_PATHS: usize = 3;
/// Largest number of paths a search may list (ADR 0217).
/// Default, tunable (ADR 0221): how many paths a search lists.
pub const PATH_MAX_PATHS: usize = 5;
/// How many symbols a search expands before it stops and says it did not search to the end.
/// Fixed limit (ADR 0221): bounds the cost of a path search.
pub const PATH_MAX_EXPANSIONS: usize = 2_000;
/// How many steps longer than the shortest path an alternative may be.
pub const PATH_EXTRA_STEPS: u32 = 2;
/// How many paths the enumeration looks at before it stops, so a dense graph stays bounded.
/// Fixed limit (ADR 0221): bounds the cost of a path search on a dense graph.
pub const PATH_MAX_CANDIDATES: usize = 5_000;
/// Most characters of one kept answer of the AI explanation; a longer one is not kept (ADR 0212).
/// Fixed limit (ADR 0221): bounds the stored answer of an outside service.
pub const EXPLAIN_ANSWER_MAX_CHARS: usize = 20_000;

/// Most answers of the AI explanation kept for one project; the oldest make room (ADR 0212).
/// Default, tunable (ADR 0221): how many answers are kept per project.
pub const EXPLAIN_ANSWERS_MAX_PER_PROJECT: u32 = 500;

/// How many rows of the symbols no test reaches are read at once for the level of attention of a
/// comparison (ADR 0291).
pub(crate) const UNREACHED_PAGE_ROWS: usize = 5_000;

/// The label of the reach filter that holds every symbol (ADR 0218).
pub(crate) const REACH_FILTER_ALL: &str = "all";
/// The label of the reach filter for symbols no test reaches.
pub(crate) const REACH_FILTER_NOT_REACHED: &str = "not_reached";
/// The label of the reach filter for symbols that tests reach only indirectly.
pub(crate) const REACH_FILTER_INDIRECT: &str = "indirect";
/// The label of the reach filter for the code that deserves a test.
pub(crate) const REACH_FILTER_NEEDS_TEST: &str = "needs_test";
/// The label of the reach sort by name.
pub(crate) const REACH_SORT_NAME: &str = "name";
/// The label of the reach sort by file.
pub(crate) const REACH_SORT_PATH: &str = "path";
/// The label of the sort by the qualified path of the symbol.
pub(crate) const REACH_SORT_QUALIFIED: &str = "qualified";
/// The label of the reach sort by visibility.
pub(crate) const REACH_SORT_VISIBILITY: &str = "visibility";
/// The label of the reach sort by usages.
pub(crate) const REACH_SORT_USAGES: &str = "usages";
/// The label of the reach sort by state.
pub(crate) const REACH_SORT_STATE: &str = "state";
/// The version of the answer of the drift report (ADR 0219).
pub const DRIFT_SCHEMA: u32 = 1;
/// The word of the grouping "every scan" on the wire and the command line (ADR 0219).
pub const DRIFT_GROUP_SCAN: &str = "scan";
/// The word of the grouping "every day".
pub const DRIFT_GROUP_DAY: &str = "day";
/// The word of the grouping "every week".
pub const DRIFT_GROUP_WEEK: &str = "week";
/// The number of figures the drift follows.
pub const DRIFT_FIGURE_COUNT: usize = 4;
/// The size of the window that compares a point with the one before it.
pub const DRIFT_PAIR: usize = 2;
/// The column "30 days ago" of the drift table.
pub const DRIFT_DAYS_MONTH: i64 = 30;
/// The column "6 months ago" of the drift table.
pub const DRIFT_DAYS_HALF_YEAR: i64 = 180;
/// A figure that moved by at most this share of its older value is "the same".
pub const DRIFT_SAME_TOLERANCE_PERCENT: u64 = 5;
/// The base of a share in percent.
pub const PERCENT_BASE: u64 = 100;
/// Seconds of a day, for the windows of the drift report.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Days of a week, for the grouping of the drift report.
pub const WEEK_DAYS: i64 = 7;

/// Most words of a search over the kept answers; the rest of the words are left out (ADR 0212).
/// Fixed limit (ADR 0221): bounds the cost of a search.
pub const EXPLAIN_SEARCH_MAX_WORDS: usize = 8;

/// Most characters of a search over the kept answers; the rest is cut off (ADR 0212).
/// Fixed limit (ADR 0221): bounds the cost of a search.
pub const EXPLAIN_SEARCH_MAX_CHARS: usize = 200;

/// Most hits of a search over the kept answers in one project (ADR 0212).
/// Default, tunable (ADR 0221): the size of the result list.
pub const EXPLAIN_SEARCH_MAX_HITS: u32 = 20;

/// Most words of the snippet that shows a hit of a search over the kept answers (ADR 0212).
pub const EXPLAIN_SEARCH_SNIPPET_WORDS: u32 = 24;

/// The character that opens a marked word in a snippet; the answer text itself never carries it,
/// because the store cuts it out of an answer (ADR 0212).
pub const EXPLAIN_SNIPPET_OPEN: char = '\u{1}';

/// The character that closes a marked word in a snippet.
pub const EXPLAIN_SNIPPET_CLOSE: char = '\u{2}';

/// Most symbols the list of the symbols a call path can start from or lead to holds (ADR 0217).
/// Default, tunable (ADR 0221): the size of the result list.
pub const REACH_MAX_SYMBOLS: usize = 300;

/// Scans the hotspots count over if the caller names no window (ADR 0194).
pub const HOTSPOT_WINDOW: u32 = 30;
/// Most scans of the hotspot window, whatever the caller asks for.
/// Fixed limit (ADR 0221): bounds what a caller can ask for.
pub const HOTSPOT_WINDOW_MAX: u32 = 100;
/// Files of the hotspot view if the caller names no limit.
/// Default, tunable (ADR 0221): the size of the result list.
pub const HOTSPOT_LIMIT: u32 = 300;
/// Most files of the hotspot view, whatever the caller asks for.
/// Fixed limit (ADR 0221): bounds what a caller can ask for.
pub const HOTSPOT_LIMIT_MAX: u32 = 1000;
/// Fewer scans with a history than this give no picture, only a hint.
pub const HOTSPOT_MIN_SCANS: u32 = 5;
/// A file counts as often changed from this share of the scans of the window, in percent.
pub const HOTSPOT_CHANGE_SHARE_PERCENT: u32 = 20;
/// The whole in percent.
pub const HOTSPOT_PERCENT_BASE: u32 = 100;
/// The complexity of a file is higher than at the start of the window.
pub const HOTSPOT_TREND_WORSE: &str = "worse";
/// The complexity of a file is lower than at the start of the window.
pub const HOTSPOT_TREND_BETTER: &str = "better";
/// The complexity of a file is the same as at the start of the window.
pub const HOTSPOT_TREND_SAME: &str = "same";

/// Between the name of a main project and the name of its sub project; no project name has it.
pub const SUB_PROJECT_NAME_SEPARATOR: char = '/';

/// Longest sub path in characters; below the 260 of older Windows so that the main folder fits in front.
pub const SUB_PATH_MAX_LEN: usize = 240;
/// A part of a sub path may not start with it, since a tool would read the part as an option.
pub const SUB_PATH_OPTION_MARK: char = '-';
/// The folder of Git itself; never a sub path, in any spelling.
pub const GIT_DIR_NAME: &str = ".git";
/// The start of the short names (`git~1`, `git~2`, ...) that Windows gives to the folder of Git
/// on some volumes.
pub const GIT_DIR_SHORT_PREFIX: &str = "git~";
/// Windows ignores these at the end of a part, so `.git.` and `.git ` are the folder of Git.
pub const WINDOWS_PART_TRAILING: &[char] = &['.', ' '];
/// Names that Windows reserves for devices, with or without an extension.
pub const WINDOWS_RESERVED_NAMES: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$"];
/// Names that Windows reserves for devices when a number follows.
pub const WINDOWS_NUMBERED_RESERVED: &[&str] = &["com", "lpt"];
/// The numbers that follow a numbered device name.
pub const WINDOWS_DEVICE_NUMBERS: &str = "123456789\u{b9}\u{b2}\u{b3}";
/// The extension of a name starts at this mark; a device name is reserved with an extension too.
pub const EXTENSION_MARK: char = '.';

/// The length of the digest of an editor key in bytes (BLAKE3).
pub const EDITOR_KEY_DIGEST_LEN: usize = 32;
/// Label of the editor kind Visual Studio Code in the pairing request and in the catalog (ADR 0261).
pub const EDITOR_KIND_VSCODE: &str = "vscode";
/// Label of the editor kind Visual Studio in the pairing request and in the catalog (ADR 0261).
pub const EDITOR_KIND_VISUAL_STUDIO: &str = "visualstudio";

/// Folders whose files are tests, test data or examples: a place in them may be ambiguous on
/// purpose, so the list of ambiguous places counts and shows them apart from real code.
pub const EXAMPLE_FOLDERS: &[&str] = &[
    "tests",
    "test",
    "__tests__",
    "fixtures",
    "corpus",
    "examples",
    "e2e",
    "testdata",
];
/// Parts of a file name that mark a test file (`a.test.ts`, `a.spec.js`, `a_test.go`).
pub const EXAMPLE_FILE_MARKS: &[&str] = &[".test.", ".spec.", "_test.", "_tests."];
/// The start of the name of a test file (`test_a.py`).
pub const EXAMPLE_FILE_PREFIX: &str = "test_";
/// How many targets make a place ambiguous.
pub const SEVERAL_TARGETS: usize = 2;

/// The mark that starts a default value in a signature when a pack names none (ADR 0262).
pub const SIGNATURE_ASSIGN_MARK: &str = "=";

/// Log event: one file took long to analyse.
pub const LOG_ANALYZE_SLOW_FILE: &str = "analyze_slow_file";
/// Log event: the analysis made no progress for a while; names the files still in work.
pub const LOG_ANALYZE_STALLED: &str = "analyze_stalled";
/// Log event: the check data of a scan could not be written; the step analyses those files itself.
pub const LOG_CHECK_DATA_NOT_KEPT: &str = "check_data_not_kept";
/// Log event: rows of the check data that no snapshot needs any more were deleted; the number and
/// the time the deletion took.
pub const LOG_CHECK_DATA_SWEPT: &str = "check_data_swept";
/// Log event: the unused check data could not be deleted; the next scan tries again.
pub const LOG_CHECK_DATA_NOT_SWEPT: &str = "check_data_not_swept";
/// Log event: how the analysis of a scan went, also for a scan that was stopped.
pub const LOG_ANALYZE_SUMMARY: &str = "analyze_summary";
/// A file whose analysis takes at least this long is logged, in milliseconds.
pub const SLOW_FILE_MS: u64 = 2_000;
/// How often the analysis is looked at while it runs, in milliseconds.
pub const STALL_CHECK_MS: u64 = 5_000;
/// Waiting for the progress lock that adds up to this much is logged, in milliseconds.
pub const WAIT_WARN_MS: u64 = 1_000;
/// Microseconds in a millisecond.
pub const MICROS_PER_MS: u64 = 1_000;
/// Marks a worker that analyses no file.
pub const IDLE_SLOT: usize = 0;
/// A slot holds the index of its file plus this, so that `IDLE_SLOT` stays free.
pub const SLOT_OFFSET: usize = 1;

/// Most characters of an explanation that an agent writes (ADR 0292).
pub const AGENT_EXPLANATION_MAX_CHARS: usize = 1500;
/// Most characters of the change note that goes with it (ADR 0292).
pub const AGENT_EXPLANATION_NOTE_MAX_CHARS: usize = 300;
/// Most characters of the revision of the code the explanation was written for (ADR 0292).
pub const AGENT_EXPLANATION_REVISION_MAX_CHARS: usize = 40;
/// Most characters of the name of the writing client that is kept (ADR 0292).
pub const AGENT_EXPLANATION_CLIENT_MAX_CHARS: usize = 100;
/// Most explanations of agents a project keeps; the ones of people are counted apart (ADR 0292).
pub const AGENT_EXPLANATIONS_MAX_PER_PROJECT: u32 = 5_000;
/// Most explanations that one write call carries (ADR 0292).
pub const AGENT_EXPLANATIONS_PER_CALL: usize = 20;
/// Most calls that write explanations per minute and project (ADR 0292).
pub const AGENT_EXPLANATION_WRITES_PER_MINUTE: usize = 30;
/// The window of that limit, in seconds.
pub const AGENT_EXPLANATION_RATE_WINDOW_SECONDS: i64 = 60;
/// Entries of the work list when the caller names no limit (ADR 0292).
pub const AGENT_EXPLANATION_LIST_DEFAULT: u32 = 20;
/// Most entries of the work list in one answer (ADR 0292).
pub const AGENT_EXPLANATION_LIST_MAX: u32 = 100;
/// The character that may stand in an explanation besides the printable ones.
pub const AGENT_EXPLANATION_LINE_BREAK: char = '\n';
/// What a line break turns into before the text is checked for hidden characters.
pub const AGENT_EXPLANATION_LINE_BREAK_AS: &str = " ";
/// The name kept for a client that reported none, or one with control or invisible characters.
pub const UNKNOWN_CLIENT_NAME: &str = "agent";

/// The MCP tool that gives an agent the rules of a project (it can never be switched off).
pub const MCP_TOOL_RULES: &str = "get_instructions";

/// The version of this program (the workspace has one version, the release build sets it).
pub const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Separates the numbers of a version (`2.0.0`).
pub const VERSION_CORE_SEPARATOR: char = '.';
/// Starts the pre-release part of a version (`2.0.0-rc.8`).
pub const VERSION_PRE_RELEASE_SEPARATOR: char = '-';
/// Separates the segments of a pre-release part (`rc.8`).
pub const VERSION_PRE_RELEASE_SPLIT: char = '.';

/// How many reviews keep their levels in the cache of `review.levels`; the cache starts again when
/// more are asked for.
pub const LEVELS_CACHE_MAX_REVIEWS: usize = 32;

/// The word of a decision of a person that approved a proposal for an instruction.
pub const DECISION_APPROVED: &str = "approved";
/// The word of a decision of a person that rejected a proposal for an instruction.
pub const DECISION_REJECTED: &str = "rejected";

/// The languages whose properties count as what a type keeps (issue #1688). C# only: its
/// properties are the usual way to hold a base (`State Current { get; set; }`). The properties of
/// Java records are the parameters of the record and made a binary tree node a decorator.
pub const KEPT_PROPERTY_LANGUAGES: [&str; 1] = ["csharp"];

/// The longest wait between two polls of a source of work after failures, in seconds (ADR 0315).
pub const WORK_POLL_BACKOFF_MAX_SECONDS: u64 = 3600;
/// Each failure doubles the wait between two polls.
pub const WORK_POLL_BACKOFF_FACTOR: u32 = 2;
/// How many polls in a row must miss a branch before its work ends (ADR 0315).
pub const WORK_MISSES_TO_END: u32 = 2;
/// The same when the listing is empty: an empty answer is often a fault of the remote, so the
/// works wait longer before they end.
pub const WORK_MISSES_EMPTY_LISTING: u32 = 5;
/// Where the task file of a branch lies in its tree (ADR 0315).
pub const WORK_TASK_FILE_PATH: &str = ".codeskimr/task.md";
/// The most lines of the task file that are asked for; the byte limit is what really bounds it.
pub const WORK_TASK_FILE_LINES: u32 = 20_000;
/// The first line of a file, counted from 1.
pub const WORK_TASK_FIRST_LINE: u32 = 1;
/// The line break the lines of the task file are joined with.
pub const WORK_TASK_LINE_BREAK: &str = "\n";
/// `Debug` names of the report of a task against the result.
pub const WORK_TASK_DEBUG_NAMES: &str = "Names";
/// `Debug` name of the report.
pub const WORK_TASK_DEBUG_REPORT: &str = "TaskReport";
/// `Debug` field of the changed symbols inside the task.
pub const WORK_TASK_DEBUG_INSIDE: &str = "inside";
/// `Debug` field of the changed symbols beyond the task.
pub const WORK_TASK_DEBUG_BEYOND: &str = "beyond";
/// `Debug` field of the symbols of the task that did not change.
pub const WORK_TASK_DEBUG_UNCHANGED: &str = "unchanged";
/// `Debug` field of the count of a list.
pub const WORK_TASK_DEBUG_TOTAL: &str = "total";
/// The most names of one list of the report of a task against the result.
pub const WORK_TASK_REPORT_MAX: usize = 200;

/// The first line of the text to copy for an agent: how many objections it holds.
pub const WORK_COPY_HEAD: &str = "Objections from the review of this work, ";
/// The end of the head line of the text to copy.
pub const WORK_COPY_HEAD_END: &str = ":";
/// The word after the number on the head line.
pub const WORK_COPY_HEAD_COUNT: &str = " in all";
/// Before the kind of an objection.
pub const WORK_COPY_KIND: &str = " kind: ";
/// Before the reason of an objection.
pub const WORK_COPY_REASON: &str = ", reason: ";
/// Before the quoted name of the symbol or file of an objection.
pub const WORK_COPY_TARGET: &str = ", item: ";
/// Before the quoted name, the quote marker.
pub const WORK_COPY_QUOTE: &str = "quote: ";
/// The quote mark around foreign text.
pub const WORK_COPY_QUOTE_MARK: char = '"';
/// The escape mark inside a quote.
pub const WORK_COPY_ESCAPE: char = '\\';
/// What stands for a control character in a quote.
pub const WORK_COPY_BLANK: char = ' ';
/// Between the number of an objection and its text.
pub const WORK_COPY_NUMBER_END: &str = ".";
/// Before the number of objections left out: "and 3 more".
pub const WORK_COPY_MORE_HEAD: &str = "and ";
/// After the number of objections left out.
pub const WORK_COPY_MORE_TAIL: &str = " more";
/// Before the length at the end of the text to copy.
pub const WORK_COPY_LENGTH_HEAD: &str = "Length: ";
/// After the length at the end of the text to copy.
pub const WORK_COPY_LENGTH_TAIL: &str = " characters.";
/// The line break of the text to copy.
pub const WORK_COPY_LINE_BREAK: &str = "\n";
/// The most direct callees whose hashes make the environment hash of a review item (ADR 0315).
pub const REVIEW_ENV_CALLEES: u32 = 200;
/// The most checked items of one review whose environment is read when the review is read.
pub const REVIEW_ENV_ITEMS: usize = 200;
/// Separates the depth from the hash in what a tick keeps of the environment of an item.
pub const REVIEW_ENV_DEPTH_SEPARATOR: char = ':';
/// How many line breaks the last two lines (the "and more" line and the length line) need at most.
pub const WORK_COPY_TAIL_BREAKS: usize = 2;
/// The most digits of the length at the end of the text to copy.
pub const WORK_COPY_LENGTH_DIGITS: usize = 10;

/// The stored and shown word of a plan that waits for the person (ADR 0317).
pub const PLAN_STATE_WAITING: &str = "waiting";
/// The word of a plan that changed after the person approved an earlier version.
pub const PLAN_STATE_WAITING_AFTER_APPROVAL: &str = "changed_after_approval";
/// The word of a plan the person approved.
pub const PLAN_STATE_APPROVED: &str = "approved";
/// The word of a plan the person asked to change.
pub const PLAN_STATE_CHANGES_REQUESTED: &str = "changes_requested";
/// The name `Debug` shows for a plan, which holds foreign text (only lengths follow).
pub const WORK_PLAN_DEBUG_NAME: &str = "WorkPlan";
/// The name `Debug` shows for a decision.
pub const WORK_PLAN_DECISION_DEBUG_NAME: &str = "PlanDecision";
/// The field of the length of the plan text.
pub const WORK_PLAN_DEBUG_TEXT: &str = "text_len";
/// The field of the version of the plan.
pub const WORK_PLAN_DEBUG_VERSION: &str = "version";
/// The field of the state of the plan.
pub const WORK_PLAN_DEBUG_STATE: &str = "state";
/// The field of the length of the comment.
pub const WORK_PLAN_DEBUG_COMMENT: &str = "comment_len";
/// The line break of a plan.
pub const WORK_PLAN_LINE_BREAK: &str = "\n";
/// Most characters of the comment of the person on a plan.
pub const WORK_PLAN_MAX_COMMENT_CHARS: usize = 1000;
/// The name `Debug` shows for the answer an agent reads (only counts and the state follow).
pub const WORK_PLAN_FEEDBACK_DEBUG_NAME: &str = "Feedback";
/// The field of the number of objections.
pub const WORK_PLAN_FEEDBACK_DEBUG_OBJECTIONS: &str = "objections";
