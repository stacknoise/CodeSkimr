//! The ids, text keys and limits of the commands of the screens in this crate.

use codeskimr_application::ports::McpLogLevel;
use codeskimr_codes::i18n;

/// Id of the command that lists the files by changes and complexity (ADR 0194).
pub const STATS_HOTSPOTS: &str = "stats.hotspots";
/// Title key of `stats.hotspots`.
pub const STATS_HOTSPOTS_TITLE: &str = i18n::COMMAND_STATS_HOTSPOTS_TITLE;
/// Description key of `stats.hotspots`.
pub const STATS_HOTSPOTS_DESCRIPTION: &str = i18n::COMMAND_STATS_HOTSPOTS_DESCRIPTION;
/// Id of the command that shows the Git history settings of a project (ADR 0263).
pub const GIT_HISTORY_GET: &str = "git_history.get";
/// Title key of `git_history.get`.
pub const GIT_HISTORY_GET_TITLE: &str = i18n::COMMAND_GIT_HISTORY_GET_TITLE;
/// Description key of `git_history.get`.
pub const GIT_HISTORY_GET_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_GET_DESCRIPTION;
/// Id of the command that lists the commits of a file (ADR 0263).
pub const GIT_HISTORY_FILE: &str = "git_history.file";
/// Title key of `git_history.file`.
pub const GIT_HISTORY_FILE_TITLE: &str = i18n::COMMAND_GIT_HISTORY_FILE_TITLE;
/// Description key of `git_history.file`.
pub const GIT_HISTORY_FILE_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_FILE_DESCRIPTION;
/// Id of the command that lists the tickets that commit subjects name (ADR 0263).
pub const GIT_HISTORY_TICKETS: &str = "git_history.tickets";
/// Title key of `git_history.tickets`.
pub const GIT_HISTORY_TICKETS_TITLE: &str = i18n::COMMAND_GIT_HISTORY_TICKETS_TITLE;
/// Description key of `git_history.tickets`.
pub const GIT_HISTORY_TICKETS_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_TICKETS_DESCRIPTION;
/// Id of the command that shows the commits of one ticket.
pub const GIT_HISTORY_TICKET: &str = "git_history.ticket";
/// Title key of `git_history.ticket`.
pub const GIT_HISTORY_TICKET_TITLE: &str = i18n::COMMAND_GIT_HISTORY_TICKET_TITLE;
/// Description key of `git_history.ticket`.
pub const GIT_HISTORY_TICKET_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_TICKET_DESCRIPTION;
/// The longest ticket `git_history.ticket` accepts, in characters.
pub const GIT_TICKET_MAX_CHARS: usize = 64;
/// The two forms of the built-in ticket rule, by the position `git_history.tickets` filters by.
pub const GIT_TICKET_BUILT_IN_PATTERNS: &[&str] = &["#123", "KEY-123"];
/// How many commits `git_history.file` answers when the caller names no limit.
pub const GIT_FILE_LIMIT_STANDARD: u32 = 100;
/// The most commits `git_history.file` answers.
pub const GIT_FILE_LIMIT_MAX: u32 = 500;
/// The longest path `git_history.file` accepts, in characters.
pub const GIT_PATH_MAX_CHARS: usize = 1000;
/// Id of the command that sums up the history of the symbols of one file (ADR 0263).
pub const GIT_HISTORY_SYMBOLS: &str = "git_history.symbols";
/// Title key of `git_history.symbols`.
pub const GIT_HISTORY_SYMBOLS_TITLE: &str = i18n::COMMAND_GIT_HISTORY_SYMBOLS_TITLE;
/// Description key of `git_history.symbols`.
pub const GIT_HISTORY_SYMBOLS_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_SYMBOLS_DESCRIPTION;
/// Id of the command that names the main author of a file and its symbols (ADR 0263, 3d).
pub const GIT_HISTORY_BLAME: &str = "git_history.blame";
/// Title key of `git_history.blame`.
pub const GIT_HISTORY_BLAME_TITLE: &str = i18n::COMMAND_GIT_HISTORY_BLAME_TITLE;
/// Description key of `git_history.blame`.
pub const GIT_HISTORY_BLAME_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_BLAME_DESCRIPTION;
/// How many files and projects whose blame failed are remembered until the head moves.
pub const GIT_BLAME_FAILURES_KEPT: usize = 1_000;
/// How many requests may wait for their turn to blame; more are answered `busy`.
pub const GIT_BLAME_WAITING_MAX: usize = 8;
/// How long the job that reads the knowledge distribution waits before it asks again while an
/// interactive blame waits for its turn, in milliseconds.
pub const GIT_BLAME_YIELD_MILLIS: u64 = 20;
/// The figure of a share that is all of the lines.
pub const PERCENT: u32 = 100;
/// The most symbols `git_history.symbols` sums up in one call; the rest is left out.
pub const GIT_SYMBOLS_MAX: usize = 500;
/// How many months `git_history.symbols` counts back, one figure for each.
pub const GIT_SYMBOL_MONTHS: usize = 12;
/// Id of the command that names the symbols the commits of one ticket changed (ADR 0263).
pub const GIT_HISTORY_TICKET_SYMBOLS: &str = "git_history.ticket_symbols";
/// Title key of `git_history.ticket_symbols`.
pub const GIT_HISTORY_TICKET_SYMBOLS_TITLE: &str = i18n::COMMAND_GIT_HISTORY_TICKET_SYMBOLS_TITLE;
/// Description key of `git_history.ticket_symbols`.
pub const GIT_HISTORY_TICKET_SYMBOLS_DESCRIPTION: &str =
    i18n::COMMAND_GIT_HISTORY_TICKET_SYMBOLS_DESCRIPTION;
/// The most changed files (with their lines) `git_history.ticket_symbols` reads for one ticket.
pub const GIT_TICKET_RANGES_MAX: u32 = 2000;
/// The most files whose symbols `git_history.ticket_symbols` looks up.
pub const GIT_TICKET_FILES_MAX: usize = 200;
/// The most symbols `git_history.ticket_symbols` answers.
pub const GIT_TICKET_SYMBOLS_MAX: usize = 500;
/// For how many tickets of a list `git_history.tickets` counts the symbols; the others show none.
pub const GIT_TICKET_COUNTED_MAX: usize = 50;
/// Id of the command that lists the files commits change often (ADR 0263, package 4).
pub const GIT_HISTORY_HOTSPOTS: &str = "git_history.hotspots";
/// Title key of `git_history.hotspots`.
pub const GIT_HISTORY_HOTSPOTS_TITLE: &str = i18n::COMMAND_GIT_HISTORY_HOTSPOTS_TITLE;
/// Description key of `git_history.hotspots`.
pub const GIT_HISTORY_HOTSPOTS_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_HOTSPOTS_DESCRIPTION;
/// The months `git_history.hotspots` counts back when the call names none.
pub const GIT_HOTSPOT_MONTHS: u32 = 3;
/// The most months `git_history.hotspots` counts back.
pub const GIT_HOTSPOT_MONTHS_MAX: u32 = 60;
/// The fewest commits that make a file often changed, however short the period.
pub const GIT_HOTSPOT_COMMITS_MIN: u32 = 3;
/// Id of the command that lists the rings among the modules that only exist over uncertain
/// references.
pub const GRAPH_POSSIBLE_CYCLES: &str = "graph.possible_cycles";
/// Title key of `graph.possible_cycles`.
pub const GRAPH_POSSIBLE_CYCLES_TITLE: &str = i18n::COMMAND_GRAPH_POSSIBLE_CYCLES_TITLE;
/// Description key of `graph.possible_cycles`.
pub const GRAPH_POSSIBLE_CYCLES_DESCRIPTION: &str = i18n::COMMAND_GRAPH_POSSIBLE_CYCLES_DESCRIPTION;
/// Id of the command that lists what the rules would find over the uncertain references.
pub const RULES_POSSIBLE: &str = "rules.possible";
/// Title key of `rules.possible`.
pub const RULES_POSSIBLE_TITLE: &str = i18n::COMMAND_RULES_POSSIBLE_TITLE;
/// Description key of `rules.possible`.
pub const RULES_POSSIBLE_DESCRIPTION: &str = i18n::COMMAND_RULES_POSSIBLE_DESCRIPTION;
/// Id of the command that lists the files commits change together (ADR 0263, package 4).
pub const GIT_HISTORY_COUPLING: &str = "git_history.coupling";
/// Title key of `git_history.coupling`.
pub const GIT_HISTORY_COUPLING_TITLE: &str = i18n::COMMAND_GIT_HISTORY_COUPLING_TITLE;
/// Description key of `git_history.coupling`.
pub const GIT_HISTORY_COUPLING_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_COUPLING_DESCRIPTION;
/// The months `git_history.coupling` counts back when the call names none.
pub const GIT_COUPLING_MONTHS: u32 = 12;
/// The most months `git_history.coupling` counts back.
pub const GIT_COUPLING_MONTHS_MAX: u32 = 60;
/// The most commits `git_history.coupling` reads, the newest ones; older ones are left out.
pub const GIT_COUPLING_COMMITS_MAX: u32 = 5000;
/// Id of the command that reads the knowledge distribution (ADR 0263, package 5).
pub const GIT_HISTORY_KNOWLEDGE: &str = "git_history.knowledge";
/// Title key of `git_history.knowledge`.
pub const GIT_HISTORY_KNOWLEDGE_TITLE: &str = i18n::COMMAND_GIT_HISTORY_KNOWLEDGE_TITLE;
/// Description key of `git_history.knowledge`.
pub const GIT_HISTORY_KNOWLEDGE_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_KNOWLEDGE_DESCRIPTION;
/// Id of the command that starts the reading of the knowledge distribution.
pub const GIT_HISTORY_KNOWLEDGE_READ: &str = "git_history.knowledge_read";
/// Title key of `git_history.knowledge_read`.
pub const GIT_HISTORY_KNOWLEDGE_READ_TITLE: &str = i18n::COMMAND_GIT_HISTORY_KNOWLEDGE_READ_TITLE;
/// Description key of `git_history.knowledge_read`.
pub const GIT_HISTORY_KNOWLEDGE_READ_DESCRIPTION: &str =
    i18n::COMMAND_GIT_HISTORY_KNOWLEDGE_READ_DESCRIPTION;
