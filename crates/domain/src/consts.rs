//! Fixed texts of the domain model: wire labels of the enumerations and error messages.

/// Message of `ModelError::Empty`.
pub const MESSAGE_EMPTY: &str = "value must not be empty";
/// Message of `ModelError::InvertedSpan`.
pub const MESSAGE_INVERTED_SPAN: &str = "span ends before it starts";
/// Message of `ModelError::UnknownLabel`.
pub const MESSAGE_UNKNOWN_LABEL: &str = "unknown label";
/// Message of `ModelError::NotFinite`.
pub const MESSAGE_NOT_FINITE: &str = "value must be a finite number";
/// Message of `ModelError::EmptyText`.
pub const MESSAGE_EMPTY_TEXT: &str = "text must not be empty";
/// Message of `ModelError::TooLong`.
pub const MESSAGE_TOO_LONG: &str = "text is longer than the limit";
/// Message of `ModelError::Inconsistent`.
pub const MESSAGE_INCONSISTENT: &str = "fields do not fit the kind of the annotation";

/// Message of `ModelError::ControlCharacter`.
pub const MESSAGE_CONTROL_CHARACTER: &str = "a Git address holds a control character";

/// Separates the parts of a qualified name.
pub const NAME_SEPARATOR: char = '.';
/// Separator of qualified names in language packs that use paths of modules (Rust).
pub const MODULE_NAME_SEPARATOR: &str = "::";

/// Separator of a member from its owner in the qualified names of some languages (`=>`).
pub const MEMBER_ARROW_SEPARATOR: &str = "=>";

/// All separators that qualified names of the language packs use between two segments: the dot,
/// the path of modules (Rust, C++, R, Ruby), the backslash of PHP and the arrow of ABAP.
pub const SEGMENT_SEPARATORS: [&str; 4] =
    [".", MODULE_NAME_SEPARATOR, "\\", MEMBER_ARROW_SEPARATOR];

/// The dot as text, one of the separators of a qualified name.
pub const NAME_SEPARATOR_TEXT: &str = ".";
/// The rank of a change of the visibility among the reasons of a change, in the sort.
pub const REASON_RANK_VISIBILITY: usize = 2;
/// The rank of a change of the content alone among the reasons of a change, in the sort.
pub const REASON_RANK_CONTENT: usize = 3;
/// The rank of a change of the value of a constant among the reasons of a change, in the sort.
pub const REASON_RANK_VALUE: usize = 4;
/// The rank of a moved symbol among the causes of an impact, in the sort.
pub const CAUSE_RANK_MOVED: usize = 5;
/// Label of `ChangeColumn::Change`.
pub const SORT_COLUMN_CHANGE: &str = "change";
/// Label of `ChangeColumn::Symbol`.
pub const SORT_COLUMN_SYMBOL: &str = "symbol";
/// Label of `ChangeColumn::Owner`.
pub const SORT_COLUMN_OWNER: &str = "owner";
/// Label of `ChangeColumn::Code`.
pub const SORT_COLUMN_CODE: &str = "code";
/// Label of `ChangeColumn::Path`.
pub const SORT_COLUMN_PATH: &str = "path";
/// Label of `ChangeColumn::Visibility`.
pub const SORT_COLUMN_VISIBILITY: &str = "visibility";
/// Label of `ChangeColumn::Usages`.
pub const SORT_COLUMN_USAGES: &str = "usages";
/// Label of `ChangeColumn::State`.
pub const SORT_COLUMN_STATE: &str = "state";
/// Label of `MetricColumn::Object`.
pub const METRIC_COLUMN_OBJECT: &str = "object";
/// Label of `MetricColumn::Owner`.
pub const METRIC_COLUMN_OWNER: &str = "owner";
/// Label of `MetricColumn::File`.
pub const METRIC_COLUMN_FILE: &str = "file";
/// Label of `MetricColumn::Metric`.
pub const METRIC_COLUMN_METRIC: &str = "metric";
/// Label of `MetricColumn::Values`.
pub const METRIC_COLUMN_VALUES: &str = "values";
/// Label of `MetricColumn::Change`.
pub const METRIC_COLUMN_CHANGE: &str = "change";

/// Name of the module that holds every symbol outside all namespaces and modules (ADR 0201).
pub const ROOT_MODULE_NAME: &str = "(root)";

/// The folder that a Rust module name keeps and the names inside the module leave out (ADR 0052).
pub const SOURCE_FOLDER_SEGMENT: &str = "src";

/// The file names that stand for their folder in a Rust module name (ADR 0052).
pub const ROOT_FILE_SEGMENTS: [&str; 3] = ["lib", "main", "mod"];

/// The answer of a name lookup that only tells whether a name was found, not which one.
pub const FOUND_NAME: &str = "found";

/// Start of the neutral names that a suggestion gives to layers (ADR 0145): `layer-1`, `layer-2` ...
pub const LAYER_NAME_PREFIX: &str = "layer-";

/// Label of `SymbolKind::Module`.
pub const KIND_MODULE: &str = "module";
/// Label of `SymbolKind::Namespace`.
pub const KIND_NAMESPACE: &str = "namespace";
/// Label of `SymbolKind::Class`.
pub const KIND_CLASS: &str = "class";
/// Label of `SymbolKind::Interface`.
pub const KIND_INTERFACE: &str = "interface";
/// Label of `SymbolKind::Trait`.
pub const KIND_TRAIT: &str = "trait";
/// Label of `SymbolKind::Record`.
pub const KIND_RECORD: &str = "record";
/// Label of `SymbolKind::Struct`.
pub const KIND_STRUCT: &str = "struct";
/// Label of `SymbolKind::Enum`.
pub const KIND_ENUM: &str = "enum";
/// Label of `SymbolKind::Union`.
pub const KIND_UNION: &str = "union";
/// Label of `SymbolKind::Function`.
pub const KIND_FUNCTION: &str = "function";
/// Label of `SymbolKind::Method`.
pub const KIND_METHOD: &str = "method";
/// Label of `SymbolKind::Constructor`.
pub const KIND_CONSTRUCTOR: &str = "constructor";
/// Label of `SymbolKind::Property`.
pub const KIND_PROPERTY: &str = "property";
/// Label of `SymbolKind::Field`.
pub const KIND_FIELD: &str = "field";
/// Label of `SymbolKind::Constant`.
pub const KIND_CONSTANT: &str = "constant";
/// Label of `SymbolKind::Event`.
pub const KIND_EVENT: &str = "event";
/// Label of `SymbolKind::EnumMember`.
pub const KIND_ENUM_MEMBER: &str = "enum_member";
/// Label of `SymbolKind::Parameter`.
pub const KIND_PARAMETER: &str = "parameter";
/// Label of `SymbolKind::TypeAlias`.
pub const KIND_TYPE_ALIAS: &str = "type_alias";
/// Label of `SymbolKind::CssClass`.
pub const KIND_CSS_CLASS: &str = "css_class";