/// Name of the thread that reads the knowledge distribution.
pub const GIT_KNOWLEDGE_THREAD_NAME: &str = "git-history-knowledge";
/// The most files one reading blames, in the order of their path (ADR 0263, package 5).
pub const KNOWLEDGE_FILES_MAX: usize = 3000;
/// The fixed deadline of one reading in seconds; files left over are not counted.
pub const KNOWLEDGE_SECONDS_MAX: i64 = 1800;
/// The most persons an answer names for one module; the rest is one line without a name.
pub const KNOWLEDGE_PERSONS_MAX: usize = 5;
/// A person with a smaller share of a module than this (in percent) is part of "others".
pub const KNOWLEDGE_PERSON_MIN_PERCENT: u32 = 5;
/// A module whose bus factor is this holds all its lines in one person's hands.
pub const KNOWLEDGE_BUS_ONLY: u32 = 1;
/// A module whose bus factor is this is held by two persons.
pub const KNOWLEDGE_BUS_TIGHT: u32 = 2;
/// The module name prefix of files that no namespace holds symbols of.
pub const KNOWLEDGE_FILES_MODULE: &str = "(files)/";
/// The part of that name for a file in the root of the project.
pub const KNOWLEDGE_ROOT_PART: &str = ".";
/// The separator of the parts of a path.
pub const KNOWLEDGE_PATH_SEPARATOR: char = '/';
/// Log event: the reading of the knowledge distribution ended (numbers and a label, never a name).
pub const LOG_GIT_KNOWLEDGE_ENDED: &str = "git_history_knowledge_ended";
/// Id of the command that changes them.
pub const GIT_HISTORY_SET: &str = "git_history.set";
/// Title key of `git_history.set`.
pub const GIT_HISTORY_SET_TITLE: &str = i18n::COMMAND_GIT_HISTORY_SET_TITLE;
/// Description key of `git_history.set`.
pub const GIT_HISTORY_SET_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_SET_DESCRIPTION;
/// Id of the command that reads the Git history of a project.
pub const GIT_HISTORY_IMPORT: &str = "git_history.import";
/// Title of that command.
pub const GIT_HISTORY_IMPORT_TITLE: &str = i18n::COMMAND_GIT_HISTORY_IMPORT_TITLE;
/// Description of that command.
pub const GIT_HISTORY_IMPORT_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_IMPORT_DESCRIPTION;
/// Name of the thread that reads the Git history of a project.
pub const GIT_IMPORT_THREAD_NAME: &str = "git-history-import";
/// How many seconds a month of the depth has (30 days; the depth is a rough window).
pub const GIT_IMPORT_MONTH_SECONDS: i64 = 2_592_000;
/// Log event: the reading of a history ended (numbers and a label, never a name).
pub const LOG_GIT_IMPORT_ENDED: &str = "git_history_import_ended";
/// What the log says when the reading of a history ended without a failure.
pub const LOG_GIT_IMPORT_DONE: &str = "done";
/// The id of the command that clears the history.
pub const GIT_HISTORY_CLEAR: &str = "git_history.clear";
/// Title key of `git_history.clear`.
pub const GIT_HISTORY_CLEAR_TITLE: &str = i18n::COMMAND_GIT_HISTORY_CLEAR_TITLE;
/// Description key of `git_history.clear`.
pub const GIT_HISTORY_CLEAR_DESCRIPTION: &str = i18n::COMMAND_GIT_HISTORY_CLEAR_DESCRIPTION;
/// Id of the command that finds the snapshot a tag, commit or branch stands for (ADR 0263).
pub const SNAPSHOTS_RESOLVE_BASE: &str = "snapshots.resolve_base";
/// Title key of `snapshots.resolve_base`.
pub const SNAPSHOTS_RESOLVE_BASE_TITLE: &str = i18n::COMMAND_SNAPSHOTS_RESOLVE_BASE_TITLE;
/// Description key of `snapshots.resolve_base`.
pub const SNAPSHOTS_RESOLVE_BASE_DESCRIPTION: &str =
    i18n::COMMAND_SNAPSHOTS_RESOLVE_BASE_DESCRIPTION;
/// Id of the command that scans the base of a comparison (ADR 0305).
pub const SNAPSHOTS_SCAN_BASE: &str = "snapshots.scan_base";
/// Title key of `snapshots.scan_base`.
pub const SNAPSHOTS_SCAN_BASE_TITLE: &str = i18n::COMMAND_SNAPSHOTS_SCAN_BASE_TITLE;
/// Description key of `snapshots.scan_base`.
pub const SNAPSHOTS_SCAN_BASE_DESCRIPTION: &str = i18n::COMMAND_SNAPSHOTS_SCAN_BASE_DESCRIPTION;
/// Id of the command that deletes the base scans of a project (ADR 0305).
pub const SNAPSHOTS_DELETE_BASE: &str = "snapshots.delete_base";
/// Title key of `snapshots.delete_base`.
pub const SNAPSHOTS_DELETE_BASE_TITLE: &str = i18n::COMMAND_SNAPSHOTS_DELETE_BASE_TITLE;
/// Description key of `snapshots.delete_base`.
pub const SNAPSHOTS_DELETE_BASE_DESCRIPTION: &str = i18n::COMMAND_SNAPSHOTS_DELETE_BASE_DESCRIPTION;
/// Id of the command that gives the drift of the architecture over the scans (ADR 0219).
pub const STATS_DRIFT: &str = "stats.drift";
/// Title key of `stats.drift`.
pub const STATS_DRIFT_TITLE: &str = i18n::COMMAND_STATS_DRIFT_TITLE;
/// Description key of `stats.drift`.
pub const STATS_DRIFT_DESCRIPTION: &str = i18n::COMMAND_STATS_DRIFT_DESCRIPTION;
/// Id of the command that gives the series of one file over the scans (ADR 0194).
pub const HOTSPOT_SERIES: &str = "stats.hotspot_series";
/// Title key of `stats.hotspot_series`.
pub const HOTSPOT_SERIES_TITLE: &str = i18n::COMMAND_STATS_HOTSPOT_SERIES_TITLE;
/// Description key of `stats.hotspot_series`.
pub const HOTSPOT_SERIES_DESCRIPTION: &str = i18n::COMMAND_STATS_HOTSPOT_SERIES_DESCRIPTION;
/// Id of the command that lists the files that change in the same scans (ADR 0220).
pub const STATS_CHANGE_COUPLING: &str = "stats.change_coupling";
/// Title key of `stats.change_coupling`.
pub const STATS_CHANGE_COUPLING_TITLE: &str = i18n::COMMAND_STATS_CHANGE_COUPLING_TITLE;
/// Description key of `stats.change_coupling`.
pub const STATS_CHANGE_COUPLING_DESCRIPTION: &str = i18n::COMMAND_STATS_CHANGE_COUPLING_DESCRIPTION;
/// Id of the command that gives the files of the code map (ADR 0195).
pub const STATS_CODE_MAP: &str = "stats.code_map";
/// Title key of `stats.code_map`.
pub const STATS_CODE_MAP_TITLE: &str = i18n::COMMAND_STATS_CODE_MAP_TITLE;
/// Description key of `stats.code_map`.
pub const STATS_CODE_MAP_DESCRIPTION: &str = i18n::COMMAND_STATS_CODE_MAP_DESCRIPTION;
/// Files of the code map if the caller names no limit, and the most it ever holds.
/// Default, tunable (ADR 0221): the caller may name a lower limit.
pub const CODE_MAP_LIMIT: u32 = 2000;
/// How many folders of a path make the group of a file in the code map.
pub const CODE_MAP_GROUP_DEPTH: usize = 2;
/// The group of a file that lies in no folder.
pub const CODE_MAP_ROOT_GROUP: &str = ".";
/// The separator of the parts of a path.
pub const CODE_MAP_PATH_SEPARATOR: char = '/';
/// Id of the command that finds the shortest call path between two symbols (ADR 0217).
pub const SYMBOLS_PATH: &str = "symbols.path";
/// Title key of `symbols.path`.
pub const SYMBOLS_PATH_TITLE: &str = i18n::COMMAND_SYMBOLS_PATH_TITLE;
/// Description key of `symbols.path`.
pub const SYMBOLS_PATH_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_PATH_DESCRIPTION;
/// Id of the command that lists the symbols a call path can start from or lead to (ADR 0217).
pub const SYMBOLS_PATH_REACH: &str = "symbols.path_reach";
/// Title key of `symbols.path_reach`.
pub const SYMBOLS_PATH_REACH_TITLE: &str = i18n::COMMAND_SYMBOLS_PATH_REACH_TITLE;
/// Description key of `symbols.path_reach`.
pub const SYMBOLS_PATH_REACH_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_PATH_REACH_DESCRIPTION;
/// Steps of one read of the calls of a symbol: the direct ones.
pub const DIRECT_DEPTH: u32 = 1;
/// The most references one read of a symbol returns.
/// Fixed limit (ADR 0221): protects the answer size of one read.
pub const USAGES_LIMIT: u32 = 500;
/// Id of the command that lists the code no test reaches (ADR 0218).
pub const TESTS_UNTESTED: &str = "tests.untested";
/// Title key of `tests.untested`.
pub const TESTS_UNTESTED_TITLE: &str = i18n::COMMAND_TESTS_UNTESTED_TITLE;
/// Description key of `tests.untested`.
pub const TESTS_UNTESTED_DESCRIPTION: &str = i18n::COMMAND_TESTS_UNTESTED_DESCRIPTION;
/// Id of the command that lists the tests that reach one symbol (ADR 0218).
pub const TESTS_FOR_SYMBOL: &str = "tests.for_symbol";
/// Title key of `tests.for_symbol`.
pub const TESTS_FOR_SYMBOL_TITLE: &str = i18n::COMMAND_TESTS_FOR_SYMBOL_TITLE;
/// Description key of `tests.for_symbol`.
pub const TESTS_FOR_SYMBOL_DESCRIPTION: &str = i18n::COMMAND_TESTS_FOR_SYMBOL_DESCRIPTION;
/// Rows of the list of `tests.untested` and tests of `tests.for_symbol` if the caller names no limit.
/// Default, tunable (ADR 0221): the caller may name another limit.
pub const TESTS_LIMIT: u32 = 100;
/// The most rows `tests.untested` and `tests.for_symbol` give.
/// Fixed limit (ADR 0221): protects the answer size.
pub const TESTS_LIMIT_MAX: u32 = 1000;
/// How near the tests reach a symbol: in a few steps (`tests.untested`).
pub const REACH_DIRECT: &str = "direct";
/// How near the tests reach a symbol: over many steps.
pub const REACH_INDIRECT: &str = "indirect";
/// How near the tests reach a symbol: not at all.
pub const REACH_NOT_REACHED: &str = "not_reached";