/// Label of `Visibility::Public`.
pub const VISIBILITY_PUBLIC: &str = "public";
/// Label of the cause `added` of a change (#826).
pub const CAUSE_ADDED: &str = "added";
/// Label of the cause `changed` of a change.
pub const CAUSE_CHANGED: &str = "changed";
/// Label of the cause `removed` of a change.
pub const CAUSE_REMOVED: &str = "removed";
/// Label of the cause `moved` of a change.
pub const CAUSE_MOVED: &str = "moved";
/// Label of `Visibility::Protected`.
pub const VISIBILITY_PROTECTED: &str = "protected";
/// Label of `Visibility::Internal`.
pub const VISIBILITY_INTERNAL: &str = "internal";
/// Label of `Visibility::Private`.
pub const VISIBILITY_PRIVATE: &str = "private";

/// Label of `ReferenceKind::Call`.
pub const REFERENCE_CALL: &str = "call";
/// Label of `ReferenceKind::Read`.
pub const REFERENCE_READ: &str = "read";
/// Label of `ReferenceKind::Write`.
pub const REFERENCE_WRITE: &str = "write";
/// Label of `ReferenceKind::TypeUse`.
pub const REFERENCE_TYPE_USE: &str = "type_use";
/// Label of `ReferenceKind::Inherit`.
pub const REFERENCE_INHERIT: &str = "inherit";
/// Label of `ReferenceKind::Implement`.
pub const REFERENCE_IMPLEMENT: &str = "implement";
/// Label of `ReferenceKind::Override`.
pub const REFERENCE_OVERRIDE: &str = "override";
/// Label of `ReferenceKind::Import`.
pub const REFERENCE_IMPORT: &str = "import";
/// Label of `ReferenceKind::Test`.
pub const REFERENCE_TEST: &str = "test";

/// Label of `Confidence::Certain`.
pub const CONFIDENCE_CERTAIN: &str = "certain";
/// Label of `Confidence::Probable`.
pub const CONFIDENCE_PROBABLE: &str = "probable";

/// Label of `MetricKind::Loc`.
pub const METRIC_LOC: &str = "loc";
/// Label of `MetricKind::CyclomaticComplexity`.
pub const METRIC_CC: &str = "cc";
/// Label of `MetricKind::CyclomaticComplexityMax`.
pub const METRIC_CC_MAX: &str = "cc_max";
/// Label of `MetricKind::MaintainabilityIndex`.
pub const METRIC_MI: &str = "mi";
/// Label of `MetricKind::EfferentCoupling`.
pub const METRIC_CE: &str = "ce";
/// Label of `MetricKind::AfferentCoupling`.
pub const METRIC_CA: &str = "ca";
/// Label of `MetricKind::Instability`.
pub const METRIC_INSTABILITY: &str = "instability";

/// Label of `ScanLevel::One`.
pub const LEVEL_ONE: &str = "1";
/// Label of `ScanLevel::Two`.
pub const LEVEL_TWO: &str = "2";

/// Label of `SkipReason::NotPermitted`.
pub const SKIP_NOT_PERMITTED: &str = "not_permitted";
/// Label of `SkipReason::NotConfirmed`.
pub const SKIP_NOT_CONFIRMED: &str = "not_confirmed";
/// Label of `SkipReason::ToolsUnavailable`.
pub const SKIP_TOOLS_UNAVAILABLE: &str = "tools_unavailable";
/// Label of `SkipReason::NoProjectFile`.
pub const SKIP_NO_PROJECT_FILE: &str = "no_project_file";
/// Label of `SkipReason::Stale`.
pub const SKIP_STALE: &str = "stale";
/// Label of `SkipReason::TooLittleMaterial`.
pub const SKIP_TOO_LITTLE_MATERIAL: &str = "too_little_material";
/// Label of `SkipReason::Cancelled`.
pub const SKIP_CANCELLED: &str = "cancelled";
/// Label of `Level2Stage::Running`.
pub const STAGE_LEVEL2_RUNNING: &str = "level2_running";
/// Label of `Level2Stage::Importing`.
pub const STAGE_LEVEL2_IMPORTING: &str = "level2_importing";
/// Label of `OutcomeKind::Checked`.
pub const OUTCOME_CHECKED: &str = "checked";
/// Label of `OutcomeKind::Skipped`.
pub const OUTCOME_SKIPPED: &str = "skipped";
/// Label of `OutcomeKind::Failed`.
pub const OUTCOME_FAILED: &str = "failed";
/// Label of `SkipReason::Busy`.
pub const SKIP_BUSY: &str = "busy";
/// Label of `SkipReason::Paused`.
pub const SKIP_PAUSED: &str = "paused";

/// Label of `AuthorDisplay::Off` (ADR 0263).
pub const AUTHOR_DISPLAY_OFF: &str = "off";
/// Label of `AuthorDisplay::Pseudonym`.
pub const AUTHOR_DISPLAY_PSEUDONYM: &str = "pseudonym";
/// Label of `AuthorDisplay::Initials`.
pub const AUTHOR_DISPLAY_INITIALS: &str = "initials";
/// Label of `AuthorDisplay::Name`.
pub const AUTHOR_DISPLAY_NAME: &str = "name";
/// The standard depth of the Git history in months (Anton, 2026-12-20).
pub const GIT_DEPTH_STANDARD_MONTHS: u32 = 12;
/// The largest depth that can be chosen in months; "everything" is chosen on its own.
pub const GIT_DEPTH_MAX_MONTHS: u32 = 600;
/// The name of a blame author in its `Debug` text, which shows no person (ADR 0263).
pub const GIT_BLAME_AUTHOR_DEBUG_NAME: &str = "GitBlameAuthor";
/// The name of a read blame in its `Debug` text.
pub const GIT_BLAME_DEBUG_NAME: &str = "GitBlameRead";
/// The field of the number of hunks in that text.
pub const GIT_BLAME_DEBUG_HUNKS: &str = "hunks";
/// The name of a read knowledge distribution in its `Debug` text, which shows no person.
pub const GIT_KNOWLEDGE_DEBUG_NAME: &str = "KnowledgeRead";
/// The field of the number of modules in that text.
pub const GIT_KNOWLEDGE_DEBUG_MODULES: &str = "modules";
/// A module with fewer lines names no person (ADR 0263, package 5).
pub const KNOWLEDGE_LINES_MIN: u32 = 200;
/// The share of the lines in percent that the persons of the bus factor must exceed together.
pub const KNOWLEDGE_BUS_PERCENT: u64 = 50;
/// The factor that turns a share into percent.
pub const KNOWLEDGE_PERCENT: u64 = 100;
/// The name of a read commit in its `Debug` text, which shows no person (ADR 0263).
pub const GIT_COMMIT_DEBUG_NAME: &str = "GitCommitRead";
/// The field of the commit hash in that text.
pub const GIT_COMMIT_DEBUG_HASH: &str = "hash";
/// The field of the commit time in that text.
pub const GIT_COMMIT_DEBUG_TIME: &str = "committed";

/// Label of `ScanOrigin::Terminal`.
pub const ORIGIN_TERMINAL: &str = "terminal";
/// Label of `ScanOrigin::Browser`.
pub const ORIGIN_BROWSER: &str = "browser";
/// Label of `ScanOrigin::Watch`.
pub const ORIGIN_WATCH: &str = "watch";
/// Label of `ScanOrigin::Mcp`.
pub const ORIGIN_MCP: &str = "mcp";

/// Label of `ScanMode::Full`.
pub const SCAN_FULL: &str = "full";
/// Label of `ScanMode::Incremental`.
pub const SCAN_INCREMENTAL: &str = "incremental";