/// The label of an answer that is an explanation, in a search hit.
pub const OUTPUT_EXPLANATION: &str = "explanation";
/// The label of an answer that is a pseudocode, in a search hit.
pub const OUTPUT_PSEUDOCODE: &str = "pseudocode";
/// The label of the answer language German in a search hit.
pub const ANSWER_LANGUAGE_DE: &str = "de";
/// The label of the answer language English in a search hit.
pub const ANSWER_LANGUAGE_EN: &str = "en";

/// Id of the command of the quick search.
pub const SEARCH_QUERY: &str = "search.query";
/// Most hits the quick search returns.
/// Default, tunable (ADR 0221): the caller may name another limit.
pub const SEARCH_LIMIT: u32 = 50;
/// How many hits a search with a kind filter looks at before it keeps the ones of the kind.
pub const SEARCH_KIND_FETCH: u32 = 1000;
/// The fewest hits a project gets in a search over all projects.
pub const SEARCH_MIN_SHARE: u32 = 5;
/// The most files a search returns.
/// Fixed limit (ADR 0221): the file list is a hint, not a result list.
pub const SEARCH_FILE_LIMIT: u32 = 10;
/// Title key of `search.query`.
pub const SEARCH_TITLE: &str = i18n::COMMAND_SEARCH_QUERY_TITLE;
/// Description key of `search.query`.
pub const SEARCH_DESCRIPTION: &str = i18n::COMMAND_SEARCH_QUERY_DESCRIPTION;
/// Id of the command `architecture.settings_get` (ADR 0188).
pub const ARCHITECTURE_SETTINGS_GET: &str = "architecture.settings_get";
/// Title key of `architecture.settings_get`.
pub const ARCHITECTURE_SETTINGS_GET_TITLE: &str = i18n::COMMAND_ARCHITECTURE_SETTINGS_GET_TITLE;
/// Description key of `architecture.settings_get`.
pub const ARCHITECTURE_SETTINGS_GET_DESCRIPTION: &str =
    i18n::COMMAND_ARCHITECTURE_SETTINGS_GET_DESCRIPTION;
/// Id of the command `architecture.settings_set` (ADR 0188).
pub const ARCHITECTURE_SETTINGS_SET: &str = "architecture.settings_set";
/// Title key of `architecture.settings_set`.
pub const ARCHITECTURE_SETTINGS_SET_TITLE: &str = i18n::COMMAND_ARCHITECTURE_SETTINGS_SET_TITLE;
/// Description key of `architecture.settings_set`.
pub const ARCHITECTURE_SETTINGS_SET_DESCRIPTION: &str =
    i18n::COMMAND_ARCHITECTURE_SETTINGS_SET_DESCRIPTION;
/// Version of the answers of the commands of the setting `architecture.agent_write`.
pub const ARCHITECTURE_SCHEMA: u32 = 1;

/// Id of the command `explain_agents.settings_get` (ADR 0292).
pub const EXPLAIN_AGENTS_SETTINGS_GET: &str = "explain_agents.settings_get";
/// Title key of `explain_agents.settings_get`.
pub const EXPLAIN_AGENTS_SETTINGS_GET_TITLE: &str = i18n::COMMAND_EXPLAIN_AGENTS_SETTINGS_GET_TITLE;
/// Description key of `explain_agents.settings_get`.
pub const EXPLAIN_AGENTS_SETTINGS_GET_DESCRIPTION: &str =
    i18n::COMMAND_EXPLAIN_AGENTS_SETTINGS_GET_DESCRIPTION;
/// Id of the command `explain_agents.settings_set` (ADR 0292).
pub const EXPLAIN_AGENTS_SETTINGS_SET: &str = "explain_agents.settings_set";
/// Title key of `explain_agents.settings_set`.
pub const EXPLAIN_AGENTS_SETTINGS_SET_TITLE: &str = i18n::COMMAND_EXPLAIN_AGENTS_SETTINGS_SET_TITLE;
/// Description key of `explain_agents.settings_set`.
pub const EXPLAIN_AGENTS_SETTINGS_SET_DESCRIPTION: &str =
    i18n::COMMAND_EXPLAIN_AGENTS_SETTINGS_SET_DESCRIPTION;
/// Id of the command `explain_agents.get` (ADR 0292).
pub const EXPLAIN_AGENTS_GET: &str = "explain_agents.get";
/// Title key of `explain_agents.get`.
pub const EXPLAIN_AGENTS_GET_TITLE: &str = i18n::COMMAND_EXPLAIN_AGENTS_GET_TITLE;
/// Description key of `explain_agents.get`.
pub const EXPLAIN_AGENTS_GET_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AGENTS_GET_DESCRIPTION;
/// Id of the command `explain_agents.delete` (ADR 0292).
pub const EXPLAIN_AGENTS_DELETE: &str = "explain_agents.delete";
/// Title key of `explain_agents.delete`.
pub const EXPLAIN_AGENTS_DELETE_TITLE: &str = i18n::COMMAND_EXPLAIN_AGENTS_DELETE_TITLE;
/// Description key of `explain_agents.delete`.
pub const EXPLAIN_AGENTS_DELETE_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AGENTS_DELETE_DESCRIPTION;
/// Version of the answers of the commands of the explanations that agents write.
pub const EXPLAIN_AGENTS_SCHEMA: u32 = 1;
/// The word of a symbol without an explanation of an agent.
pub const EXPLAIN_AGENTS_STATE_MISSING: &str = "missing";
/// The word of a symbol whose explanation of an agent is outdated.
pub const EXPLAIN_AGENTS_STATE_OUTDATED: &str = "outdated";
/// The word of a symbol whose explanation of an agent is current.
pub const EXPLAIN_AGENTS_STATE_CURRENT: &str = "current";

/// What stands between the number of a line and the line in the text that is sent as pseudocode
/// input.
pub const NUMBER_SEPARATOR: &str = ": ";
/// The mark of a code fence.
pub const FENCE_MARK: &str = "```";
/// Most entries a pseudocode answer may have; more is not an answer to take.
/// Fixed limit (ADR 0221): protects against a runaway answer of the model.
pub const PSEUDOCODE_MAX_ENTRIES: usize = 2000;
/// Most characters one sentence of a pseudocode answer may have.
/// Fixed limit (ADR 0221): protects against a runaway answer of the model.
pub const PSEUDOCODE_MAX_TEXT_CHARS: usize = 1000;
/// Most findings an answer of a code review may have; more is not an answer to take.
/// Fixed limit (ADR 0221): protects against a runaway answer of the model.
pub const REVIEW_MAX_FINDINGS: usize = 500;
/// Most characters the title of a finding may have.
/// Fixed limit (ADR 0221): protects against a runaway answer of the model.
pub const REVIEW_MAX_TITLE_CHARS: usize = 300;
/// Most characters the text of a finding may have.
/// Fixed limit (ADR 0221): protects against a runaway answer of the model.
pub const REVIEW_MAX_TEXT_CHARS: usize = 5000;
/// The patterns of the file names that a review never sends (ADR 0257 point 3); built in.
pub const REVIEW_SENSITIVE_NAMES: &str = include_str!("../../../config/review-sensitive-names.txt");
/// Starts a comment line of that list.
pub const COMMENT_MARK: char = '#';
/// The wildcard of a file name pattern.
pub const GLOB_ANY: char = '*';
/// The separator of the parts of a relative path.
pub const PATH_SEPARATOR: char = '/';
/// The line that introduces a file in the text of a review; the path follows.
pub const REVIEW_FILE_HEADER: &str = "File: ";
/// How many lines at the start of a file are searched for a marker of generated code (ADR 0257).
/// Fixed limit (ADR 0221): bounds the part of a file that is searched.
pub const REVIEW_GENERATED_HEAD_LINES: usize = 20;
/// Characters of text that count as one token for the estimate shown before a review.
/// Fixed limit (ADR 0221): the rule of thumb of the estimate.
pub const CHARS_PER_TOKEN: u32 = 4;
/// What ends a line in the text that is sent.
pub const TEXT_LINE_END: char = '\n';
/// The tab, which stays in the text of a finding.
pub const TEXT_TAB: char = '\t';
/// The severity word for the most serious finding.
pub const SEVERITY_HIGH: &str = "high";
/// The severity word for a finding of middle weight.
pub const SEVERITY_MEDIUM: &str = "medium";
/// The severity word for a minor finding.
pub const SEVERITY_LOW: &str = "low";
/// The severity word for a remark that is no fault.
pub const SEVERITY_NOTE: &str = "note";
/// A line end.
pub const LINE_JOIN: &str = "\n";

/// The word of the digest for a type (ADR 0228).
pub const SUBJECT_TYPE: &str = "type";
/// The word of the digest for a declaration without a body (ADR 0228).
pub const SUBJECT_DECLARATION: &str = "declaration";
/// The word of the digest for a module or a namespace (ADR 0259).
pub const SUBJECT_MODULE: &str = "module";
/// Member of the answer of `conventions.check` that holds the findings.
pub const CONVENTIONS_FINDINGS: &str = "findings";
/// Member of a finding or of a place that holds the qualified name of a function.
pub const CONVENTIONS_SYMBOL: &str = "symbol";
/// Member added beside a qualified name: the symbol of the newest scan, or `null`.
pub const CONVENTIONS_SYMBOL_REF: &str = "symbol_ref";
/// Member of a finding that holds the function a copy copies (`CHK-102`).
pub const CONVENTIONS_COPIED: &str = "duplicate_of";

/// The word an export names the level `Simple` of an explanation by.
pub const EXPORT_LEVEL_SIMPLE: &str = "simple";
/// The word an export names the level `Precise` of an explanation by.
pub const EXPORT_LEVEL_PRECISE: &str = "precise";
/// The word an export names the language `De` of an explanation by.
pub const EXPORT_LANGUAGE_DE: &str = "de";
/// The word an export names the language `En` of an explanation by.
pub const EXPORT_LANGUAGE_EN: &str = "en";

/// Folder of the UI folder that holds the export page.
pub const EXPORT_BUNDLE_DIR: &str = "export";
/// The page the export is made from: the built UI in one file, with a place for the data.
pub const EXPORT_BUNDLE_FILE: &str = "export.html";
/// Separator of the paths in the list of embedded UI files.
pub const EXPORT_PATH_SEPARATOR: &str = "/";
/// The place in that file where the data block goes, exactly once.
pub const EXPORT_DATA_PLACEHOLDER: &str = "__CODESKIMR_EXPORT_DATA__";
/// A character that must not stand in the data block as it is: it could end the script element.
pub const EXPORT_ESCAPED_CHAR: char = '<';
/// What takes its place; JSON reads it back as the character.
pub const EXPORT_ESCAPE: &str = "\\u003c";