/// Cyclomatic complexity of a body without any decision point.
pub const CC_BASE: u32 = 1;
/// Constant term of the maintainability index formula.
pub const MI_BASE: f64 = 171.0;
/// Weight of the natural logarithm of the Halstead volume.
pub const MI_VOLUME_WEIGHT: f64 = 5.2;
/// Weight of the cyclomatic complexity.
pub const MI_COMPLEXITY_WEIGHT: f64 = 0.23;
/// Weight of the natural logarithm of the lines of code.
pub const MI_LOC_WEIGHT: f64 = 16.2;
/// Upper end of the maintainability index scale; the raw value is rescaled to it.
pub const MI_MAX: f64 = 100.0;
/// Lower end of the maintainability index scale.
pub const MI_MIN: f64 = 0.0;
/// Smallest value the logarithms of the maintainability index are taken of.
pub const MI_LOG_FLOOR: f64 = 1.0;
/// Smallest vocabulary (distinct operators plus operands) for which a Halstead volume exists.
pub const HALSTEAD_MIN_VOCABULARY: f64 = 1.0;
/// Halstead volume of a body without any vocabulary.
pub const HALSTEAD_EMPTY_VOLUME: f64 = 0.0;

/// Message of `ModelError::NotPositive`.
pub const MESSAGE_NOT_POSITIVE: &str = "value must be greater than zero";

/// Offset basis of the 64-bit FNV-1a hash that turns token text into a token id.
pub const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// Prime of the 64-bit FNV-1a hash.
pub const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// Odd base of the rolling hash over a run of token ids.
pub const ROLLING_BASE: u64 = 0x9e37_79b9_7f4a_7c15;
/// First multiplier of the finalising mix that spreads the bits of a rolling hash.
pub const MIX_MULTIPLIER_FIRST: u64 = 0xbf58_476d_1ce4_e5b9;
/// Second multiplier of the finalising mix.
pub const MIX_MULTIPLIER_SECOND: u64 = 0x94d0_49bb_1331_11eb;
/// Shift of the first xor-shift step of the finalising mix.
pub const MIX_SHIFT_FIRST: u32 = 30;
/// Shift of the second xor-shift step of the finalising mix.
pub const MIX_SHIFT_SECOND: u32 = 27;
/// Shift of the last xor-shift step of the finalising mix.
pub const MIX_SHIFT_LAST: u32 = 31;
/// Text hashed for every identifier, so names do not influence a fingerprint.
pub const TOKEN_IDENTIFIER: &str = "<identifier>";
/// Text hashed for every literal, so values do not influence a fingerprint.
pub const TOKEN_LITERAL: &str = "<literal>";
/// Similarity of two fingerprint sets that share nothing.
pub const SIMILARITY_NONE: f64 = 0.0;
/// Start value of the power `ROLLING_BASE^(n-1)`, the weight of the token that leaves the window.
pub const POWER_START: u64 = 1;
/// Start value of the rolling hash of an n-gram.
pub const HASH_START: u64 = 0;

/// Marker that separates the scheme of a URL from the rest.
pub const URL_SCHEME_MARKER: &str = "://";
/// Character that ends the credentials part of a URL.
pub const URL_USERINFO_END: char = '@';
/// Character that starts the password inside the credentials part of a URL.
pub const URL_PASSWORD_START: char = ':';
/// Characters that end the authority part of a URL. `\` counts like `/` for browsers.
pub const URL_AUTHORITY_END: [char; 4] = ['/', '?', '#', '\\'];
/// Opens an IPv6 host, whose colons are no password separators.
pub const URL_IPV6_START: char = '[';
/// Schemes whose user name can be a secret (a token), so the whole credentials part goes.
pub const SECRET_USER_SCHEMES: [&str; 2] = ["http", "https"];
/// Characters besides letters and digits in the host of an scp-style address.
pub const SCP_HOST_EXTRA: &str = ".-_";
/// Characters besides letters and digits that a URL scheme may contain.
pub const URL_SCHEME_EXTRA: &str = "+-.";

/// Number of metrics of a measured callable: `loc`, `cc` and `mi`.
pub const CALLABLE_METRICS: usize = 3;
/// Message of `ModelError::UnknownNode`.
pub const MESSAGE_UNKNOWN_NODE: &str = "edge names a node that does not exist";

/// Label of `Permission::Read`.
pub const PERMISSION_READ: &str = "read";
/// Label of `Permission::ReadSource`.
pub const PERMISSION_READ_SOURCE: &str = "read_source";
/// Label of `Permission::Scan`.
pub const PERMISSION_SCAN: &str = "scan";
/// Label of `Permission::Annotate`.
pub const PERMISSION_ANNOTATE: &str = "annotate";
/// Label of `Permission::Manage`.
pub const PERMISSION_MANAGE: &str = "manage";
/// Label of `Permission::RegisterProject`.
pub const PERMISSION_REGISTER_PROJECT: &str = "register_project";
/// Label of `Permission::Admin`.
pub const PERMISSION_ADMIN: &str = "admin";
/// Label of `Permission::ConfirmIndexer`.
pub const PERMISSION_CONFIRM_INDEXER: &str = "confirm_indexer";
/// Label of `Permission::RunIndexer`.
pub const PERMISSION_RUN_INDEXER: &str = "run_indexer";
/// Label of `Permission::RevokeIndexer`.
pub const PERMISSION_REVOKE_INDEXER: &str = "revoke_indexer";
/// Label of `Permission::OpenConfirmation`.
pub const PERMISSION_OPEN_CONFIRMATION: &str = "open_confirmation";
/// Label of `Permission::ExplainAi`.
pub const PERMISSION_EXPLAIN_AI: &str = "explain_ai";

/// Whole percent of a share of 1.0, for integer percent arithmetic.
pub const PERCENT_BASE: usize = 100;

/// The number of candidate pairs from which the search for similar bodies cleans its list of
/// pairs that were found more than once (about 16 MB). Below it the list is cleaned once, at the end.
pub(crate) const COMPACT_PAIRS_FROM: usize = 1 << 20;

/// The list of candidate pairs is cleaned again when it has grown to this multiple of its size
/// after the last cleaning, so the cleaning costs little per added pair.
pub(crate) const COMPACT_GROWTH: usize = 2;

/// Label of `ToolRole::Indexer`.
pub const TOOL_ROLE_INDEXER: &str = "indexer";
/// Label of `ToolRole::Toolchain`.
pub const TOOL_ROLE_TOOLCHAIN: &str = "toolchain";
/// Label of `ToolState::Ready`.
pub const TOOL_STATE_READY: &str = "ready";
/// Label of `ToolState::Missing`.
pub const TOOL_STATE_MISSING: &str = "missing";
/// Label of `ToolState::TooOld`.
pub const TOOL_STATE_TOO_OLD: &str = "too_old";
/// Label of `ToolState::VersionUnknown`.
pub const TOOL_STATE_VERSION_UNKNOWN: &str = "version_unknown";
/// Label of `ToolState::TooNew`.
pub const TOOL_STATE_TOO_NEW: &str = "too_new";
/// Label of `ToolState::NotRunnable`.
pub const TOOL_STATE_NOT_RUNNABLE: &str = "not_runnable";
/// Label of `ToolState::NotTested`.
pub const TOOL_STATE_NOT_TESTED: &str = "not_tested";
/// Label of `Ceiling::Exact`.
pub const CEILING_EXACT: &str = "exact";
/// Label of `Ceiling::SameBand`.
pub const CEILING_SAME_BAND: &str = "same_band";
/// Label of `Ceiling::SameMinor`.
pub const CEILING_SAME_MINOR: &str = "same_minor";
/// Label of `Ceiling::SameMajor`.
pub const CEILING_SAME_MAJOR: &str = "same_major";
/// Label of `Ceiling::Any`.
pub const CEILING_ANY: &str = "any";
/// Label of `RequirementFormat::Json`.
pub const REQUIREMENT_FORMAT_JSON: &str = "json";
/// Label of `RequirementFormat::Toml`.
pub const REQUIREMENT_FORMAT_TOML: &str = "toml";
/// Label of `RequirementFormat::Text`.
pub const REQUIREMENT_FORMAT_TEXT: &str = "text";