/// Id of the command that shows the MCP switch and the log settings.
pub const MCP_LOG_SETTINGS: &str = "mcp_log.settings";
/// Title key of `mcp_log.settings`.
pub const MCP_LOG_SETTINGS_TITLE: &str = i18n::COMMAND_MCP_LOG_SETTINGS_TITLE;
/// Description key of `mcp_log.settings`.
pub const MCP_LOG_SETTINGS_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_SETTINGS_DESCRIPTION;
/// Id of the command that changes the MCP switch or the log level.
pub const MCP_LOG_SETTINGS_SET: &str = "mcp_log.settings_set";
/// Title key of `mcp_log.settings_set`.
pub const MCP_LOG_SETTINGS_SET_TITLE: &str = i18n::COMMAND_MCP_LOG_SETTINGS_SET_TITLE;
/// Description key of `mcp_log.settings_set`.
pub const MCP_LOG_SETTINGS_SET_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_SETTINGS_SET_DESCRIPTION;
/// The version of the answers of the MCP settings commands.
pub const MCP_SETTINGS_SCHEMA: u32 = 1;
/// The levels of the MCP log, in the order of the settings (ADR 0131).
pub const MCP_LOG_LEVELS: [McpLogLevel; 4] = [
    McpLogLevel::Off,
    McpLogLevel::Metadata,
    McpLogLevel::ParamsShort,
    McpLogLevel::ParamsFull,
];
/// Id of the command that returns the stored answer of one call of the MCP log (ADR 0273).
pub const MCP_LOG_ANSWER: &str = "mcp_log.answer";
/// Title key of `mcp_log.answer`.
pub const MCP_LOG_ANSWER_TITLE: &str = i18n::COMMAND_MCP_LOG_ANSWER_TITLE;
/// Description key of `mcp_log.answer`.
pub const MCP_LOG_ANSWER_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_ANSWER_DESCRIPTION;
/// The version of the answer of `mcp_log.answer`.
pub const MCP_ANSWER_SCHEMA: u32 = 1;
/// Id of the command that adds the calls of the MCP log up into sessions and figures (ADR 0239).
pub const MCP_LOG_STATS: &str = "mcp_log.stats";
/// Title key of `mcp_log.stats`.
pub const MCP_LOG_STATS_TITLE: &str = i18n::COMMAND_MCP_LOG_STATS_TITLE;
/// Description key of `mcp_log.stats`.
pub const MCP_LOG_STATS_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_STATS_DESCRIPTION;
/// How many sessions `mcp_log.stats` lists, the newest first. Fixed limit (ADR 0239).
pub const MCP_STATS_SESSIONS_MAX: usize = 50;
/// The version of the answer of `mcp_log.stats`.
pub const MCP_STATS_SCHEMA: u32 = 2;

/// Id of the command that lists a window of the findings of the last convention check (ADR 0244).
pub const CONVENTIONS_FINDINGS_COMMAND: &str = "conventions.findings";
/// Title key of `conventions.findings`.
pub const CONVENTIONS_FINDINGS_TITLE: &str = i18n::COMMAND_CONVENTIONS_FINDINGS_TITLE;
/// Description key of `conventions.findings`.
pub const CONVENTIONS_FINDINGS_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_FINDINGS_DESCRIPTION;
/// How many findings a window holds when the caller names no limit.
pub const FINDINGS_WINDOW_DEFAULT: usize = 100;
/// The most findings one window may hold.
pub const FINDINGS_WINDOW_MAX: usize = 1000;
/// Member of a finding that holds the code of its rule.
pub const FINDING_CODE: &str = "code";
/// Member of a finding that holds its severity word.
pub const FINDING_SEVERITY: &str = "severity";
/// Member of a finding that holds its path below the project.
pub const FINDING_PATH: &str = "path";
/// Member of a finding that holds its first line.
pub const FINDING_LINE: &str = "line";
/// Member of a finding that holds the function it copies (its symbol, path and line).
pub const FINDING_TARGET: &str = "duplicate_of";
/// Member of a finding that is `true` for a finding of the baseline.
pub const FINDING_KNOWN: &str = "known";
/// The members of a finding that hold what the rule measures, in the order the first one set wins.
pub const FINDING_MEASURES: [&str; 4] = ["lines", "value", "literals", "similarity_percent"];

/// Key of the list of allowed numbers in the table `conventions` (ADR 0246).
pub const ALLOWED_NUMBERS_KEY: &str = "allowed_numbers";
/// Key of the list of allowed texts in the table `conventions` (ADR 0246).
pub const ALLOWED_STRINGS_KEY: &str = "allowed_strings";
/// Most entries one list of allowed numbers or texts holds. Fixed limit (ADR 0221): bounds what one write call may carry.
pub const MAX_ALLOWED: usize = 200;
/// Most characters one entry of those lists has. Fixed limit (ADR 0221): bounds what one write call may carry.
pub const MAX_ALLOWED_CHARS: usize = 200;
/// Id of the command that builds the texts of the setup help for agents (ADR 0248).
pub const AGENT_SETUP_GET: &str = "agent_setup.get";
/// Title key of `agent_setup.get`.
pub const AGENT_SETUP_GET_TITLE: &str = i18n::COMMAND_AGENT_SETUP_GET_TITLE;
/// Description key of `agent_setup.get`.
pub const AGENT_SETUP_GET_DESCRIPTION: &str = i18n::COMMAND_AGENT_SETUP_GET_DESCRIPTION;
/// The longest folder path the setup help accepts, in bytes. Fixed limit (ADR 0248).
pub const AGENT_SETUP_FOLDER_MAX: usize = 4096;
/// The text of the section for `CLAUDE.md` that the setup help shows (ADR 0248).
pub const AGENT_SETUP_INSTRUCTIONS: &str = include_str!("../templates/agent-setup/claude-md.md");
/// The example of hooks for the settings of an agent that the setup help shows (ADR 0248).
pub const AGENT_SETUP_HOOKS: &str = include_str!("../templates/agent-setup/hooks.json");
/// Id of the part with the entry for `.mcp.json`.
pub const AGENT_SETUP_PART_MCP: &str = "mcp";
/// Id of the part with the section for `CLAUDE.md`.
pub const AGENT_SETUP_PART_INSTRUCTIONS: &str = "instructions";
/// Id of the part with the example hooks.
pub const AGENT_SETUP_PART_HOOKS: &str = "hooks";
/// The file the entry of the MCP server goes into.
pub const AGENT_SETUP_FILE_MCP: &str = ".mcp.json";
/// The file the section of instructions goes into.
pub const AGENT_SETUP_FILE_INSTRUCTIONS: &str = "CLAUDE.md";
/// The file the example hooks go into.
pub const AGENT_SETUP_FILE_HOOKS: &str = ".claude/settings.json";
/// The format of a part that is JSON.
pub const AGENT_SETUP_FORMAT_JSON: &str = "json";
/// The format of a part that is Markdown.
pub const AGENT_SETUP_FORMAT_MARKDOWN: &str = "markdown";
/// Key of the servers in the file `.mcp.json`.
pub const AGENT_SETUP_KEY_SERVERS: &str = "mcpServers";
/// Name under which the server is entered.
pub const AGENT_SETUP_SERVER_NAME: &str = "codeskimr";
/// Key of the program of a server.
pub const AGENT_SETUP_KEY_COMMAND: &str = "command";
/// Key of the arguments of a server.
pub const AGENT_SETUP_KEY_ARGS: &str = "args";
/// The program an agent starts.
pub const AGENT_SETUP_PROGRAM: &str = "codeskimr";
/// The sub-command of the program that serves MCP.
pub const AGENT_SETUP_ARG_MCP: &str = "mcp";
/// The option that names the project folder.
pub const AGENT_SETUP_ARG_PROJECT: &str = "--project";
/// The option that chooses the tool profile.
pub const AGENT_SETUP_ARG_TOOLS: &str = "--tools";
/// The value of `--tools` for the short tool list.
pub const AGENT_SETUP_TOOLS_CORE: &str = "core";
/// Id of the command that looks into a folder for sub projects (ADR 0256).
pub const PROJECTS_BROWSE: &str = "projects.browse";
/// Title key of `projects.browse`.
pub const PROJECTS_BROWSE_TITLE: &str = i18n::COMMAND_PROJECTS_BROWSE_TITLE;
/// Description key of `projects.browse`.
pub const PROJECTS_BROWSE_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_BROWSE_DESCRIPTION;
/// Id of the command that stops a running `projects.browse` (the dialog was closed).
pub const PROJECTS_BROWSE_CANCEL: &str = "projects.browse_cancel";
/// Title key of `projects.browse_cancel`.
pub const PROJECTS_BROWSE_CANCEL_TITLE: &str = i18n::COMMAND_PROJECTS_BROWSE_CANCEL_TITLE;
/// Description key of `projects.browse_cancel`.
pub const PROJECTS_BROWSE_CANCEL_DESCRIPTION: &str =
    i18n::COMMAND_PROJECTS_BROWSE_CANCEL_DESCRIPTION;
/// The longest request id of `projects.browse` that is kept to be cancelled later, in characters.
pub const BROWSE_REQUEST_MAX_CHARS: usize = 64;
/// The most browses that can be cancelled at the same time; a request over it runs, but cannot be
/// stopped from outside.
pub const BROWSE_MAX_RUNNING: usize = 64;
/// Id of the command that takes the project file of a repository over (ADR 0255).
pub const PROJECTS_ADOPT_REPO_FILE: &str = "projects.adopt_repo_file";
/// Title key of `projects.adopt_repo_file`.
pub const PROJECTS_ADOPT_REPO_FILE_TITLE: &str = i18n::COMMAND_PROJECTS_ADOPT_REPO_FILE_TITLE;
/// Description key of `projects.adopt_repo_file`.
pub const PROJECTS_ADOPT_REPO_FILE_DESCRIPTION: &str =
    i18n::COMMAND_PROJECTS_ADOPT_REPO_FILE_DESCRIPTION;
/// Id of the command that gives a Git project another login.
pub const PROJECTS_SET_CREDENTIAL: &str = "projects.set_credential";
/// Title key of `projects.set_credential`.
pub const PROJECTS_SET_CREDENTIAL_TITLE: &str = i18n::COMMAND_PROJECTS_SET_CREDENTIAL_TITLE;
/// Description key of `projects.set_credential`.
pub const PROJECTS_SET_CREDENTIAL_DESCRIPTION: &str =
    i18n::COMMAND_PROJECTS_SET_CREDENTIAL_DESCRIPTION;