/// Multiplier of the cheap id hasher: the 64-bit golden ratio constant.
pub const ID_HASH_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;
/// Rotation of the id hasher between two numbers.
pub const ID_HASH_ROTATION: u32 = 5;
/// Rotation of the id hasher at the end: the best mixed bits of the product are the top ones, and
/// the hash tables read the bottom ones.
pub const ID_HASH_FINISH_ROTATION: u32 = 26;

/// The signature of a field that the build generates from a name in markup (ADR 0294): it belongs
/// to the class that the markup names, by its qualified name.
pub const GENERATED_FIELD_SIGNATURE: &str = "generated from markup";

/// Label of the origin of a symbol that level 1 read from the syntax tree.
pub const ORIGIN_SYNTAX: &str = "syntax";
/// Label of the origin of a symbol that level 2 created from an index (ADR 0055).
pub const ORIGIN_INDEX: &str = "index";

/// Label of `AnnotationKind::Critical`.
pub const ANNOTATION_CRITICAL: &str = "critical";
/// Label of `AnnotationKind::Note`.
pub const ANNOTATION_NOTE: &str = "note";
/// Label of `AnnotationKind::Task`.
pub const ANNOTATION_TASK: &str = "task";

/// Label of `TaskStatus::Open`.
pub const TASK_OPEN: &str = "open";
/// Label of `TaskStatus::InProgress`.
pub const TASK_IN_PROGRESS: &str = "in_progress";
/// Label of `TaskStatus::Done`.
pub const TASK_DONE: &str = "done";
/// Origin label of an annotation a person wrote (ADR 0257).
pub const ORIGIN_USER: &str = "user";
/// Origin label of a task that was made from a finding of the AI code review (ADR 0257).
pub const ORIGIN_AI_REVIEW: &str = "ai_review";

/// Label of `AlertKind::Changed`.
pub const ALERT_CHANGED: &str = "changed";
/// Label of `AlertKind::Removed`.
pub const ALERT_REMOVED: &str = "removed";
/// Label of `AlertKind::Orphaned`.
pub const ALERT_ORPHANED: &str = "orphaned";

/// Label of `AlertState::Open`.
pub const ALERT_STATE_OPEN: &str = "open";
/// Label of `AlertState::Dismissed`.
pub const ALERT_STATE_DISMISSED: &str = "dismissed";

/// Label of `AlertTrigger::Scan`.
pub const TRIGGER_SCAN: &str = "scan";
/// Label of `AlertTrigger::Watcher`.
pub const TRIGGER_WATCHER: &str = "watcher";
/// Label of `AlertTrigger::Fetch`.
pub const TRIGGER_FETCH: &str = "fetch";

/// Label of `AlertChange::Content`.
pub const CHANGE_CONTENT: &str = "content";
/// Label of `AlertChange::Signature`.
pub const CHANGE_SIGNATURE: &str = "signature";
/// Label of `AlertChange::Cc`.
pub const CHANGE_CC: &str = "cc";
/// Label of `AlertChange::Loc`.
pub const CHANGE_LOC: &str = "loc";

/// Opens the parameter list of a signature.
pub const PARAMETER_LIST_START: char = '(';
/// Closes the parameter list of a signature.
pub const PARAMETER_LIST_END: char = ')';
/// Separates the parameters of a signature.
pub const PARAMETER_SEPARATOR: char = ',';
/// Brackets that open a group inside a parameter list.
pub const OPENERS: [char; 4] = ['(', '[', '{', '<'];
/// Brackets that close a group inside a parameter list.
pub const CLOSERS: [char; 4] = [')', ']', '}', '>'];
/// The `>` of an arrow (`->`, `=>`) closes nothing.
pub const ARROW_TAIL: char = '>';
/// Characters that make a following `>` an arrow.
pub const ARROW_HEADS: [char; 2] = ['-', '='];

/// Separator of the parts of a relative path.
pub const PATH_SEPARATOR: char = '/';
/// Separates the name of a file from its extension.
pub const EXTENSION_SEPARATOR: char = '.';
/// Joins a prefix to a test name: `search_tests` is test code like `tests`.
pub const TEST_NAME_JOINT: char = '_';
/// Label of `Ranking::MostUsed`.
pub const RANKING_MOST_USED: &str = "most_used";
/// Label of `Ranking::Unused`.
pub const RANKING_UNUSED: &str = "unused";
/// Label of `Ranking::Complexity`.
pub const RANKING_COMPLEXITY: &str = "complexity";
/// Label of `Ranking::Size`.
pub const RANKING_SIZE: &str = "size";
/// Label of `Ranking::Coupling`.
pub const RANKING_COUPLING: &str = "coupling";
/// Label of `KindGroup::All`.
pub const GROUP_ALL: &str = "all";
/// Label of `KindGroup::Types`.
pub const GROUP_TYPES: &str = "types";
/// Label of `KindGroup::Functions`.
pub const GROUP_FUNCTIONS: &str = "functions";
/// Label of `UsageOrder::Certain`.
pub const ORDER_CERTAIN: &str = "certain";
/// Label of `UsageOrder::All`.
pub const ORDER_ALL: &str = "all";
/// The glob sign for any run of characters (ADR 0101).
pub const GLOB_ANY: char = '*';
/// The glob sign for exactly one character.
pub const GLOB_ONE: char = '?';
/// Label of `UnusedReason::Private`.
pub const REASON_PRIVATE: &str = "private";
/// Label of `UnusedReason::Internal`.
pub const REASON_INTERNAL: &str = "internal";
/// Label of `UnusedReason::Public`.
pub const REASON_PUBLIC: &str = "public";
/// Label of `UnusedReason::Approximate`.
pub const REASON_APPROXIMATE: &str = "approximate";
/// Label of `UnusedReason::TestedOnly`.
pub const REASON_TESTED_ONLY: &str = "tested_only";
/// Label of `Assessment::Likely`.
pub const ASSESSMENT_LIKELY: &str = "likely";
/// Label of `Assessment::Public`.
pub const ASSESSMENT_PUBLIC: &str = "public";
/// Label of `Assessment::Approximate`.
pub const ASSESSMENT_APPROXIMATE: &str = "approximate";
/// One whole in thousandths: the unit of the instability of a module (ADR 0108).
pub const PERMILLE: u32 = 1000;

/// Calendar arithmetic of `Timestamp::iso_date`: seconds per day.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Calendar arithmetic of `Timestamp::iso_date`: days before epoch.
pub const DAYS_BEFORE_EPOCH: i64 = 719_468;
/// Calendar arithmetic of `Timestamp::iso_date`: days per era.
pub const DAYS_PER_ERA: i64 = 146_097;
/// Calendar arithmetic of `Timestamp::iso_date`: years per era.
pub const YEARS_PER_ERA: i64 = 400;
/// Calendar arithmetic of `Timestamp::iso_date`: days per year.
pub const DAYS_PER_YEAR: i64 = 365;
/// Calendar arithmetic of `Timestamp::iso_date`: days per four years.
pub const DAYS_PER_FOUR_YEARS: i64 = 1_460;
/// Calendar arithmetic of `Timestamp::iso_date`: days per century.
pub const DAYS_PER_CENTURY: i64 = 36_524;
/// Calendar arithmetic of `Timestamp::iso_date`: last day of era.
pub const LAST_DAY_OF_ERA: i64 = 146_096;
/// Calendar arithmetic of `Timestamp::iso_date`: years per leap.
pub const YEARS_PER_LEAP: i64 = 4;
/// Calendar arithmetic of `Timestamp::iso_date`: years per century.
pub const YEARS_PER_CENTURY: i64 = 100;
/// Calendar arithmetic of `Timestamp::iso_date`: days of five months.
pub const DAYS_OF_FIVE_MONTHS: i64 = 153;
/// Calendar arithmetic of `Timestamp::iso_date`: month factor.
pub const MONTH_FACTOR: i64 = 5;
/// Calendar arithmetic of `Timestamp::iso_date`: month offset.
pub const MONTH_OFFSET: i64 = 2;
/// Calendar arithmetic of `Timestamp::iso_date`: months from march.
pub const MONTHS_FROM_MARCH: i64 = 10;
/// Calendar arithmetic of `Timestamp::iso_date`: march.
pub const MARCH: i64 = 3;
/// Calendar arithmetic of `Timestamp::iso_date`: january from march.
pub const JANUARY_FROM_MARCH: i64 = 9;
/// Calendar arithmetic of `Timestamp::iso_date`: february.
pub const FEBRUARY: i64 = 2;
/// Calendar arithmetic of `Timestamp::iso_date`: date separator.
pub const DATE_SEPARATOR: &str = "-";
/// Calendar arithmetic of `Timestamp::iso_date`: pad.
pub const PAD: &str = "0";
/// Calendar arithmetic of `Timestamp::iso_date`: year digits.
pub const YEAR_DIGITS: usize = 4;
/// Calendar arithmetic of `Timestamp::iso_date`: part digits.
pub const PART_DIGITS: usize = 2;

/// What a move may fall short of its threshold by and still count: differences of decimal values
/// such as `0.6 - 0.5` come out a hair under `0.1` (ADR 0114, "at least").
pub const MOVE_TOLERANCE: f64 = 1e-9;

/// Label of `JobStatus::Waiting`.
pub const JOB_WAITING: &str = "waiting";
/// Label of `JobStatus::Running`.
pub const JOB_RUNNING: &str = "running";
/// Label of `JobStatus::Finished`.
pub const JOB_FINISHED: &str = "finished";
/// Label of `JobStatus::Failed`.
pub const JOB_FAILED: &str = "failed";
/// Label of `JobStatus::Cancelled`.
pub const JOB_CANCELLED: &str = "cancelled";
/// Label of `JobStatus::Lost`.
pub const JOB_LOST: &str = "lost";
/// Label of `JobStatus::Skipped`.
pub const JOB_SKIPPED: &str = "skipped";

/// Label of `JobKind::Scan`.
pub const JOB_KIND_SCAN: &str = "scan";
/// Label of `JobKind::Level2`.
pub const JOB_KIND_LEVEL2: &str = "level2";
/// Label of `JobKind::Stats`.
pub const JOB_KIND_STATS: &str = "stats";
/// Label of `JobKind::Export`.
pub const JOB_KIND_EXPORT: &str = "export";
/// Label of `JobKind::Rules`.
pub const JOB_KIND_RULES: &str = "rules";
/// Label of `JobKind::Compact`.
pub const JOB_KIND_COMPACT: &str = "compact";
/// Label of `JobKind::Sweep`.
pub const JOB_KIND_SWEEP: &str = "sweep";
/// Label of `JobKind::GitImport`.
pub const JOB_KIND_GIT_IMPORT: &str = "git_import";
/// Label of `JobKind::GitKnowledge`.
pub const JOB_KIND_GIT_KNOWLEDGE: &str = "git_knowledge";
/// Label of `JobKind::AiExplain`.
pub const JOB_KIND_AI_EXPLAIN: &str = "ai_explain";
/// Label of a request that reviews the code of a symbol or a module (ADR 0257).
pub const JOB_KIND_AI_REVIEW: &str = "ai_review";
/// The prefix of the id of a job of the job register (ADR 0123).
pub const JOB_REF_REGISTER: char = 'r';
/// The prefix of the id of a job of the server process (ADR 0123).
pub const JOB_REF_SERVER: char = 's';
/// The only number of a job id that may start with a zero digit: zero itself.
pub const JOB_REF_ZERO: &str = "0";
/// The digit a job number must not start with, unless it is zero.
pub const JOB_REF_ZERO_DIGIT: char = '0';

/// Label of `ScopeKind::Project`: the instruction is about the whole project.
pub const SCOPE_PROJECT: &str = "project";
/// Label of `ScopeKind::Folder`.
pub const SCOPE_FOLDER: &str = "folder";
/// Label of `ScopeKind::Module`.
pub const SCOPE_MODULE: &str = "module";
/// Label of `ScopeKind::Symbol`.
pub const SCOPE_SYMBOL: &str = "symbol";

/// Label of `InstructionVisibility::Own`.
pub const INSTRUCTION_OWN: &str = "own";
/// Label of `InstructionVisibility::Project`.
pub const INSTRUCTION_PROJECT: &str = "project";

/// Label of `InstructionStatus::Approved`.
pub const INSTRUCTION_APPROVED: &str = "approved";
/// Label of `InstructionStatus::Proposed`.
pub const INSTRUCTION_PROPOSED: &str = "proposed";

/// Label of `InstructionOrigin::Person`.
pub const ORIGIN_PERSON: &str = "person";
/// Label of `InstructionOrigin::Agent`.
pub const ORIGIN_AGENT: &str = "agent";
/// Label of `InstructionOrigin::Imported`.
pub const ORIGIN_IMPORTED: &str = "imported";

/// Label of `AgentWrite::Off`.
pub const AGENT_WRITE_OFF: &str = "off";
/// Label of `AgentWrite::Proposal`.
pub const AGENT_WRITE_PROPOSAL: &str = "proposal";
/// Label of `AgentWrite::Direct`.
pub const AGENT_WRITE_DIRECT: &str = "direct";

/// Label of `ExplainAgentWrite::Off`.
pub const EXPLAIN_AGENT_WRITE_OFF: &str = "off";
/// Label of `ExplainAgentWrite::On`.
pub const EXPLAIN_AGENT_WRITE_ON: &str = "on";
/// Label of `ArchitectureWrite::Off`.
pub const ARCHITECTURE_WRITE_OFF: &str = "off";
/// Label of `ArchitectureWrite::Strengthen`.
pub const ARCHITECTURE_WRITE_STRENGTHEN: &str = "strengthen";
/// Label of `ArchitectureWrite::Full`.
pub const ARCHITECTURE_WRITE_FULL: &str = "full";