/// Id of the command that lists the main projects with their sub projects.
pub const PROJECTS_GROUPS: &str = "projects.groups";
/// Title key of `projects.groups`.
pub const PROJECTS_GROUPS_TITLE: &str = i18n::COMMAND_PROJECTS_GROUPS_TITLE;
/// Description key of `projects.groups`.
pub const PROJECTS_GROUPS_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_GROUPS_DESCRIPTION;
/// Id of the command that creates a main project with sub projects.
pub const PROJECTS_ADD_GROUP: &str = "projects.add_group";
/// Title key of `projects.add_group`.
pub const PROJECTS_ADD_GROUP_TITLE: &str = i18n::COMMAND_PROJECTS_ADD_GROUP_TITLE;
/// Description key of `projects.add_group`.
pub const PROJECTS_ADD_GROUP_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_ADD_GROUP_DESCRIPTION;
/// Id of the command that adds sub projects to a main project.
pub const PROJECTS_ADD_SUBS: &str = "projects.add_subs";
/// Title key of `projects.add_subs`.
pub const PROJECTS_ADD_SUBS_TITLE: &str = i18n::COMMAND_PROJECTS_ADD_SUBS_TITLE;
/// Description key of `projects.add_subs`.
pub const PROJECTS_ADD_SUBS_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_ADD_SUBS_DESCRIPTION;
/// Reason of a blocked folder that is the taken folder itself.
pub const BLOCK_SAME: &str = "same";
/// Reason of a blocked folder that lies below a taken folder.
pub const BLOCK_INSIDE: &str = "inside";
/// Reason of a blocked folder that holds a taken folder.
pub const BLOCK_CONTAINS: &str = "contains";

/// Most lines of a file that the explanation reads; a longer file is not covered. Fixed limit (ADR 0221): bounds the file that an explanation reads.
pub const EXPLAIN_FILE_MAX_LINES: u32 = 100_000;
/// Id of the command that tells what an AI code review would send (ADR 0257).
pub const SYMBOLS_REVIEW_AI_PREVIEW: &str = "symbols.review_ai_preview";
/// Title key of `symbols.review_ai_preview`.
pub const SYMBOLS_REVIEW_AI_PREVIEW_TITLE: &str = i18n::COMMAND_SYMBOLS_REVIEW_AI_PREVIEW_TITLE;
/// Description key of `symbols.review_ai_preview`.
pub const SYMBOLS_REVIEW_AI_PREVIEW_DESCRIPTION: &str =
    i18n::COMMAND_SYMBOLS_REVIEW_AI_PREVIEW_DESCRIPTION;
/// Id of the command that starts an AI code review (ADR 0257).
pub const SYMBOLS_REVIEW_AI_START: &str = "symbols.review_ai_start";
/// Title key of `symbols.review_ai_start`.
pub const SYMBOLS_REVIEW_AI_START_TITLE: &str = i18n::COMMAND_SYMBOLS_REVIEW_AI_START_TITLE;
/// Description key of `symbols.review_ai_start`.
pub const SYMBOLS_REVIEW_AI_START_DESCRIPTION: &str =
    i18n::COMMAND_SYMBOLS_REVIEW_AI_START_DESCRIPTION;
/// Id of the command that reads the state and the result of an AI code review (ADR 0257).
pub const SYMBOLS_REVIEW_AI_GET: &str = "symbols.review_ai_get";
/// Title key of `symbols.review_ai_get`.
pub const SYMBOLS_REVIEW_AI_GET_TITLE: &str = i18n::COMMAND_SYMBOLS_REVIEW_AI_GET_TITLE;
/// Description key of `symbols.review_ai_get`.
pub const SYMBOLS_REVIEW_AI_GET_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_REVIEW_AI_GET_DESCRIPTION;
/// Id of the command that stops an AI code review (ADR 0257).
pub const SYMBOLS_REVIEW_AI_CANCEL: &str = "symbols.review_ai_cancel";
/// Title key of `symbols.review_ai_cancel`.
pub const SYMBOLS_REVIEW_AI_CANCEL_TITLE: &str = i18n::COMMAND_SYMBOLS_REVIEW_AI_CANCEL_TITLE;
/// Description key of `symbols.review_ai_cancel`.
pub const SYMBOLS_REVIEW_AI_CANCEL_DESCRIPTION: &str =
    i18n::COMMAND_SYMBOLS_REVIEW_AI_CANCEL_DESCRIPTION;
/// Name of the log event that tells a text was sent to an AI provider for a review (ADR 0257).
pub const LOG_AI_REVIEW_SENT: &str = "ai_review_sent";
/// Most results of reviews that the memory of the program holds (ADR 0257 point 7). Fixed limit
/// (ADR 0221): bounds what is held in memory.
pub const REVIEW_STORE_MAX: usize = 20;
/// Most previews of reviews whose digest can still be used to start one. Fixed limit (ADR 0221):
/// bounds what is held in memory.
pub const REVIEW_TICKETS_MAX: usize = 64;
/// Most members of a module or namespace that are visited to find its files. Fixed limit (ADR
/// 0221): bounds the work of the preview.
pub const REVIEW_UNIT_MAX_MEMBERS: usize = 50_000;
/// Most files of a module or namespace that a review offers. Fixed limit (ADR 0221): bounds the
/// work of the preview.
pub const REVIEW_UNIT_MAX_FILES: usize = 2_000;
/// Most bytes of one file that a review reads; a larger file is left out. Fixed limit (ADR 0221):
/// bounds the file that is read whole.
pub const REVIEW_FILE_MAX_BYTES: u64 = 4_194_304;
/// How long the worker of a review waits for the answer at a time before it looks whether the
/// review was stopped, in milliseconds. Fixed limit (ADR 0221): the pace of the check for a stop.
pub const REVIEW_POLL_MS: u64 = 200;
/// What stands between two files in the text of a review: an empty line.
pub const REVIEW_FILE_GAP: &str = "\n\n";
/// Joins the number and the path of a file in the choice that the digest covers.
pub const REVIEW_FILE_KEY_JOIN: &str = "=";
/// The word of the answer that says the text holds nothing the masking of the log would change.
pub const KEY_CHECK_CLEAN: &str = "clean";
/// The word of a review that runs.
pub const REVIEW_STATE_RUNNING: &str = "running";
/// The word of a review that is done.
pub const REVIEW_STATE_DONE: &str = "done";
/// The word of a review that failed.
pub const REVIEW_STATE_FAILED: &str = "failed";
/// The word of a review that was stopped.
pub const REVIEW_STATE_CANCELLED: &str = "cancelled";
/// The word of a file that a review sends by default.
pub const FILE_STATUS_INCLUDED: &str = "included";
/// The word of a file that looks generated and is not sent unless it is ticked.
pub const FILE_STATUS_GENERATED: &str = "generated";
/// The word of a file that is never sent.
pub const FILE_STATUS_LEFT_OUT: &str = "left_out";
/// The reason of a file that is left out for its name.
pub const REASON_NAME: &str = "name";
/// The reason of a file that is left out for its content.
pub const REASON_CONTENT: &str = "content";
/// The reason of a file that is left out because it cannot be read.
pub const REASON_UNREADABLE: &str = "unreadable";
/// The word the answer names the provider Anthropic by.
pub const PROVIDER_ANTHROPIC: &str = "anthropic";
/// The word the answer names a local model by.
pub const PROVIDER_LOCAL: &str = "local";
/// The word the answer names a missing provider by.
pub const PROVIDER_NONE: &str = "none";
/// Most requests to the AI provider that run at the same time; a further one is refused (ADR 0199). Default, tunable (ADR 0221): how many requests to the provider run at once.
pub const EXPLAIN_AI_MAX_PARALLEL: usize = 2;
/// Most bytes of the text so far of a request that runs that are handed to the screen (ADR 0200). Fixed limit (ADR 0221): bounds what is handed to the screen.
pub const EXPLAIN_AI_PARTIAL_MAX_BYTES: usize = 262_144;
/// What stands between the names of the languages of the files of a unit.
pub const LANGUAGE_JOIN: &str = ", ";

/// The most children the build of an overview walks before it cuts (a module can have a hundred thousand).
/// Fixed limit (ADR 0259 point 3): protects the time of a preview.
pub const OVERVIEW_MAX_WALKED: usize = 5_000;
/// Most characters the first documentation line of a child may have in an overview (ADR 0259 point 2).
/// Fixed limit: protects the size of the text that is sent.
pub const OVERVIEW_DOC_MAX_CHARS: usize = 200;
/// Most characters the signature of a child may have in an overview.
/// Fixed limit: protects the size of the text that is sent.
pub const OVERVIEW_SIGNATURE_MAX_CHARS: usize = 200;
/// Starts the line of a child in an overview.
pub const OVERVIEW_LINE_MARK: &str = "- ";
/// Between the kind and the rest of the line of a child.
pub const OVERVIEW_SPACE: char = ' ';
/// Between the signature and the documentation line of a child.
pub const OVERVIEW_DOC_SEPARATOR: &str = ": ";
/// What replaces a line break or a control character inside a name, a signature or a doc line.
pub const OVERVIEW_BLANK: char = ' ';
/// The characters that mark a string, a character or a template in a signature; a signature that
/// holds one is not sent (ADR 0259 point 2: no values).
pub const OVERVIEW_QUOTES: [char; 3] = ['"', '\'', '`'];
/// Starts a value (an initial value or a default value).
pub const OVERVIEW_ASSIGN: char = '=';
/// Characters that make an `=` something else than an assignment when they stand next to it.
pub const OVERVIEW_NOT_ASSIGN: [char; 5] = ['=', '>', '<', '!', ':'];
/// Opens the body or the initializer of a declaration; the signature ends before it.
pub const OVERVIEW_BODY_OPEN: char = '{';
/// Opens a parameter list or a group of an attribute.
pub const OVERVIEW_OPEN: [char; 4] = ['(', '[', '<', '{'];
/// Closes a parameter list or a group of an attribute.
pub const OVERVIEW_CLOSE: [char; 4] = [')', ']', '>', '}'];
/// A lambda in a signature can hold a comma that is not a list separator; the signature is dropped.
pub const OVERVIEW_LAMBDA: &str = "lambda";
/// The angle brackets; inside a default value they may be comparisons.
pub const OVERVIEW_ANGLES: [char; 2] = ['<', '>'];
/// The angle bracket that closes a group; after `=` or `-` it is an arrow, not a bracket.
pub const OVERVIEW_ANGLE_CLOSE: char = '>';
/// The characters that make a following `>` an arrow (`=>`, `->`).
pub const OVERVIEW_ARROW_START: [char; 2] = ['=', '-'];
/// Closes the list a default value stands in (an angle bracket may be a comparison, so it does not).
pub const OVERVIEW_LIST_CLOSE: [char; 3] = [')', ']', '}'];
/// Separates two parameters.
pub const OVERVIEW_COMMA: char = ',';
/// Starts an attribute or an annotation at the front of a signature.
pub const OVERVIEW_ATTRIBUTE_MARKS: [char; 2] = ['[', '@'];
/// What a doc line may start with: the marks of a comment, taken away.
pub const OVERVIEW_DOC_MARKS: [&str; 8] = ["///", "//!", "//", "/**", "/*", "\"\"\"", "*", "#"];
/// Closing mark of a block comment, removed from the end of a doc line.
pub const OVERVIEW_DOC_END: &str = "*/";
/// What the first line of an overview says before the children: the qualified name and a colon.
pub const OVERVIEW_HEAD_END: &str = ":";

/// The word the answer names the AI view by.
pub const MODE_AI: &str = "ai";
/// The form of the text that is sent: the whole text of the symbol (ADR 0228).
pub const FORM_WHOLE: &str = "whole";
/// The form of the text that is sent: the outline of a long type (ADR 0228).
pub const FORM_OUTLINE: &str = "outline";
/// The form of the text that is sent: the overview of the children of a module (ADR 0259).
pub const FORM_OVERVIEW: &str = "overview";

/// The colon of a keyword parameter or of a type annotation.
pub const OVERVIEW_VALUE_COLON: char = ':';
/// The signs that start a negative number.
pub const OVERVIEW_SIGNS: [char; 2] = ['-', '+'];

/// Id of the command that makes a pairing code for an editor (ADR 0261).
pub const EDITORS_PAIRING_START: &str = "editors.pairing_start";
/// Title key of `editors.pairing_start`.
pub const EDITORS_PAIRING_START_TITLE: &str = i18n::COMMAND_EDITORS_PAIRING_START_TITLE;
/// Description key of `editors.pairing_start`.
pub const EDITORS_PAIRING_START_DESCRIPTION: &str = i18n::COMMAND_EDITORS_PAIRING_START_DESCRIPTION;
/// Id of the command that lists the paired editors (ADR 0261).
pub const EDITORS_LIST: &str = "editors.list";
/// Title key of `editors.list`.
pub const EDITORS_LIST_TITLE: &str = i18n::COMMAND_EDITORS_LIST_TITLE;
/// Description key of `editors.list`.
pub const EDITORS_LIST_DESCRIPTION: &str = i18n::COMMAND_EDITORS_LIST_DESCRIPTION;
/// Id of the command that takes the key of an editor back (ADR 0261).
pub const EDITORS_REVOKE: &str = "editors.revoke";
/// Title key of `editors.revoke`.
pub const EDITORS_REVOKE_TITLE: &str = i18n::COMMAND_EDITORS_REVOKE_TITLE;
/// Description key of `editors.revoke`.
pub const EDITORS_REVOKE_DESCRIPTION: &str = i18n::COMMAND_EDITORS_REVOKE_DESCRIPTION;
/// The version of the answer of `editors.list` and `editors.pairing_start`.
pub const EDITORS_SCHEMA: u32 = 1;

/// Id of the command that lists the projects for an editor (ADR 0261).
pub const EDITOR_PROJECTS: &str = "editor.projects";
/// Title key of `editor.projects`.
pub const EDITOR_PROJECTS_TITLE: &str = i18n::COMMAND_EDITORS_PROJECTS_TITLE;
/// Description key of `editor.projects`.
pub const EDITOR_PROJECTS_DESCRIPTION: &str = i18n::COMMAND_EDITORS_PROJECTS_DESCRIPTION;
/// Id of the command that gives the symbols of one file to an editor (ADR 0261).
pub const EDITOR_FILE_OVERVIEW: &str = "editor.file_overview";
/// Title key of `editor.file_overview`.
pub const EDITOR_FILE_OVERVIEW_TITLE: &str = i18n::COMMAND_EDITORS_FILE_OVERVIEW_TITLE;
/// Description key of `editor.file_overview`.
pub const EDITOR_FILE_OVERVIEW_DESCRIPTION: &str = i18n::COMMAND_EDITORS_FILE_OVERVIEW_DESCRIPTION;
/// Id of the command that gives the symbol at a place of a file to an editor (ADR 0261).
pub const EDITOR_SYMBOL_AT: &str = "editor.symbol_at";
/// Title key of `editor.symbol_at`.
pub const EDITOR_SYMBOL_AT_TITLE: &str = i18n::COMMAND_EDITORS_SYMBOL_AT_TITLE;
/// Description key of `editor.symbol_at`.
pub const EDITOR_SYMBOL_AT_DESCRIPTION: &str = i18n::COMMAND_EDITORS_SYMBOL_AT_DESCRIPTION;
/// Id of the command that gives the findings of one file to an editor (ADR 0261).
pub const EDITOR_FILE_FINDINGS: &str = "editor.file_findings";
/// Title key of `editor.file_findings`.
pub const EDITOR_FILE_FINDINGS_TITLE: &str = i18n::COMMAND_EDITORS_FILE_FINDINGS_TITLE;
/// Description key of `editor.file_findings`.
pub const EDITOR_FILE_FINDINGS_DESCRIPTION: &str = i18n::COMMAND_EDITORS_FILE_FINDINGS_DESCRIPTION;
/// The version of the answers of the four read commands of the editor.
pub const EDITOR_QUERY_SCHEMA: u32 = 1;
/// The longest path of an editor call, in characters.
pub const EDITOR_PATH_MAX_CHARS: usize = 1024;
/// The part of a path that stays where it is.
pub const EDITOR_PATH_HERE: &str = ".";
/// The part of a path that goes up.
pub const EDITOR_PATH_UP: &str = "..";
/// The character that is no separator of a path (Windows) and the one of a drive.
pub const EDITOR_PATH_FOREIGN: [char; 2] = ['\\', ':'];
/// How many symbols of one file get the numbers that cost a walk of their own (the layers that
/// use the symbol and the tests that reach it); the others show `null` there.
pub const EDITOR_LENS_DEEP_MAX: usize = 200;
/// How a project is named on the wire.
pub const SOURCE_KIND_FOLDER: &str = "folder";
/// How a Git project is named on the wire.
pub const SOURCE_KIND_GIT: &str = "git";
/// The severity of a violation of an architecture rule that the held state does not know.
pub const RULE_SEVERITY_NEW: &str = "error";
/// The severity of a violation of an architecture rule that the held state knows.
pub const RULE_SEVERITY_KNOWN: &str = "info";
/// The member of a finding of the check that tells the code of the rule.
pub const FINDING_END_LINE: &str = "end_line";
/// The member of a finding of the check that holds its description.
pub const FINDING_DESCRIPTION: &str = "description";
/// The member of a finding of the check that lists the lines of its single places.
pub const FINDING_SITE_LINES: &str = "site_lines";
/// `source` of a finding of the code rules.
pub const SOURCE_CONVENTION: &str = "convention";
/// `source` of a violation of an architecture rule.
pub const SOURCE_RULE: &str = "rule";
/// `state` of a finding the baseline does not hold.
pub const STATE_NEW: &str = "new";
/// `state` of a finding the baseline holds.
pub const STATE_KNOWN: &str = "known";
/// The separator of the parts of the path of an editor call.
pub const EDITOR_PATH_SEPARATOR: char = '/';

/// Id of the command that lists the places `RES-301` counts.
pub const SCANS_AMBIGUOUS_PLACES: &str = "scans.ambiguous_places";
/// Title key of `scans.ambiguous_places`.
pub const SCANS_AMBIGUOUS_PLACES_TITLE: &str = i18n::COMMAND_SCANS_AMBIGUOUS_PLACES_TITLE;
/// Description key of `scans.ambiguous_places`.
pub const SCANS_AMBIGUOUS_PLACES_DESCRIPTION: &str =
    i18n::COMMAND_SCANS_AMBIGUOUS_PLACES_DESCRIPTION;
/// How many places `scans.ambiguous_places` lists at most; it counts the others.
pub const AMBIGUOUS_PLACES_SHOWN: usize = 500;

/// Id of the command that shows what a project inherits from its main project (ADR 0269).
pub const INSTRUCTIONS_INHERITED: &str = "instructions.inherited";
/// Title key of `instructions.inherited`.
pub const INSTRUCTIONS_INHERITED_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_INHERITED_TITLE;
/// Description key of `instructions.inherited`.
pub const INSTRUCTIONS_INHERITED_DESCRIPTION: &str =
    i18n::COMMAND_INSTRUCTIONS_INHERITED_DESCRIPTION;
/// The version of the answer of `instructions.inherited`.
pub const INSTRUCTIONS_INHERITED_SCHEMA: u32 = 1;
/// Id of the command `instructions.decided`.
pub const INSTRUCTIONS_DECIDED: &str = "instructions.decided";
/// Title key of `instructions.decided`.
pub const INSTRUCTIONS_DECIDED_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_DECIDED_TITLE;
/// Description key of `instructions.decided`.
pub const INSTRUCTIONS_DECIDED_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_DECIDED_DESCRIPTION;
/// The version of the answer of `instructions.decided`.
pub const INSTRUCTIONS_DECIDED_SCHEMA: u32 = 1;
/// Id of the command `instructions.waiting`.
pub const INSTRUCTIONS_WAITING: &str = "instructions.waiting";
/// Title key of `instructions.waiting`.
pub const INSTRUCTIONS_WAITING_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_WAITING_TITLE;
/// Description key of `instructions.waiting`.
pub const INSTRUCTIONS_WAITING_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_WAITING_DESCRIPTION;
/// The version of the answer of `instructions.waiting`.
pub const INSTRUCTIONS_WAITING_SCHEMA: u32 = 1;
/// Id of the command that deletes chosen snapshots of a project (ADR 0272).
pub const SNAPSHOTS_DELETE: &str = "snapshots.delete";
/// Title key of `snapshots.delete`.
pub const SNAPSHOTS_DELETE_TITLE: &str = i18n::COMMAND_SNAPSHOTS_DELETE_TITLE;
/// Description key of `snapshots.delete`.
pub const SNAPSHOTS_DELETE_DESCRIPTION: &str = i18n::COMMAND_SNAPSHOTS_DELETE_DESCRIPTION;
/// Id of the command `releases.list` (ADR 0290).
pub const RELEASES_LIST: &str = "releases.list";
/// Title key of `releases.list`.
pub const RELEASES_LIST_TITLE: &str = i18n::COMMAND_RELEASES_LIST_TITLE;
/// Description key of `releases.list`.
pub const RELEASES_LIST_DESCRIPTION: &str = i18n::COMMAND_RELEASES_LIST_DESCRIPTION;
/// Id of the command `releases.suggest_name` (ADR 0290).
pub const RELEASES_SUGGEST: &str = "releases.suggest_name";
/// Title key of `releases.suggest_name`.
pub const RELEASES_SUGGEST_TITLE: &str = i18n::COMMAND_RELEASES_SUGGEST_TITLE;
/// Description key of `releases.suggest_name`.
pub const RELEASES_SUGGEST_DESCRIPTION: &str = i18n::COMMAND_RELEASES_SUGGEST_DESCRIPTION;
/// Id of the command `releases.name` (ADR 0290).
pub const RELEASES_NAME: &str = "releases.name";
/// Title key of `releases.name`.
pub const RELEASES_NAME_TITLE: &str = i18n::COMMAND_RELEASES_NAME_TITLE;
/// Description key of `releases.name`.
pub const RELEASES_NAME_DESCRIPTION: &str = i18n::COMMAND_RELEASES_NAME_DESCRIPTION;
/// Id of the command `releases.clear` (ADR 0290).
pub const RELEASES_CLEAR: &str = "releases.clear";
/// Title key of `releases.clear`.
pub const RELEASES_CLEAR_TITLE: &str = i18n::COMMAND_RELEASES_CLEAR_TITLE;
/// Description key of `releases.clear`.
pub const RELEASES_CLEAR_DESCRIPTION: &str = i18n::COMMAND_RELEASES_CLEAR_DESCRIPTION;
/// Id of the command `releases.delete` (ADR 0290).
pub const RELEASES_DELETE: &str = "releases.delete";
/// Title key of `releases.delete`.
pub const RELEASES_DELETE_TITLE: &str = i18n::COMMAND_RELEASES_DELETE_TITLE;
/// Description key of `releases.delete`.
pub const RELEASES_DELETE_DESCRIPTION: &str = i18n::COMMAND_RELEASES_DELETE_DESCRIPTION;
/// Rating label of a value within the good range.
pub const RATING_GOOD: &str = "good";
/// Rating label of a value within the medium range.
pub const RATING_MEDIUM: &str = "medium";
/// Rating label of a value beyond the medium range.
pub const RATING_POOR: &str = "poor";