/// Label of `ToolGroup::SearchRead`.
pub const TOOL_GROUP_SEARCH_READ: &str = "search_read";
/// Label of `ToolGroup::CheckScan`.
pub const TOOL_GROUP_CHECK_SCAN: &str = "check_scan";
/// Label of `ToolGroup::ReviewChanges`.
pub const TOOL_GROUP_REVIEW_CHANGES: &str = "review_changes";
/// Label of `ToolGroup::Releases`.
pub const TOOL_GROUP_RELEASES: &str = "releases";
/// Label of `ToolGroup::WriteArchitecture`.
pub const TOOL_GROUP_WRITE_ARCHITECTURE: &str = "write_architecture";
/// Label of `ToolGroup::WriteInstructions`.
pub const TOOL_GROUP_WRITE_INSTRUCTIONS: &str = "write_instructions";
/// Label of `ToolGroup::WriteExplanations`.
pub const TOOL_GROUP_WRITE_EXPLANATIONS: &str = "write_explanations";
/// The label of the group of the tools for work in progress (ADR 0317).
pub const TOOL_GROUP_WORK: &str = "work";

/// Label of `Trust::Approved`.
pub const TRUST_APPROVED: &str = "approved";
/// Label of `Trust::UnreviewedOwn`.
pub const TRUST_UNREVIEWED_OWN: &str = "unreviewed_own";
/// Label of `Trust::UnreviewedProposal`.
pub const TRUST_UNREVIEWED_PROPOSAL: &str = "unreviewed_proposal";

/// Label of `Approval::Person`.
pub const APPROVAL_PERSON: &str = "person";
/// Label of `Approval::NoPerson`.
pub const APPROVAL_NO_PERSON: &str = "no_person";
/// Label of `Approval::Unknown`.
pub const APPROVAL_UNKNOWN: &str = "unknown";

/// Label of `PatternShape::Producer`.
pub const SHAPE_PRODUCER: &str = "producer";
/// Label of `PatternShape::Family`.
pub const SHAPE_FAMILY: &str = "family";
/// Label of `PatternShape::Wrapper`.
pub const SHAPE_WRAPPER: &str = "wrapper";
/// Label of `PatternShape::SingleInstance`.
pub const SHAPE_SINGLE_INSTANCE: &str = "single_instance";
/// Label of `PatternShape::OverrideFamily`.
pub const SHAPE_OVERRIDE_FAMILY: &str = "override_family";
/// Label of `PatternShape::Delegator`.
pub const SHAPE_DELEGATOR: &str = "delegator";
/// Label of `PatternShape::Hub`.
pub const SHAPE_HUB: &str = "hub";
/// Label of `PatternShape::Container`.
pub const SHAPE_CONTAINER: &str = "container";
/// Label of `PatternShape::NamedType`.
pub const SHAPE_NAMED_TYPE: &str = "named_type";
/// Label of `PatternRole::Base`.
pub const ROLE_BASE: &str = "base";
/// Label of `PatternRole::Variant`.
pub const ROLE_VARIANT: &str = "variant";
/// Label of `PatternRole::Holder`.
pub const ROLE_HOLDER: &str = "holder";
/// Label of `PatternRole::Wrapper`.
pub const ROLE_WRAPPER: &str = "wrapper";
/// Label of `PatternRole::Instance`.
pub const ROLE_INSTANCE: &str = "instance";
/// Label of `PatternRole::Creator`.
pub const ROLE_CREATOR: &str = "creator";
/// Label of `PatternCertainty::Certain`.
pub const CERTAINTY_CERTAIN: &str = "certain";
/// Label of `PatternCertainty::Probable`.
pub const CERTAINTY_PROBABLE: &str = "probable";
/// The character that a name hint ignores, so that `add_listener` and `addListener` agree.
pub const HINT_IGNORED: char = '_';
/// The most places one search for patterns returns (ADR 0152).
/// Fixed limit (ADR 0221): bounds the answer of a pattern search.
pub const PATTERN_PLACE_LIMIT: usize = 10_000;
/// The column of the places of patterns that holds the pattern (ADR 0205).
pub const PLACE_COLUMN_PATTERN: &str = "pattern";
/// The column of the places of patterns that holds the role of the symbol.
pub const PLACE_COLUMN_ROLE: &str = "role";
/// The column of the places of patterns that holds how sure the place is.
pub const PLACE_COLUMN_CERTAINTY: &str = "certainty";

/// Offset between a zero-based line of the index and the one-based line people read. The one
/// place of this value for every crate (issue #784).
pub const LINE_OFFSET: u32 = 1;
/// Offset between a zero-based column of the index and the one-based column people read.
pub const COLUMN_OFFSET: u32 = 1;

/// Up to this many steps a reach of the tests counts as direct (ADR 0218).
/// Fixed limit (ADR 0221): defines what counts as a direct test (ADR 0218).
pub const TESTS_DIRECT_MAX_DEPTH: u32 = 2;
/// Byte order mark of UTF-8.
pub(crate) const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
/// Byte order mark of UTF-16, little endian.
pub(crate) const UTF16_LE_BOM: &[u8] = &[0xFF, 0xFE];
/// Byte order mark of UTF-16, big endian.
pub(crate) const UTF16_BE_BOM: &[u8] = &[0xFE, 0xFF];
/// Bytes of a UTF-16 unit.
pub(crate) const UTF16_UNIT_BYTES: usize = 2;
/// The first byte of Windows-1252 that differs from Latin-1.
pub(crate) const WINDOWS_1252_FIRST: u8 = 0x80;
/// The last byte of Windows-1252 that differs from Latin-1.
pub(crate) const WINDOWS_1252_LAST: u8 = 0x9F;
/// A byte that no text file holds.
pub(crate) const NUL: u8 = 0;