/// Id of the command `autostart.status`.
pub const AUTOSTART_STATUS: &str = "autostart.status";
/// Title key of `autostart.status`.
pub const AUTOSTART_STATUS_TITLE: &str = i18n::COMMAND_AUTOSTART_STATUS_TITLE;
/// Description key of `autostart.status`.
pub const AUTOSTART_STATUS_DESCRIPTION: &str = i18n::COMMAND_AUTOSTART_STATUS_DESCRIPTION;
/// Id of the command `autostart.set`.
pub const AUTOSTART_SET: &str = "autostart.set";
/// Title key of `autostart.set`.
pub const AUTOSTART_SET_TITLE: &str = i18n::COMMAND_AUTOSTART_SET_TITLE;
/// Description key of `autostart.set`.
pub const AUTOSTART_SET_DESCRIPTION: &str = i18n::COMMAND_AUTOSTART_SET_DESCRIPTION;

/// How many band paddings the first box of the side lane (ADR 0280) stands below the top edge.
pub const LANE_TOP_PADS: u32 = 2;
/// The margin of the picture applies on both sides of the side lane.
pub const LANE_MARGIN_SIDES: u32 = 2;
/// The gap between two rows is divided by this to get the space a layer band adds above and below its boxes.
pub const BAND_PAD_DIVISOR: u32 = 2;

/// Id of `review.list`.
pub const REVIEW_LIST: &str = "review.list";
/// Title key of `review.list`.
pub const REVIEW_LIST_TITLE: &str = i18n::COMMAND_REVIEW_LIST_TITLE;
/// Description key of `review.list`.
pub const REVIEW_LIST_DESCRIPTION: &str = i18n::COMMAND_REVIEW_LIST_DESCRIPTION;
/// Id of `review.get`.
pub const REVIEW_GET: &str = "review.get";
/// Title key of `review.get`.
pub const REVIEW_GET_TITLE: &str = i18n::COMMAND_REVIEW_GET_TITLE;
/// Description key of `review.get`.
pub const REVIEW_GET_DESCRIPTION: &str = i18n::COMMAND_REVIEW_GET_DESCRIPTION;
/// Id of `review.levels`.
pub const REVIEW_LEVELS: &str = "review.levels";
/// Title key of `review.levels`.
pub const REVIEW_LEVELS_TITLE: &str = i18n::COMMAND_REVIEW_LEVELS_TITLE;
/// Description key of `review.levels`.
pub const REVIEW_LEVELS_DESCRIPTION: &str = i18n::COMMAND_REVIEW_LEVELS_DESCRIPTION;
/// Id of `review.code_diff`.
pub const REVIEW_CODE_DIFF: &str = "review.code_diff";
/// Title key of `review.code_diff`.
pub const REVIEW_CODE_DIFF_TITLE: &str = i18n::COMMAND_REVIEW_CODE_DIFF_TITLE;
/// Description key of `review.code_diff`.
pub const REVIEW_CODE_DIFF_DESCRIPTION: &str = i18n::COMMAND_REVIEW_CODE_DIFF_DESCRIPTION;
/// Why the code of an item cannot be shown: the project is a folder.
pub const CODE_REASON_NOT_GIT: &str = "not_git";
/// Why the code of an item cannot be shown: a scan has no commit.
pub const CODE_REASON_NO_COMMIT: &str = "no_commit";
/// Why the code of an item cannot be shown: the clone or the file is not there.
pub const CODE_REASON_NO_CODE: &str = "no_code";
/// A row of the code difference: the line is the same on both sides.
pub const CODE_ROW_EQUAL: &str = "equal";
/// A row of the code difference: only the old side has the line.
pub const CODE_ROW_REMOVED: &str = "removed";
/// A row of the code difference: only the new side has the line.
pub const CODE_ROW_ADDED: &str = "added";
/// A row of the code difference: both sides have a line and they differ.
pub const CODE_ROW_CHANGED: &str = "changed";
/// Id of `review.change_scope`.
pub const REVIEW_CHANGE_SCOPE: &str = "review.change_scope";
/// Title key of `review.change_scope`.
pub const REVIEW_CHANGE_SCOPE_TITLE: &str = i18n::COMMAND_REVIEW_CHANGE_SCOPE_TITLE;
/// Description key of `review.change_scope`.
pub const REVIEW_CHANGE_SCOPE_DESCRIPTION: &str = i18n::COMMAND_REVIEW_CHANGE_SCOPE_DESCRIPTION;
/// Id of `review.create`.
pub const REVIEW_CREATE: &str = "review.create";
/// Title key of `review.create`.
pub const REVIEW_CREATE_TITLE: &str = i18n::COMMAND_REVIEW_CREATE_TITLE;
/// Description key of `review.create`.
pub const REVIEW_CREATE_DESCRIPTION: &str = i18n::COMMAND_REVIEW_CREATE_DESCRIPTION;
/// Id of `review.set_state`.
pub const REVIEW_SET_STATE: &str = "review.set_state";
/// Title key of `review.set_state`.
pub const REVIEW_SET_STATE_TITLE: &str = i18n::COMMAND_REVIEW_SET_STATE_TITLE;
/// Description key of `review.set_state`.
pub const REVIEW_SET_STATE_DESCRIPTION: &str = i18n::COMMAND_REVIEW_SET_STATE_DESCRIPTION;
/// Id of `review.delete`.
pub const REVIEW_DELETE: &str = "review.delete";
/// Title key of `review.delete`.
pub const REVIEW_DELETE_TITLE: &str = i18n::COMMAND_REVIEW_DELETE_TITLE;
/// Description key of `review.delete`.
pub const REVIEW_DELETE_DESCRIPTION: &str = i18n::COMMAND_REVIEW_DELETE_DESCRIPTION;
/// The word of an item that is a symbol.
pub const REVIEW_ITEM_SYMBOL: &str = "symbol";
/// The word of an item that is a file.
pub const REVIEW_ITEM_FILE: &str = "file";

/// Id of the command `mcp_tools.app_get` (ADR 0295).
pub const MCP_TOOLS_APP_GET: &str = "mcp_tools.app_get";
/// Title key of `mcp_tools.app_get`.
pub const MCP_TOOLS_APP_GET_TITLE: &str = i18n::COMMAND_MCP_TOOLS_APP_GET_TITLE;
/// Description key of `mcp_tools.app_get`.
pub const MCP_TOOLS_APP_GET_DESCRIPTION: &str = i18n::COMMAND_MCP_TOOLS_APP_GET_DESCRIPTION;
/// Id of the command `mcp_tools.app_set` (ADR 0295).
pub const MCP_TOOLS_APP_SET: &str = "mcp_tools.app_set";
/// Title key of `mcp_tools.app_set`.
pub const MCP_TOOLS_APP_SET_TITLE: &str = i18n::COMMAND_MCP_TOOLS_APP_SET_TITLE;
/// Description key of `mcp_tools.app_set`.
pub const MCP_TOOLS_APP_SET_DESCRIPTION: &str = i18n::COMMAND_MCP_TOOLS_APP_SET_DESCRIPTION;
/// Id of the command `mcp_tools.project_get` (ADR 0295).
pub const MCP_TOOLS_PROJECT_GET: &str = "mcp_tools.project_get";
/// Title key of `mcp_tools.project_get`.
pub const MCP_TOOLS_PROJECT_GET_TITLE: &str = i18n::COMMAND_MCP_TOOLS_PROJECT_GET_TITLE;
/// Description key of `mcp_tools.project_get`.
pub const MCP_TOOLS_PROJECT_GET_DESCRIPTION: &str = i18n::COMMAND_MCP_TOOLS_PROJECT_GET_DESCRIPTION;
/// Id of the command `mcp_tools.project_set` (ADR 0295).
pub const MCP_TOOLS_PROJECT_SET: &str = "mcp_tools.project_set";
/// Title key of `mcp_tools.project_set`.
pub const MCP_TOOLS_PROJECT_SET_TITLE: &str = i18n::COMMAND_MCP_TOOLS_PROJECT_SET_TITLE;
/// Description key of `mcp_tools.project_set`.
pub const MCP_TOOLS_PROJECT_SET_DESCRIPTION: &str = i18n::COMMAND_MCP_TOOLS_PROJECT_SET_DESCRIPTION;
/// Id of the command `mcp_tools.project_reset` (ADR 0295).
pub const MCP_TOOLS_PROJECT_RESET: &str = "mcp_tools.project_reset";
/// Title key of `mcp_tools.project_reset`.
pub const MCP_TOOLS_PROJECT_RESET_TITLE: &str = i18n::COMMAND_MCP_TOOLS_PROJECT_RESET_TITLE;
/// Description key of `mcp_tools.project_reset`.
pub const MCP_TOOLS_PROJECT_RESET_DESCRIPTION: &str =
    i18n::COMMAND_MCP_TOOLS_PROJECT_RESET_DESCRIPTION;
/// Version of the answers of the commands of the switches of the MCP tools.
pub const MCP_TOOLS_SCHEMA: u32 = 1;

/// Id of the command that maps a stack trace onto the symbols of a snapshot (ADR 0311).
pub const SYMBOLS_TRACE: &str = "symbols.trace";
/// Title key of `symbols.trace`.
pub const SYMBOLS_TRACE_TITLE: &str = i18n::COMMAND_SYMBOLS_TRACE_TITLE;
/// Description key of `symbols.trace`.
pub const SYMBOLS_TRACE_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_TRACE_DESCRIPTION;
/// The language label of a .NET trace in the input of `symbols.trace`.
pub const TRACE_LANGUAGE_CSHARP: &str = "csharp";
/// The language label of a Java trace in the input of `symbols.trace`.
pub const TRACE_LANGUAGE_JAVA: &str = "java";
/// The name the debug form of the input of `symbols.trace` prints (it prints no text).
pub const TRACE_INPUT_NAME: &str = "TraceInput";
/// The field name of the project in that debug form.
pub const TRACE_FIELD_PROJECT: &str = "project";
/// The field name of the snapshot in that debug form.
pub const TRACE_FIELD_SNAPSHOT: &str = "snapshot";

/// Id of the command that lists the works of a project (ADR 0315).
pub const WORK_LIST: &str = "work.list";
/// Title key of `work.list`.
pub const WORK_LIST_TITLE: &str = i18n::COMMAND_WORK_LIST_TITLE;
/// Description key of `work.list`.
pub const WORK_LIST_DESCRIPTION: &str = i18n::COMMAND_WORK_LIST_DESCRIPTION;
/// Id of the command that resumes asking for the works of a project (ADR 0315).
pub const WORK_RESUME: &str = "work.resume";
/// The command `work.drop`.
pub const WORK_DROP: &str = "work.drop";
/// Title key of `work.drop`.
pub const WORK_DROP_TITLE: &str = i18n::COMMAND_WORK_DROP_TITLE;
/// Description key of `work.drop`.
pub const WORK_DROP_DESCRIPTION: &str = i18n::COMMAND_WORK_DROP_DESCRIPTION;
/// The command `work.changes`.
pub const WORK_CHANGES: &str = "work.changes";
/// Title key of `work.changes`.
pub const WORK_CHANGES_TITLE: &str = i18n::COMMAND_WORK_CHANGES_TITLE;
/// Description key of `work.changes`.
pub const WORK_CHANGES_DESCRIPTION: &str = i18n::COMMAND_WORK_CHANGES_DESCRIPTION;
/// The command `work.states`.
pub const WORK_STATES: &str = "work.states";
/// Title key of `work.states`.
pub const WORK_STATES_TITLE: &str = i18n::COMMAND_WORK_STATES_TITLE;
/// Description key of `work.states`.
pub const WORK_STATES_DESCRIPTION: &str = i18n::COMMAND_WORK_STATES_DESCRIPTION;
/// The command `work.task`.
pub const WORK_TASK: &str = "work.task";
/// Title key of `work.task`.
pub const WORK_TASK_TITLE: &str = i18n::COMMAND_WORK_TASK_TITLE;
/// Description key of `work.task`.
pub const WORK_TASK_DESCRIPTION: &str = i18n::COMMAND_WORK_TASK_DESCRIPTION;
/// The task file of the work was read.
pub const TASK_FILE_READ: &str = "read";
/// The branch has no task file.
pub const TASK_FILE_MISSING: &str = "missing";
/// The task file is larger than `work.task_file_bytes` and was not read.
pub const TASK_FILE_TOO_LARGE: &str = "too_large";
/// The task file cannot be read: the work is no branch of a Git project, or its state or its
/// clone is not there.
pub const TASK_FILE_UNAVAILABLE: &str = "unavailable";
/// The task of the work was set by a person or an agent, so its file was not read.
pub const TASK_FILE_SKIPPED: &str = "skipped";
/// `Debug` name of the answer of `work.task`.
pub const WORK_TASK_OUT_DEBUG_NAME: &str = "WorkTaskOut";
/// `Debug` field: where the task came from.
pub const WORK_TASK_OUT_DEBUG_SOURCE: &str = "source";
/// `Debug` field: what reading the file gave.
pub const WORK_TASK_OUT_DEBUG_FILE: &str = "file";
/// The command `work.seen`.
pub const WORK_SEEN: &str = "work.seen";
/// Title key of `work.seen`.
pub const WORK_SEEN_TITLE: &str = i18n::COMMAND_WORK_SEEN_TITLE;
/// Description key of `work.seen`.
pub const WORK_SEEN_DESCRIPTION: &str = i18n::COMMAND_WORK_SEEN_DESCRIPTION;
/// The command `work.since`.
pub const WORK_SINCE: &str = "work.since";
/// Title key of `work.since`.
pub const WORK_SINCE_TITLE: &str = i18n::COMMAND_WORK_SINCE_TITLE;
/// Description key of `work.since`.
pub const WORK_SINCE_DESCRIPTION: &str = i18n::COMMAND_WORK_SINCE_DESCRIPTION;
/// The person never marked a state of the work as seen.
pub const SINCE_NOT_MARKED: &str = "not_marked";
/// No state came after the one the person marked.
pub const SINCE_NOTHING_NEW: &str = "nothing_new";
/// The state the person marked was removed by the retention.
pub const SINCE_GONE: &str = "gone";
/// There are changes after the marked state.
pub const SINCE_CHANGES: &str = "changes";
/// The command `work.follow_get`.
pub const WORK_FOLLOW_GET: &str = "work.follow_get";
/// Title key of `work.follow_get`.
pub const WORK_FOLLOW_GET_TITLE: &str = i18n::COMMAND_WORK_FOLLOW_GET_TITLE;
/// Description key of `work.follow_get`.
pub const WORK_FOLLOW_GET_DESCRIPTION: &str = i18n::COMMAND_WORK_FOLLOW_GET_DESCRIPTION;
/// The command `work.follow_set`.
pub const WORK_FOLLOW_SET: &str = "work.follow_set";
/// Title key of `work.follow_set`.
pub const WORK_FOLLOW_SET_TITLE: &str = i18n::COMMAND_WORK_FOLLOW_SET_TITLE;
/// Description key of `work.follow_set`.
pub const WORK_FOLLOW_SET_DESCRIPTION: &str = i18n::COMMAND_WORK_FOLLOW_SET_DESCRIPTION;
/// Title key of `work.resume`.
pub const WORK_RESUME_TITLE: &str = i18n::COMMAND_WORK_RESUME_TITLE;
/// Description key of `work.resume`.
pub const WORK_RESUME_DESCRIPTION: &str = i18n::COMMAND_WORK_RESUME_DESCRIPTION;
/// Id of `review.object`.
pub const REVIEW_OBJECT: &str = "review.object";
/// Title key of `review.object`.
pub const REVIEW_OBJECT_TITLE: &str = i18n::COMMAND_REVIEW_OBJECT_TITLE;
/// Description key of `review.object`.
pub const REVIEW_OBJECT_DESCRIPTION: &str = i18n::COMMAND_REVIEW_OBJECT_DESCRIPTION;
/// Id of `review.withdraw`.
pub const REVIEW_WITHDRAW: &str = "review.withdraw";
/// Title key of `review.withdraw`.
pub const REVIEW_WITHDRAW_TITLE: &str = i18n::COMMAND_REVIEW_WITHDRAW_TITLE;
/// Description key of `review.withdraw`.
pub const REVIEW_WITHDRAW_DESCRIPTION: &str = i18n::COMMAND_REVIEW_WITHDRAW_DESCRIPTION;
/// Id of `review.copy`.
pub const REVIEW_COPY: &str = "review.copy";
/// Title key of `review.copy`.
pub const REVIEW_COPY_TITLE: &str = i18n::COMMAND_REVIEW_COPY_TITLE;
/// Description key of `review.copy`.
pub const REVIEW_COPY_DESCRIPTION: &str = i18n::COMMAND_REVIEW_COPY_DESCRIPTION;
/// The name of `CopyAnswer` in its `Debug` output, which shows no text.
pub const REVIEW_COPY_DEBUG: &str = "CopyAnswer";
/// The field of the length in the `Debug` output of `CopyAnswer`.
pub const REVIEW_COPY_DEBUG_LENGTH: &str = "length";
/// The field of the number of objections in the `Debug` output of `CopyAnswer`.
pub const REVIEW_COPY_DEBUG_OBJECTIONS: &str = "objections";
/// Id of `work.review`.
pub const WORK_REVIEW: &str = "work.review";
/// Title key of `work.review`.
pub const WORK_REVIEW_TITLE: &str = i18n::COMMAND_WORK_REVIEW_TITLE;
/// Description key of `work.review`.
pub const WORK_REVIEW_DESCRIPTION: &str = i18n::COMMAND_WORK_REVIEW_DESCRIPTION;
/// Before the name of the work in the name of its review.
pub const WORK_REVIEW_NAME_PREFIX: &str = "work: ";
/// The command `work.plan`.
pub const WORK_PLAN: &str = "work.plan";
/// Title key of `work.plan`.
pub const WORK_PLAN_TITLE: &str = i18n::COMMAND_WORK_PLAN_TITLE;
/// Description key of `work.plan`.
pub const WORK_PLAN_DESCRIPTION: &str = i18n::COMMAND_WORK_PLAN_DESCRIPTION;
/// The command `work.plan_decide`.
pub const WORK_PLAN_DECIDE: &str = "work.plan_decide";
/// Title key of `work.plan_decide`.
pub const WORK_PLAN_DECIDE_TITLE: &str = i18n::COMMAND_WORK_PLAN_DECIDE_TITLE;
/// Description key of `work.plan_decide`.
pub const WORK_PLAN_DECIDE_DESCRIPTION: &str = i18n::COMMAND_WORK_PLAN_DECIDE_DESCRIPTION;
/// `Debug` name of the answer of `work.plan`.
pub const WORK_PLAN_OUT_DEBUG_NAME: &str = "WorkPlanOut";
/// `Debug` field: the version of the plan.
pub const WORK_PLAN_OUT_DEBUG_VERSION: &str = "version";
/// `Debug` field: the state of the plan.
pub const WORK_PLAN_OUT_DEBUG_STATE: &str = "state";