/// The characters of the bytes 0x80 to 0x9F in Windows-1252. Bytes it leaves undefined map to the
/// control character of the same value, as browsers do.
pub(crate) const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// Separates what a constant is declared as from its initializer in a signature (`MAX: number = 5`).
pub const INITIALIZER_MARK: char = '=';
/// Ends the initializer in some languages, and is no part of the value.
pub const STATEMENT_END: char = ';';
/// Quote characters of a text value.
pub const TEXT_QUOTES: [char; 3] = ['\'', '"', '`'];
/// Opens a list value.
pub const LIST_OPEN: char = '[';
/// Closes a list value.
pub const LIST_CLOSE: char = ']';
/// Words of a truth value, in the spellings of the languages.
pub const TRUTH_WORDS: [&str; 4] = ["true", "false", "True", "False"];
/// Tail of a TypeScript value that freezes its type; it is kept apart from the value.
pub const CONST_ASSERTION: &str = " as const";
/// Opens an object value.
pub const OBJECT_OPEN: char = '{';
/// Closes an object value.
pub const OBJECT_CLOSE: char = '}';
/// Characters that open a nested group inside a value.
pub const GROUP_OPENERS: [char; 3] = ['(', '[', '{'];
/// Characters that close a nested group inside a value.
pub const GROUP_CLOSERS: [char; 3] = [')', ']', '}'];
/// Separates the parts of an object or a list.
pub const PART_SEPARATOR: char = ',';
/// Separates a key from its value in an object.
pub const KEY_MARK: char = ':';
/// The characters other than digits that a number may start with.
pub const NUMBER_STARTS: [char; 3] = ['-', '+', '.'];
/// Separates groups of digits in a number (`1_000`).
pub const DIGIT_SEPARATOR: char = '_';
/// No tail after a value, and no text left when digit separators are removed.
pub const NO_TAIL: &str = "";
/// Most classes an interface may match by the names of its methods before it counts as too
/// common to tell any of them from the others (ADR 0226).
pub(crate) const MAX_STRUCTURAL_IMPLEMENTORS: usize = 64;
/// Letters without a mark, each followed by the marked letters that sort like it in a list of
/// texts (ADR 0205): `ä` sorts like `a`, as the browser does with the collation strength `base`.
pub(crate) const ACCENT_FOLDS: [(char, &str); 12] = [
    ('a', "àáâãäåāăą"),
    ('c', "çćĉċč"),
    ('d', "ďđ"),
    ('e', "èéêëēĕėęě"),
    ('g', "ĝğġģ"),
    ('i', "ìíîïĩīĭįı"),
    ('l', "ĺļľŀł"),
    ('n', "ñńņňŉ"),
    ('o', "òóôõöøōŏő"),
    ('s', "śŝşš"),
    ('u', "ùúûüũūŭůűų"),
    ('z', "źżž"),
];
/// Letters that sort like two letters (`ß` like `ss`).
pub(crate) const LETTER_PAIR_FOLDS: [(char, &str); 3] = [('ß', "ss"), ('æ', "ae"), ('œ', "oe")];
/// The digit that a number does not start with when it is compared by its value.
pub(crate) const LEADING_ZERO: char = '0';
/// The marks (punctuation and symbols) in the order of the collation of the browser; white space
/// comes before them and every other mark after them.
pub(crate) const MARK_ORDER: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
/// The byte of the first mark in a text key (white space); the marks of `MARK_ORDER` follow it.
pub(crate) const MARK_FIRST_RANK: u8 = 1;
/// The byte that opens a mark outside `MARK_ORDER` in a text key; its code point follows.
pub(crate) const MARK_OTHER_CLASS: u8 = 0x3E;
/// The byte that opens a run of digits in a text key: after every mark, before every letter.
pub(crate) const NUMBER_CLASS: u8 = 0x40;
/// Most bytes of a character in UTF-8.
pub(crate) const UTF8_MAX_BYTES: usize = 4;
/// The sign bit of the bits of an `f64`, turned over to make the bits compare like the figure.
pub(crate) const FIGURE_SIGN_BIT: u64 = 1 << 63;

/// The ending that many Git hosts add to the address of a repository; the normalised remote has
/// none (ADR 0261).
pub const REMOTE_GIT_SUFFIX: &str = ".git";
/// Separator of the host and the path in the normalised remote.
pub const REMOTE_PATH_SEPARATOR: char = '/';
/// Separates the host from the port in the authority of a URL.
pub const REMOTE_PORT_SEPARATOR: char = ':';
/// The path of an address that names a host only.
pub const REMOTE_NO_PATH: &str = "";

/// The mark that starts a ticket number such as `#412`.
pub const TICKET_HASH: char = '#';
/// The dash between the key and the number of a ticket such as `SHOP-377`.
pub const TICKET_DASH: char = '-';
/// The most tickets taken from one commit message.
pub const MAX_TICKETS_PER_COMMIT: usize = 10;
/// The most digits of a ticket number; a longer run of digits is no ticket.
pub const MAX_TICKET_DIGITS: usize = 9;
/// The fewest characters of the key of a ticket such as `SHOP`.
pub const MIN_TICKET_KEY_CHARS: usize = 2;
/// The most ticket patterns a project may set.
pub const MAX_TICKET_PATTERNS: usize = 5;
/// The most characters of one ticket pattern.
pub const MAX_TICKET_PATTERN_CHARS: usize = 200;
/// The size a compiled ticket pattern may take, in bytes; a pattern that needs more is refused
/// (ADR 0263, 12 h).
pub const TICKET_PATTERN_SIZE_LIMIT: usize = 64 * 1024;
/// The most characters of a ticket taken from a commit subject.
pub const MAX_TICKET_CHARS: usize = 64;
/// The place in a link template where the ticket goes.
pub const TICKET_LINK_PLACEHOLDER: &str = "{id}";
/// The characters that end the host of a link template.
pub const TICKET_LINK_HOST_END: &[char] = &['/', '?', '#'];
/// The mark of credentials before the host of an address.
pub const TICKET_LINK_USERINFO: char = '@';
/// The most characters of a link template.
pub const MAX_TICKET_LINK_CHARS: usize = 500;
/// The schemes a link template may start with; nothing else is ever opened from a ticket.
pub const TICKET_LINK_SCHEMES: &[&str] = &["https://", "http://"];
/// Separates the ranges in their stored text.
pub const RANGE_SEPARATOR: char = ',';
/// Separates the first and the last line of a range in its stored text.
pub const RANGE_DASH: char = '-';
/// The most ranges of lines stored for one file of one commit; more are joined into one.
pub const MAX_RANGES_PER_FILE: usize = 64;

/// The most letters of the initials that the user interface shows for an author.
pub const INITIALS_MAX_CHARS: usize = 3;
/// What stands for the initials of a name without a letter.
pub const AUTHOR_NO_INITIALS: &str = "?";
/// Name of `StoredAuthor` in its `Debug` text, which shows no name.
pub const STORED_AUTHOR_DEBUG_NAME: &str = "StoredAuthor";
/// Field of the pseudonym in the `Debug` text of `StoredAuthor`.
pub const STORED_AUTHOR_DEBUG_PSEUDONYM: &str = "pseudonym";
/// Wire label of the level routine (ADR 0291).
pub const RISK_LEVEL_ROUTINE: &str = "routine";
/// Wire label of the level medium.
pub const RISK_LEVEL_MEDIUM: &str = "medium";
/// Wire label of the level high.
pub const RISK_LEVEL_HIGH: &str = "high";
/// Wire label of the reason: a critical mark.
pub const RISK_REASON_CRITICAL: &str = "critical";
/// Wire label of the reason: a new layer violation or cycle.
pub const RISK_REASON_LAYER_BREAK: &str = "layer_break";
/// Wire label of the reason: usages that no change adapted.
pub const RISK_REASON_OPEN_USAGES: &str = "open_usages";
/// Wire label of the reason: many direct callers.
pub const RISK_REASON_MANY_CALLERS: &str = "many_callers";
/// Wire label of the reason: the complexity rose.
pub const RISK_REASON_COMPLEXITY: &str = "complexity";
/// Wire label of the reason: a new convention finding.
pub const RISK_REASON_NEW_FINDING: &str = "new_finding";
/// Wire label of the reason: no test reaches the symbol.
pub const RISK_REASON_UNTESTED: &str = "untested";
/// Wire label of the reason: the file is a hotspot.
pub const RISK_REASON_HOTSPOT: &str = "hotspot";
/// The most characters of the name of a release (ADR 0290).
pub const MAX_RELEASE_NAME_CHARS: usize = 64;
/// The most characters of the note of a release (ADR 0290).
pub const MAX_RELEASE_NOTE_CHARS: usize = 200;

/// The most characters of the name of a review (ADR 0291).
pub const MAX_REVIEW_NAME_CHARS: usize = 80;
/// The most characters of the note of a review item (ADR 0291).
pub const MAX_REVIEW_NOTE_CHARS: usize = 500;
/// The most characters of the reason of an objection (ADR 0315).
pub const MAX_OBJECTION_REASON_CHARS: usize = 500;
/// Objection kind: the change does something wrong.
pub const OBJECTION_WRONG: &str = "wrong";
/// Objection kind: the change is not wanted.
pub const OBJECTION_UNWANTED: &str = "unwanted";
/// Objection kind: a test is missing.
pub const OBJECTION_MISSING_TEST: &str = "missing_test";
/// Objection kind: the change is not clear.
pub const OBJECTION_UNCLEAR: &str = "unclear";
/// Objection kind: something else.
pub const OBJECTION_OTHER: &str = "other";
/// The state of a review item that nobody looked at yet.
pub const ITEM_STATE_OPEN: &str = "open";
/// The state of a review item the person has checked.
pub const ITEM_STATE_CHECKED: &str = "checked";
/// The state of a review item the person put off.
pub const ITEM_STATE_LATER: &str = "later";
/// The item is as it was when the person looked at it.
pub const FRESHNESS_CURRENT: &str = "current";
/// The content of the symbol changed after the person looked at it.
pub const FRESHNESS_CONTENT: &str = "content";
/// The signature of the symbol changed after the person looked at it.
pub const FRESHNESS_SIGNATURE: &str = "signature";
/// Content and signature changed after the person looked at it.
pub const FRESHNESS_BOTH: &str = "both";
/// The symbol or file no longer exists.
pub const FRESHNESS_GONE: &str = "gone";

/// The most characters of the name of a branch or folder that is followed as a piece of work
/// (ADR 0315).
pub const MAX_WORK_NAME_CHARS: usize = 200;
/// The kind of a work that is a branch of the Git project.
pub const WORK_KIND_BRANCH: &str = "branch";
/// The kind of a work that is a folder on this machine.
pub const WORK_KIND_FOLDER: &str = "folder";
/// The phase of a work whose plan waits for the person.
pub const WORK_PHASE_PLAN: &str = "plan";
/// The phase of a work that an agent writes.
pub const WORK_PHASE_WORK: &str = "work";
/// The stored and shown word of a plan that waits for the person (ADR 0317).
pub const PLAN_STATE_WAITING: &str = "waiting";
/// The word of a plan that changed after the person approved an earlier version.
pub const PLAN_STATE_WAITING_AFTER_APPROVAL: &str = "changed_after_approval";
/// The word of a plan the person approved.
pub const PLAN_STATE_APPROVED: &str = "approved";
/// The word of a plan the person asked to change.
pub const PLAN_STATE_CHANGES_REQUESTED: &str = "changes_requested";
/// The phase of a work that the person reviews.
pub const WORK_PHASE_REVIEW: &str = "review";
/// The phase of a work that is merged.
pub const WORK_PHASE_DONE: &str = "done";
/// The phase of a work that ended without a merge.
pub const WORK_PHASE_DROPPED: &str = "dropped";
/// The most characters of the free text of a task file (ADR 0315).
pub const TASK_FILE_TEXT_CHARS: usize = 2000;
/// The most lines of a task file that name a module or a symbol (ADR 0315).
pub const TASK_FILE_MAX_ENTRIES: usize = 200;
/// The most characters of the name in one line of a task file (ADR 0315).
pub const TASK_FILE_ENTRY_CHARS: usize = 200;
/// The start of a line of a task file that names a module.
pub const TASK_FILE_MODULE_PREFIX: &str = "module:";
/// A line that starts with this is a heading of the task file; headings before the text are skipped.
pub const TASK_FILE_HEADING_PREFIX: char = '#';
/// The most `#` a heading of the task file has; `#2636 Discount` is a ticket, not a heading.
pub const TASK_FILE_HEADING_MAX_LEVEL: usize = 6;
/// The start of a line of a task file that names a symbol.
pub const TASK_FILE_SYMBOL_PREFIX: &str = "symbol:";
/// The invisible format characters a task file may not carry (zero width, direction marks and
/// overrides, soft hyphen, line and paragraph separators, Arabic letter mark, Mongolian vowel separator, byte order mark, tag characters): they hide or reorder text in the view.
pub const TASK_FILE_INVISIBLE: [std::ops::RangeInclusive<char>; 10] = [
    '\u{00AD}'..='\u{00AD}',
    '\u{061C}'..='\u{061C}',
    '\u{180E}'..='\u{180E}',
    '\u{200B}'..='\u{200F}',
    '\u{2028}'..='\u{2029}',
    '\u{202A}'..='\u{202E}',
    '\u{2060}'..='\u{2064}',
    '\u{2066}'..='\u{206F}',
    '\u{FEFF}'..='\u{FEFF}',
    '\u{E0000}'..='\u{E007F}',
];
/// The line break the paragraph of a task file is joined with.
pub const TASK_FILE_LINE_BREAK: &str = "\n";
/// The name of a task file in `Debug` output; the text never appears there.
pub const TASK_FILE_DEBUG_NAME: &str = "TaskFile";
/// The field of `Debug` output of a task file that tells how many entries it has.
pub const TASK_FILE_DEBUG_ENTRIES: &str = "entries";
/// The task text of a work came from a file in the branch.
pub const TASK_SOURCE_FILE: &str = "file";
/// The task text of a work was typed by a person.
pub const TASK_SOURCE_PERSON: &str = "person";
/// The task text of a work was written by an agent.
pub const TASK_SOURCE_AGENT: &str = "agent";

/// The type name in the `Debug` output of a work, which leaves the task text out.
pub const WORK_DEBUG_NAME: &str = "Work";
/// The field `id` in the `Debug` output of a work.
pub const WORK_DEBUG_ID: &str = "id";
/// The field `project` in the `Debug` output of a work.
pub const WORK_DEBUG_PROJECT: &str = "project";
/// The field `kind` in the `Debug` output of a work.
pub const WORK_DEBUG_KIND: &str = "kind";
/// The field `phase` in the `Debug` output of a work.
pub const WORK_DEBUG_PHASE: &str = "phase";
/// The field `has_task` in the `Debug` output of a work.
pub const WORK_DEBUG_HAS_TASK: &str = "has_task";

/// The most characters of the pattern of the branches that are followed as work (ADR 0315).
pub const MAX_BRANCH_PATTERN_CHARS: usize = 100;
/// The wildcard of a branch pattern: any run of characters, also none.
pub const BRANCH_PATTERN_WILDCARD: char = '*';
/// Characters besides ASCII letters and digits that a branch pattern may hold.
pub const BRANCH_PATTERN_EXTRA: [char; 4] = ['.', '_', '-', '/'];
/// Texts that a branch pattern must not contain: they are no part of a safe reference name.
pub const BRANCH_PATTERN_FORBIDDEN: [&str; 3] = ["..", "//", ".lock"];
/// The characters a branch pattern must not start with.
pub const BRANCH_PATTERN_NO_START: [char; 3] = ['-', '/', '.'];
/// The characters a branch pattern must not end with.
pub const BRANCH_PATTERN_NO_END: [char; 2] = ['/', '.'];
