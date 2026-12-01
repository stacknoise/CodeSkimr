// Generated from errors/error-codes.toml by tools/codegen. Do not edit.

/// Code group, identified by the id prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    /// Application start and lifecycle.
    App,
    /// Configuration.
    Cfg,
    /// Projects and snapshots.
    Prj,
    /// Sources: file system, Git, watcher.
    Src,
    /// Parsing and language packs.
    Prs,
    /// Reference resolution.
    Res,
    /// Search and read models.
    Idx,
    /// Persistence.
    Sto,
    /// Credentials and security.
    Sec,
    /// Network and platforms (GitHub, GitLab ...).
    Net,
    /// Caller identity and permissions.
    Auth,
    /// REST and WebSocket.
    Api,
    /// MCP server.
    Mcp,
    /// Command line.
    Cli,
    /// Translations.
    I18n,
    /// Export.
    Exp,
    /// Annotations and alerts (ADR 0068).
    Ann,
    /// Scan comparison and impact (ADR 0097).
    Cmp,
    /// Frontend.
    Ui,
    /// Convention-check findings (not failures).
    Chk,
    /// Job register: scans of other processes (ADR 0120).
    Job,
}

impl Group {
    /// All groups in registry order.
    pub const ALL: [Self; 21] = [
        Self::App,
        Self::Cfg,
        Self::Prj,
        Self::Src,
        Self::Prs,
        Self::Res,
        Self::Idx,
        Self::Sto,
        Self::Sec,
        Self::Net,
        Self::Auth,
        Self::Api,
        Self::Mcp,
        Self::Cli,
        Self::I18n,
        Self::Exp,
        Self::Ann,
        Self::Cmp,
        Self::Ui,
        Self::Chk,
        Self::Job,
    ];

    /// Static data of this group.
    #[must_use]
    pub const fn info(self) -> GroupInfo {
        match self {
            Self::App => GroupInfo { prefix: "APP", title: "Application start and lifecycle", owner: "codeskimr" },
            Self::Cfg => GroupInfo { prefix: "CFG", title: "Configuration", owner: "codeskimr_application" },
            Self::Prj => GroupInfo { prefix: "PRJ", title: "Projects and snapshots", owner: "codeskimr_application" },
            Self::Src => GroupInfo { prefix: "SRC", title: "Sources: file system, Git, watcher", owner: "codeskimr_source" },
            Self::Prs => GroupInfo { prefix: "PRS", title: "Parsing and language packs", owner: "codeskimr_parsing" },
            Self::Res => GroupInfo { prefix: "RES", title: "Reference resolution", owner: "codeskimr_parsing, codeskimr_application, codeskimr_scip, codeskimr_indexer" },
            Self::Idx => GroupInfo { prefix: "IDX", title: "Search and read models", owner: "codeskimr_storage" },
            Self::Sto => GroupInfo { prefix: "STO", title: "Persistence", owner: "codeskimr_storage" },
            Self::Sec => GroupInfo { prefix: "SEC", title: "Credentials and security", owner: "codeskimr_secrets, codeskimr_application" },
            Self::Net => GroupInfo { prefix: "NET", title: "Network and platforms (GitHub, GitLab ...)", owner: "codeskimr_source" },
            Self::Auth => GroupInfo { prefix: "AUTH", title: "Caller identity and permissions", owner: "codeskimr_application" },
            Self::Api => GroupInfo { prefix: "API", title: "REST and WebSocket", owner: "codeskimr_server" },
            Self::Mcp => GroupInfo { prefix: "MCP", title: "MCP server", owner: "codeskimr_mcp" },
            Self::Cli => GroupInfo { prefix: "CLI", title: "Command line", owner: "codeskimr_cli" },
            Self::I18n => GroupInfo { prefix: "I18N", title: "Translations", owner: "codeskimr_i18n" },
            Self::Exp => GroupInfo { prefix: "EXP", title: "Export", owner: "codeskimr_application" },
            Self::Ann => GroupInfo { prefix: "ANN", title: "Annotations and alerts (ADR 0068)", owner: "codeskimr_application, codeskimr_storage" },
            Self::Cmp => GroupInfo { prefix: "CMP", title: "Scan comparison and impact (ADR 0097)", owner: "codeskimr_application, codeskimr_storage" },
            Self::Ui => GroupInfo { prefix: "UI", title: "Frontend", owner: "web" },
            Self::Chk => GroupInfo { prefix: "CHK", title: "Convention-check findings (not failures)", owner: "codeskimr_application" },
            Self::Job => GroupInfo { prefix: "JOB", title: "Job register: scans of other processes (ADR 0120)", owner: "codeskimr_application, codeskimr_storage" },
        }
    }
}

/// One entry of the error code registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ErrorCode {
    /// `APP-201`: The user data directory cannot be created or opened.
    DataDirUnavailable,
    /// `APP-202`: The private file for starting the browser could not be created.
    LaunchFileUnavailable,
    /// `APP-301`: Another CodeSkimr instance holds the workspace; connecting to it failed.
    InstanceAlreadyRunning,
    /// `APP-901`: An unexpected internal error occurred (bug).
    UnexpectedInternalError,
    /// `APP-601`: The system did not start a browser for the launch file.
    BrowserStartFailed,
    /// `APP-602`: The language packs built into the program could not be written to the data directory.
    LanguagePacksUnavailable,
    /// `APP-603`: The program could not start itself in the background or show its tray icon.
    TrayStartFailed,
    /// `APP-604`: The console window for the level 2 confirmation could not be started; the screen shows the command instead.
    ConfirmWindowFailed,
    /// `APP-605`: The system did not start a program for the project file.
    ProjectFileOpenFailed,
    /// `APP-606`: The system did not open the folder of the log files.
    LogFolderOpenFailed,
    /// `APP-607`: The log file does not exist, cannot be read or cannot be emptied.
    LogFileUnavailable,
    /// `CFG-101`: A configuration value is outside its allowed range or has the wrong type.
    ConfigInvalidValue,
    /// `CFG-102`: A configuration file is not valid TOML.
    ConfigParseFailed,
    /// `CFG-103`: A configuration file or flag sets a key that does not exist.
    ConfigUnknownKey,
    /// `CFG-104`: The project file `.codeskimr.toml` could not be written.
    ProjectFileNotWritable,
    /// `CFG-105`: Level 2 is not enabled in the user configuration; the program does not enable it itself.
    Level2SwitchOff,
    /// `CFG-106`: The project file `.codeskimr.toml` changed after the screen read it, so saving would overwrite that change.
    ProjectFileChanged,
    /// `CFG-107`: A bridge rule of the project would link more places than `bridges.max_links` allows, so it links none; narrow its patterns (ADR 0126).
    BridgeRuleTooWide,
    /// `CFG-108`: The baseline file `.codeskimr-conventions-baseline.toml` of the project could not be written (ADR 0142).
    BaselineNotWritable,
    /// `PRJ-101`: The given source is neither an existing folder nor a valid Git URL.
    ProjectSourceInvalid,
    /// `PRJ-102`: The display name of a project is empty, has control or invisible characters or is too long.
    ProjectNameInvalid,
    /// `PRJ-103`: The scope of a project names a folder that is not a folder inside the project (empty, absolute, with a drive, or leaving the project through ..), a language with an invalid name, or more entries than scan.max_scope_entries allows.
    ProjectScopeInvalid,
    /// `PRJ-104`: The number of scans a project keeps is 0 or above the limit (the larger of snapshots.retention_max and snapshots.retention_count).
    ProjectRetentionInvalid,
    /// `PRJ-201`: No project with this id exists.
    ProjectNotFound,
    /// `PRJ-301`: A project with the same source is already registered.
    ProjectAlreadyRegistered,
    /// `PRJ-302`: A scan for this project is already running.
    SnapshotInProgress,
    /// `PRJ-303`: The scan was cancelled by the user; no snapshot was written.
    ScanCancelled,
    /// `PRJ-304`: A convention check for this project is already running.
    CheckInProgress,
    /// `PRJ-501`: As many scans run at the same time as the server allows; try again when one has ended.
    TooManyScans,
    /// `PRJ-502`: The report of the scan (its level and what level 2 did per language) could not be stored; the scan and its snapshot are stored.
    ScanReportNotStored,
    /// `PRJ-503`: The scan added more memory than scan.max_memory_mb allows, or the program passed 70 % of the installed memory, and the scan was stopped before the machine ran out of memory; no snapshot was written (ADR 0087).
    ScanMemoryLimit,
    /// `PRJ-504`: Level 2 cannot be switched on for this project: none of its languages has a level 2 (ADR 0128).
    Level2NoLanguage,
    /// `SRC-201`: A source folder, a source file or a language pack folder does not exist or cannot be read.
    SourcePathNotFound,
    /// `SRC-202`: The requested branch does not exist on the remote.
    GitBranchNotFound,
    /// `SRC-401`: The remote requires authentication and no usable credential is available.
    GitAuthRequired,
    /// `SRC-501`: The source exceeds the configured size limit.
    SourceTooLarge,
    /// `SRC-601`: Fetching from the Git remote failed (network or remote error).
    GitFetchFailed,
    /// `SRC-602`: The file-system watcher could not be started or stopped unexpectedly.
    WatcherFailed,
    /// `PRS-101`: A source file is not valid UTF-8/UTF-16 and was skipped.
    FileEncodingUnsupported,
    /// `PRS-102`: A source file could not be read during the scan (gone or locked) and was skipped.
    FileUnreadable,
    /// `PRS-103`: The parser read a source file with syntax errors; symbols and usages after the error may be missing.
    FileSyntaxErrors,
    /// `PRS-201`: No language pack is installed for this file type.
    LanguagePackMissing,
    /// `PRS-301`: A language pack's TOML or query files are invalid.
    LanguagePackInvalid,
    /// `PRS-501`: Parsing a single file exceeded the configured time limit.
    ParseTimeout,
    /// `RES-101`: A SCIP index cannot be read, is corrupt or names a path outside the project; level 1 references stay.
    ScipIndexInvalid,
    /// `RES-201`: The indexer of a language or its toolchain is not installed or is older than the version the language pack requires; level 1 references stay.
    IndexerUnavailable,
    /// `RES-301`: A reference matches several symbols; it was stored as probable.
    AmbiguousReference,
    /// `RES-302`: Too few occurrences of a SCIP index map onto project symbols; level 1 references stay.
    ScipMappingTooLow,
    /// `RES-303`: A SCIP index wants level 2 to create more symbols than level2.max_created_symbols allows; the whole import is refused and level 1 stays.
    ScipTooManyCreatedSymbols,
    /// `RES-304`: A name reaches more symbols than scan.max_candidates and no scope or type narrows it down; the place was given up (ADR 0084).
    NameTooCommon,
    /// `RES-501`: A SCIP index is larger than the configured limit and was refused; level 1 references stay.
    ScipIndexTooLarge,
    /// `RES-502`: An indexer ran longer than level2.timeout_seconds and was stopped with all its child processes; level 1 references stay.
    IndexerTimeout,
    /// `RES-503`: An indexer wrote more than level2.max_output_bytes and was stopped; level 1 references stay.
    IndexerOutputTooLarge,
    /// `RES-504`: An indexer used more memory than level2.max_memory_mb and was stopped; level 1 references stay.
    IndexerMemoryLimit,
    /// `RES-601`: An indexer could not be started or ended with an error; level 1 references stay.
    IndexerFailed,
    /// `IDX-301`: A read model is older than the current snapshot and is being rebuilt.
    ReadModelStale,
    /// `STO-301`: Applying a database migration failed.
    SchemaMigrationFailed,
    /// `STO-302`: A concurrent write conflicted; the operation can be retried.
    TransactionConflict,
    /// `STO-501`: Not enough disk space to persist the snapshot.
    DiskFull,
    /// `STO-502`: Not enough free disk space to shrink the project file; the file is unchanged.
    NotEnoughSpaceToCompact,
    /// `STO-601`: The database reported an error that is not covered by a more specific code.
    DatabaseFailed,
    /// `STO-901`: Data read from the database violates the domain model; this is a bug or a damaged database.
    StoredDataInvalid,
    /// `SEC-201`: The referenced credential does not exist in the keystore.
    CredentialNotFound,
    /// `SEC-202`: The keystore entry of the credential cannot be read; delete it and create the credential again.
    CredentialDamaged,
    /// `SEC-301`: Level 2 is not enabled in the user configuration (`[level2] enabled`) or not confirmed for this project, so no indexer is started.
    IndexerNotConfirmed,
    /// `SEC-401`: The platform rejected the credential.
    CredentialRejected,
    /// `SEC-402`: The OS keystore denied access.
    KeystoreAccessDenied,
    /// `SEC-403`: The caller may not confirm or start indexers; only the local owner may (ADR 0033, decision 10).
    IndexerNotPermitted,
    /// `SEC-601`: The OS keystore service is not available.
    KeystoreUnavailable,
    /// `SEC-901`: Locking secret memory against swapping failed.
    MemoryLockFailed,
    /// `NET-501`: A request to an external platform timed out.
    RequestTimeout,
    /// `NET-502`: The external platform rate-limited the request.
    RateLimited,
    /// `NET-601`: The OAuth device flow did not complete.
    OauthFlowFailed,
    /// `AUTH-401`: The caller lacks the permission this action needs.
    PermissionDenied,
    /// `API-101`: The REST request failed validation.
    RequestInvalid,
    /// `API-102`: The server was asked to listen on an address that is not a loopback address.
    BindAddressNotLocal,
    /// `API-201`: The request names a command, tool or route that does not exist.
    CommandNotFound,
    /// `API-301`: The server could not listen on its address, for example because the port is taken.
    ServerBindFailed,
    /// `API-401`: The request lacks a valid installation token.
    TokenMissingOrInvalid,
    /// `API-402`: The Host or Origin header of the request is not one of this server.
    HostOrOriginRejected,
    /// `API-403`: The one-time launch code is wrong, already used or expired.
    LaunchCodeInvalid,
    /// `API-501`: The request body is larger than the server accepts.
    RequestTooLarge,
    /// `API-502`: The server already serves as many event streams as it allows.
    ServerBusy,
    /// `API-503`: The request took longer than the server waits for it.
    RequestTimedOut,
    /// `API-504`: A confirmation window was opened a moment ago; try again after the pause.
    ConfirmWindowRateLimited,
    /// `API-601`: The command needs a running local server and could not reach it.
    ServerNotReachable,
    /// `MCP-101`: MCP tool arguments failed validation.
    ToolArgumentsInvalid,
    /// `MCP-201`: The requested path is not inside a registered project.
    ProjectNotRegistered,
    /// `MCP-202`: No symbol with this id or qualified name exists in the newest snapshot.
    SymbolNotFound,
    /// `MCP-203`: The project has no snapshot yet; scan it first.
    ProjectNotScanned,
    /// `MCP-204`: MCP is switched off in the settings; no tool runs until it is switched on again.
    McpSwitchedOff,
    /// `MCP-501`: The result was truncated to the configured limit: its size, or for usages the requested depth (parameter depth).
    ResponseLimitExceeded,
    /// `CLI-101`: Command-line arguments are invalid.
    CliArgumentsInvalid,
    /// `CLI-102`: Watch mode needs a local folder; a Git URL cannot be watched.
    WatchNeedsFolder,
    /// `CLI-103`: No secret could be read from the terminal or standard input, or it was empty.
    SecretInputInvalid,
    /// `I18N-201`: A message key is missing for the active language (falls back to English).
    MessageKeyMissing,
    /// `EXP-201`: The built export page of the UI is missing or unusable.
    ExportBundleMissing,
    /// `EXP-501`: An export of the same project is already running; try again when it has ended (ADR 0090).
    ExportRunning,
    /// `EXP-502`: The project has more references than export.max_references allows, so the export page would be too large for a browser (ADR 0090).
    ExportTooLarge,
    /// `EXP-601`: The export file could not be written.
    ExportWriteFailed,
    /// `ANN-101`: The symbol an annotation is meant for is not in the newest snapshot of the project.
    AnnotationTargetNotFound,
    /// `ANN-102`: The text or the title of an annotation is longer than the configured limit.
    AnnotationTextTooLong,
    /// `ANN-103`: The fields of an annotation do not fit its kind (for example a due date on a note), or a required text or title is missing or empty.
    AnnotationInvalid,
    /// `ANN-104`: The assignee of a task is longer than the configured limit.
    AnnotationAssigneeTooLong,
    /// `ANN-105`: The qualified name or a parameter type of the symbol of an annotation is longer than the configured limit, or the symbol has more parameter types than allowed.
    AnnotationTargetTooLong,
    /// `ANN-201`: No annotation with this id exists.
    AnnotationNotFound,
    /// `ANN-202`: No alert with this id exists.
    AlertNotFound,
    /// `ANN-301`: The symbol already has a critical mark; a symbol has at most one.
    CriticalAlreadyMarked,
    /// `CMP-101`: The base of a comparison is not an older snapshot than its target; the base is the older scan, the target the newer one (ADR 0097).
    ComparisonOrderInvalid,
    /// `CMP-201`: A snapshot of the comparison does not exist or retention has removed it; only the retained scans of the project can be compared, and a project with one scan has nothing to compare (ADR 0097).
    SnapshotNotFound,
    /// `CMP-301`: The two snapshots were scanned with different naming rules, so their symbols cannot be matched by name; a full scan of the project writes a snapshot with the current rules and the comparison can be repeated (ADR 0097).
    NamingRulesDiffer,
    /// `UI-201`: The UI cannot reach the local server.
    ApiUnreachable,
    /// `UI-901`: An uncaught exception was converted at a feature boundary (bug).
    UnexpectedUiError,
    /// `CHK-101`: A literal outside the allowed exceptions was found.
    LiteralFound,
    /// `CHK-102`: A code block duplicates existing code.
    DuplicateBlock,
    /// `CHK-103`: A dependency points against the allowed direction.
    LayerViolation,
    /// `CHK-104`: A function exceeds the configured length.
    FunctionTooLong,
    /// `CHK-105`: A function exceeds the configured cognitive complexity.
    ComplexityTooHigh,
    /// `CHK-106`: A function has more parameters than the configured maximum.
    TooManyParameters,
    /// `CHK-107`: Code breaks an architecture rule of the project.
    RuleViolation,
    /// `JOB-101`: There is no such job, it has ended already or its program cannot be stopped from here.
    JobNotCancellable,
    /// `JOB-102`: A statistics query or an export was cancelled from the list of background jobs; nothing was returned (ADR 0123).
    JobCancelled,
}

impl ErrorCode {
    /// All codes in registry order.
    pub const ALL: [Self; 122] = [
        Self::DataDirUnavailable,
        Self::LaunchFileUnavailable,
        Self::InstanceAlreadyRunning,
        Self::UnexpectedInternalError,
        Self::BrowserStartFailed,
        Self::LanguagePacksUnavailable,
        Self::TrayStartFailed,
        Self::ConfirmWindowFailed,
        Self::ProjectFileOpenFailed,
        Self::LogFolderOpenFailed,
        Self::LogFileUnavailable,
        Self::ConfigInvalidValue,
        Self::ConfigParseFailed,
        Self::ConfigUnknownKey,
        Self::ProjectFileNotWritable,
        Self::Level2SwitchOff,
        Self::ProjectFileChanged,
        Self::BridgeRuleTooWide,
        Self::BaselineNotWritable,
        Self::ProjectSourceInvalid,
        Self::ProjectNameInvalid,
        Self::ProjectScopeInvalid,
        Self::ProjectRetentionInvalid,
        Self::ProjectNotFound,
        Self::ProjectAlreadyRegistered,
        Self::SnapshotInProgress,
        Self::ScanCancelled,
        Self::CheckInProgress,
        Self::TooManyScans,
        Self::ScanReportNotStored,
        Self::ScanMemoryLimit,
        Self::Level2NoLanguage,
        Self::SourcePathNotFound,
        Self::GitBranchNotFound,
        Self::GitAuthRequired,
        Self::SourceTooLarge,
        Self::GitFetchFailed,
        Self::WatcherFailed,
        Self::FileEncodingUnsupported,
        Self::FileUnreadable,
        Self::FileSyntaxErrors,
        Self::LanguagePackMissing,
        Self::LanguagePackInvalid,
        Self::ParseTimeout,
        Self::ScipIndexInvalid,
        Self::IndexerUnavailable,
        Self::AmbiguousReference,
        Self::ScipMappingTooLow,
        Self::ScipTooManyCreatedSymbols,
        Self::NameTooCommon,
        Self::ScipIndexTooLarge,
        Self::IndexerTimeout,
        Self::IndexerOutputTooLarge,
        Self::IndexerMemoryLimit,
        Self::IndexerFailed,
        Self::ReadModelStale,
        Self::SchemaMigrationFailed,
        Self::TransactionConflict,
        Self::DiskFull,
        Self::NotEnoughSpaceToCompact,
        Self::DatabaseFailed,
        Self::StoredDataInvalid,
        Self::CredentialNotFound,
        Self::CredentialDamaged,
        Self::IndexerNotConfirmed,
        Self::CredentialRejected,
        Self::KeystoreAccessDenied,
        Self::IndexerNotPermitted,
        Self::KeystoreUnavailable,
        Self::MemoryLockFailed,
        Self::RequestTimeout,
        Self::RateLimited,
        Self::OauthFlowFailed,
        Self::PermissionDenied,
        Self::RequestInvalid,
        Self::BindAddressNotLocal,
        Self::CommandNotFound,
        Self::ServerBindFailed,
        Self::TokenMissingOrInvalid,
        Self::HostOrOriginRejected,
        Self::LaunchCodeInvalid,
        Self::RequestTooLarge,
        Self::ServerBusy,
        Self::RequestTimedOut,
        Self::ConfirmWindowRateLimited,
        Self::ServerNotReachable,
        Self::ToolArgumentsInvalid,
        Self::ProjectNotRegistered,
        Self::SymbolNotFound,
        Self::ProjectNotScanned,
        Self::McpSwitchedOff,
        Self::ResponseLimitExceeded,
        Self::CliArgumentsInvalid,
        Self::WatchNeedsFolder,
        Self::SecretInputInvalid,
        Self::MessageKeyMissing,
        Self::ExportBundleMissing,
        Self::ExportRunning,
        Self::ExportTooLarge,
        Self::ExportWriteFailed,
        Self::AnnotationTargetNotFound,
        Self::AnnotationTextTooLong,
        Self::AnnotationInvalid,
        Self::AnnotationAssigneeTooLong,
        Self::AnnotationTargetTooLong,
        Self::AnnotationNotFound,
        Self::AlertNotFound,
        Self::CriticalAlreadyMarked,
        Self::ComparisonOrderInvalid,
        Self::SnapshotNotFound,
        Self::NamingRulesDiffer,
        Self::ApiUnreachable,
        Self::UnexpectedUiError,
        Self::LiteralFound,
        Self::DuplicateBlock,
        Self::LayerViolation,
        Self::FunctionTooLong,
        Self::ComplexityTooHigh,
        Self::TooManyParameters,
        Self::RuleViolation,
        Self::JobNotCancellable,
        Self::JobCancelled,
    ];

    /// Static data of this code.
    #[must_use]
    pub const fn entry(self) -> Entry {
        match self {
            Self::DataDirUnavailable => Entry { id: "APP-201", group: Group::App, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The user data directory cannot be created or opened.", since: "0.1.0", deprecated: false, message_key: "error-APP-201" },
            Self::LaunchFileUnavailable => Entry { id: "APP-202", group: Group::App, class: Class::NotFound, severity: Severity::Error, retryable: true, description: "The private file for starting the browser could not be created.", since: "0.1.0", deprecated: false, message_key: "error-APP-202" },
            Self::InstanceAlreadyRunning => Entry { id: "APP-301", group: Group::App, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "Another CodeSkimr instance holds the workspace; connecting to it failed.", since: "0.1.0", deprecated: true, message_key: "error-APP-301" },
            Self::UnexpectedInternalError => Entry { id: "APP-901", group: Group::App, class: Class::Internal, severity: Severity::Error, retryable: false, description: "An unexpected internal error occurred (bug).", since: "0.1.0", deprecated: false, message_key: "error-APP-901" },
            Self::BrowserStartFailed => Entry { id: "APP-601", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The system did not start a browser for the launch file.", since: "0.1.0", deprecated: false, message_key: "error-APP-601" },
            Self::LanguagePacksUnavailable => Entry { id: "APP-602", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The language packs built into the program could not be written to the data directory.", since: "0.1.0", deprecated: false, message_key: "error-APP-602" },
            Self::TrayStartFailed => Entry { id: "APP-603", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The program could not start itself in the background or show its tray icon.", since: "0.1.0", deprecated: false, message_key: "error-APP-603" },
            Self::ConfirmWindowFailed => Entry { id: "APP-604", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The console window for the level 2 confirmation could not be started; the screen shows the command instead.", since: "0.9.0", deprecated: false, message_key: "error-APP-604" },
            Self::ProjectFileOpenFailed => Entry { id: "APP-605", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The system did not start a program for the project file.", since: "1.1.0", deprecated: false, message_key: "error-APP-605" },
            Self::LogFolderOpenFailed => Entry { id: "APP-606", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The system did not open the folder of the log files.", since: "1.1.0", deprecated: false, message_key: "error-APP-606" },
            Self::LogFileUnavailable => Entry { id: "APP-607", group: Group::App, class: Class::External, severity: Severity::Error, retryable: true, description: "The log file does not exist, cannot be read or cannot be emptied.", since: "1.1.0", deprecated: false, message_key: "error-APP-607" },
            Self::ConfigInvalidValue => Entry { id: "CFG-101", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A configuration value is outside its allowed range or has the wrong type.", since: "0.1.0", deprecated: false, message_key: "error-CFG-101" },
            Self::ConfigParseFailed => Entry { id: "CFG-102", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A configuration file is not valid TOML.", since: "0.1.0", deprecated: false, message_key: "error-CFG-102" },
            Self::ConfigUnknownKey => Entry { id: "CFG-103", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A configuration file or flag sets a key that does not exist.", since: "0.1.0", deprecated: false, message_key: "error-CFG-103" },
            Self::ProjectFileNotWritable => Entry { id: "CFG-104", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The project file `.codeskimr.toml` could not be written.", since: "0.9.0", deprecated: false, message_key: "error-CFG-104" },
            Self::Level2SwitchOff => Entry { id: "CFG-105", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "Level 2 is not enabled in the user configuration; the program does not enable it itself.", since: "0.9.0", deprecated: false, message_key: "error-CFG-105" },
            Self::ProjectFileChanged => Entry { id: "CFG-106", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The project file `.codeskimr.toml` changed after the screen read it, so saving would overwrite that change.", since: "1.1.0", deprecated: false, message_key: "error-CFG-106" },
            Self::BridgeRuleTooWide => Entry { id: "CFG-107", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Warning, retryable: false, description: "A bridge rule of the project would link more places than `bridges.max_links` allows, so it links none; narrow its patterns (ADR 0126).", since: "1.1.0", deprecated: false, message_key: "error-CFG-107" },
            Self::BaselineNotWritable => Entry { id: "CFG-108", group: Group::Cfg, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The baseline file `.codeskimr-conventions-baseline.toml` of the project could not be written (ADR 0142).", since: "1.1.0", deprecated: false, message_key: "error-CFG-108" },
            Self::ProjectSourceInvalid => Entry { id: "PRJ-101", group: Group::Prj, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The given source is neither an existing folder nor a valid Git URL.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-101" },
            Self::ProjectNameInvalid => Entry { id: "PRJ-102", group: Group::Prj, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The display name of a project is empty, has control or invisible characters or is too long.", since: "1.0.0", deprecated: false, message_key: "error-PRJ-102" },
            Self::ProjectScopeInvalid => Entry { id: "PRJ-103", group: Group::Prj, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The scope of a project names a folder that is not a folder inside the project (empty, absolute, with a drive, or leaving the project through ..), a language with an invalid name, or more entries than scan.max_scope_entries allows.", since: "1.1.0", deprecated: false, message_key: "error-PRJ-103" },
            Self::ProjectRetentionInvalid => Entry { id: "PRJ-104", group: Group::Prj, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The number of scans a project keeps is 0 or above the limit (the larger of snapshots.retention_max and snapshots.retention_count).", since: "1.1.0", deprecated: false, message_key: "error-PRJ-104" },
            Self::ProjectNotFound => Entry { id: "PRJ-201", group: Group::Prj, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "No project with this id exists.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-201" },
            Self::ProjectAlreadyRegistered => Entry { id: "PRJ-301", group: Group::Prj, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "A project with the same source is already registered.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-301" },
            Self::SnapshotInProgress => Entry { id: "PRJ-302", group: Group::Prj, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "A scan for this project is already running.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-302" },
            Self::ScanCancelled => Entry { id: "PRJ-303", group: Group::Prj, class: Class::Conflict, severity: Severity::Info, retryable: true, description: "The scan was cancelled by the user; no snapshot was written.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-303" },
            Self::CheckInProgress => Entry { id: "PRJ-304", group: Group::Prj, class: Class::Conflict, severity: Severity::Error, retryable: true, description: "A convention check for this project is already running.", since: "1.1.0", deprecated: false, message_key: "error-PRJ-304" },
            Self::TooManyScans => Entry { id: "PRJ-501", group: Group::Prj, class: Class::Limit, severity: Severity::Error, retryable: true, description: "As many scans run at the same time as the server allows; try again when one has ended.", since: "0.1.0", deprecated: false, message_key: "error-PRJ-501" },
            Self::ScanReportNotStored => Entry { id: "PRJ-502", group: Group::Prj, class: Class::Limit, severity: Severity::Warning, retryable: false, description: "The report of the scan (its level and what level 2 did per language) could not be stored; the scan and its snapshot are stored.", since: "0.9.0", deprecated: false, message_key: "error-PRJ-502" },
            Self::ScanMemoryLimit => Entry { id: "PRJ-503", group: Group::Prj, class: Class::Limit, severity: Severity::Error, retryable: false, description: "The scan added more memory than scan.max_memory_mb allows, or the program passed 70 % of the installed memory, and the scan was stopped before the machine ran out of memory; no snapshot was written (ADR 0087).", since: "1.0.0", deprecated: false, message_key: "error-PRJ-503" },
            Self::Level2NoLanguage => Entry { id: "PRJ-504", group: Group::Prj, class: Class::Limit, severity: Severity::Error, retryable: false, description: "Level 2 cannot be switched on for this project: none of its languages has a level 2 (ADR 0128).", since: "1.1.0", deprecated: false, message_key: "error-PRJ-504" },
            Self::SourcePathNotFound => Entry { id: "SRC-201", group: Group::Src, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "A source folder, a source file or a language pack folder does not exist or cannot be read.", since: "0.1.0", deprecated: false, message_key: "error-SRC-201" },
            Self::GitBranchNotFound => Entry { id: "SRC-202", group: Group::Src, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The requested branch does not exist on the remote.", since: "0.1.0", deprecated: false, message_key: "error-SRC-202" },
            Self::GitAuthRequired => Entry { id: "SRC-401", group: Group::Src, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The remote requires authentication and no usable credential is available.", since: "0.1.0", deprecated: false, message_key: "error-SRC-401" },
            Self::SourceTooLarge => Entry { id: "SRC-501", group: Group::Src, class: Class::Limit, severity: Severity::Error, retryable: false, description: "The source exceeds the configured size limit.", since: "0.1.0", deprecated: false, message_key: "error-SRC-501" },
            Self::GitFetchFailed => Entry { id: "SRC-601", group: Group::Src, class: Class::External, severity: Severity::Error, retryable: true, description: "Fetching from the Git remote failed (network or remote error).", since: "0.1.0", deprecated: false, message_key: "error-SRC-601" },
            Self::WatcherFailed => Entry { id: "SRC-602", group: Group::Src, class: Class::External, severity: Severity::Error, retryable: false, description: "The file-system watcher could not be started or stopped unexpectedly.", since: "0.1.0", deprecated: false, message_key: "error-SRC-602" },
            Self::FileEncodingUnsupported => Entry { id: "PRS-101", group: Group::Prs, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A source file is not valid UTF-8/UTF-16 and was skipped.", since: "0.1.0", deprecated: false, message_key: "error-PRS-101" },
            Self::FileUnreadable => Entry { id: "PRS-102", group: Group::Prs, class: Class::InvalidInput, severity: Severity::Error, retryable: true, description: "A source file could not be read during the scan (gone or locked) and was skipped.", since: "1.0.0", deprecated: false, message_key: "error-PRS-102" },
            Self::FileSyntaxErrors => Entry { id: "PRS-103", group: Group::Prs, class: Class::InvalidInput, severity: Severity::Warning, retryable: false, description: "The parser read a source file with syntax errors; symbols and usages after the error may be missing.", since: "1.1.0", deprecated: false, message_key: "error-PRS-103" },
            Self::LanguagePackMissing => Entry { id: "PRS-201", group: Group::Prs, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "No language pack is installed for this file type.", since: "0.1.0", deprecated: false, message_key: "error-PRS-201" },
            Self::LanguagePackInvalid => Entry { id: "PRS-301", group: Group::Prs, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "A language pack's TOML or query files are invalid.", since: "0.1.0", deprecated: false, message_key: "error-PRS-301" },
            Self::ParseTimeout => Entry { id: "PRS-501", group: Group::Prs, class: Class::Limit, severity: Severity::Error, retryable: false, description: "Parsing a single file exceeded the configured time limit.", since: "0.1.0", deprecated: false, message_key: "error-PRS-501" },
            Self::ScipIndexInvalid => Entry { id: "RES-101", group: Group::Res, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A SCIP index cannot be read, is corrupt or names a path outside the project; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-101" },
            Self::IndexerUnavailable => Entry { id: "RES-201", group: Group::Res, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The indexer of a language or its toolchain is not installed or is older than the version the language pack requires; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-201" },
            Self::AmbiguousReference => Entry { id: "RES-301", group: Group::Res, class: Class::Conflict, severity: Severity::Warning, retryable: false, description: "A reference matches several symbols; it was stored as probable.", since: "0.1.0", deprecated: false, message_key: "error-RES-301" },
            Self::ScipMappingTooLow => Entry { id: "RES-302", group: Group::Res, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "Too few occurrences of a SCIP index map onto project symbols; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-302" },
            Self::ScipTooManyCreatedSymbols => Entry { id: "RES-303", group: Group::Res, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "A SCIP index wants level 2 to create more symbols than level2.max_created_symbols allows; the whole import is refused and level 1 stays.", since: "0.1.0", deprecated: false, message_key: "error-RES-303" },
            Self::NameTooCommon => Entry { id: "RES-304", group: Group::Res, class: Class::Conflict, severity: Severity::Warning, retryable: false, description: "A name reaches more symbols than scan.max_candidates and no scope or type narrows it down; the place was given up (ADR 0084).", since: "1.0.0", deprecated: false, message_key: "error-RES-304" },
            Self::ScipIndexTooLarge => Entry { id: "RES-501", group: Group::Res, class: Class::Limit, severity: Severity::Error, retryable: false, description: "A SCIP index is larger than the configured limit and was refused; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-501" },
            Self::IndexerTimeout => Entry { id: "RES-502", group: Group::Res, class: Class::Limit, severity: Severity::Error, retryable: false, description: "An indexer ran longer than level2.timeout_seconds and was stopped with all its child processes; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-502" },
            Self::IndexerOutputTooLarge => Entry { id: "RES-503", group: Group::Res, class: Class::Limit, severity: Severity::Error, retryable: false, description: "An indexer wrote more than level2.max_output_bytes and was stopped; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-503" },
            Self::IndexerMemoryLimit => Entry { id: "RES-504", group: Group::Res, class: Class::Limit, severity: Severity::Error, retryable: false, description: "An indexer used more memory than level2.max_memory_mb and was stopped; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-504" },
            Self::IndexerFailed => Entry { id: "RES-601", group: Group::Res, class: Class::External, severity: Severity::Error, retryable: false, description: "An indexer could not be started or ended with an error; level 1 references stay.", since: "0.1.0", deprecated: false, message_key: "error-RES-601" },
            Self::ReadModelStale => Entry { id: "IDX-301", group: Group::Idx, class: Class::Conflict, severity: Severity::Info, retryable: false, description: "A read model is older than the current snapshot and is being rebuilt.", since: "0.1.0", deprecated: true, message_key: "error-IDX-301" },
            Self::SchemaMigrationFailed => Entry { id: "STO-301", group: Group::Sto, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "Applying a database migration failed.", since: "0.1.0", deprecated: false, message_key: "error-STO-301" },
            Self::TransactionConflict => Entry { id: "STO-302", group: Group::Sto, class: Class::Conflict, severity: Severity::Error, retryable: true, description: "A concurrent write conflicted; the operation can be retried.", since: "0.1.0", deprecated: false, message_key: "error-STO-302" },
            Self::DiskFull => Entry { id: "STO-501", group: Group::Sto, class: Class::Limit, severity: Severity::Error, retryable: false, description: "Not enough disk space to persist the snapshot.", since: "0.1.0", deprecated: false, message_key: "error-STO-501" },
            Self::NotEnoughSpaceToCompact => Entry { id: "STO-502", group: Group::Sto, class: Class::Limit, severity: Severity::Error, retryable: false, description: "Not enough free disk space to shrink the project file; the file is unchanged.", since: "1.1.0", deprecated: false, message_key: "error-STO-502" },
            Self::DatabaseFailed => Entry { id: "STO-601", group: Group::Sto, class: Class::External, severity: Severity::Error, retryable: false, description: "The database reported an error that is not covered by a more specific code.", since: "0.1.0", deprecated: false, message_key: "error-STO-601" },
            Self::StoredDataInvalid => Entry { id: "STO-901", group: Group::Sto, class: Class::Internal, severity: Severity::Error, retryable: false, description: "Data read from the database violates the domain model; this is a bug or a damaged database.", since: "0.1.0", deprecated: false, message_key: "error-STO-901" },
            Self::CredentialNotFound => Entry { id: "SEC-201", group: Group::Sec, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The referenced credential does not exist in the keystore.", since: "0.1.0", deprecated: false, message_key: "error-SEC-201" },
            Self::CredentialDamaged => Entry { id: "SEC-202", group: Group::Sec, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The keystore entry of the credential cannot be read; delete it and create the credential again.", since: "0.1.0", deprecated: false, message_key: "error-SEC-202" },
            Self::IndexerNotConfirmed => Entry { id: "SEC-301", group: Group::Sec, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "Level 2 is not enabled in the user configuration (`[level2] enabled`) or not confirmed for this project, so no indexer is started.", since: "0.1.0", deprecated: false, message_key: "error-SEC-301" },
            Self::CredentialRejected => Entry { id: "SEC-401", group: Group::Sec, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The platform rejected the credential.", since: "0.1.0", deprecated: false, message_key: "error-SEC-401" },
            Self::KeystoreAccessDenied => Entry { id: "SEC-402", group: Group::Sec, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The OS keystore denied access.", since: "0.1.0", deprecated: false, message_key: "error-SEC-402" },
            Self::IndexerNotPermitted => Entry { id: "SEC-403", group: Group::Sec, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The caller may not confirm or start indexers; only the local owner may (ADR 0033, decision 10).", since: "0.1.0", deprecated: false, message_key: "error-SEC-403" },
            Self::KeystoreUnavailable => Entry { id: "SEC-601", group: Group::Sec, class: Class::External, severity: Severity::Error, retryable: false, description: "The OS keystore service is not available.", since: "0.1.0", deprecated: false, message_key: "error-SEC-601" },
            Self::MemoryLockFailed => Entry { id: "SEC-901", group: Group::Sec, class: Class::Internal, severity: Severity::Error, retryable: false, description: "Locking secret memory against swapping failed.", since: "0.1.0", deprecated: false, message_key: "error-SEC-901" },
            Self::RequestTimeout => Entry { id: "NET-501", group: Group::Net, class: Class::Limit, severity: Severity::Error, retryable: true, description: "A request to an external platform timed out.", since: "0.1.0", deprecated: true, message_key: "error-NET-501" },
            Self::RateLimited => Entry { id: "NET-502", group: Group::Net, class: Class::Limit, severity: Severity::Error, retryable: true, description: "The external platform rate-limited the request.", since: "0.1.0", deprecated: true, message_key: "error-NET-502" },
            Self::OauthFlowFailed => Entry { id: "NET-601", group: Group::Net, class: Class::External, severity: Severity::Error, retryable: false, description: "The OAuth device flow did not complete.", since: "0.1.0", deprecated: false, message_key: "error-NET-601" },
            Self::PermissionDenied => Entry { id: "AUTH-401", group: Group::Auth, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The caller lacks the permission this action needs.", since: "0.1.0", deprecated: false, message_key: "error-AUTH-401" },
            Self::RequestInvalid => Entry { id: "API-101", group: Group::Api, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The REST request failed validation.", since: "0.1.0", deprecated: false, message_key: "error-API-101" },
            Self::BindAddressNotLocal => Entry { id: "API-102", group: Group::Api, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The server was asked to listen on an address that is not a loopback address.", since: "0.1.0", deprecated: false, message_key: "error-API-102" },
            Self::CommandNotFound => Entry { id: "API-201", group: Group::Api, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The request names a command, tool or route that does not exist.", since: "0.1.0", deprecated: false, message_key: "error-API-201" },
            Self::ServerBindFailed => Entry { id: "API-301", group: Group::Api, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "The server could not listen on its address, for example because the port is taken.", since: "0.1.0", deprecated: false, message_key: "error-API-301" },
            Self::TokenMissingOrInvalid => Entry { id: "API-401", group: Group::Api, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The request lacks a valid installation token.", since: "0.1.0", deprecated: false, message_key: "error-API-401" },
            Self::HostOrOriginRejected => Entry { id: "API-402", group: Group::Api, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The Host or Origin header of the request is not one of this server.", since: "0.1.0", deprecated: false, message_key: "error-API-402" },
            Self::LaunchCodeInvalid => Entry { id: "API-403", group: Group::Api, class: Class::Permission, severity: Severity::Error, retryable: false, description: "The one-time launch code is wrong, already used or expired.", since: "0.1.0", deprecated: false, message_key: "error-API-403" },
            Self::RequestTooLarge => Entry { id: "API-501", group: Group::Api, class: Class::Limit, severity: Severity::Error, retryable: false, description: "The request body is larger than the server accepts.", since: "0.1.0", deprecated: false, message_key: "error-API-501" },
            Self::ServerBusy => Entry { id: "API-502", group: Group::Api, class: Class::Limit, severity: Severity::Error, retryable: true, description: "The server already serves as many event streams as it allows.", since: "0.1.0", deprecated: false, message_key: "error-API-502" },
            Self::RequestTimedOut => Entry { id: "API-503", group: Group::Api, class: Class::Limit, severity: Severity::Error, retryable: true, description: "The request took longer than the server waits for it.", since: "0.1.0", deprecated: false, message_key: "error-API-503" },
            Self::ConfirmWindowRateLimited => Entry { id: "API-504", group: Group::Api, class: Class::Limit, severity: Severity::Error, retryable: true, description: "A confirmation window was opened a moment ago; try again after the pause.", since: "0.9.0", deprecated: false, message_key: "error-API-504" },
            Self::ServerNotReachable => Entry { id: "API-601", group: Group::Api, class: Class::External, severity: Severity::Error, retryable: true, description: "The command needs a running local server and could not reach it.", since: "0.1.0", deprecated: false, message_key: "error-API-601" },
            Self::ToolArgumentsInvalid => Entry { id: "MCP-101", group: Group::Mcp, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "MCP tool arguments failed validation.", since: "0.1.0", deprecated: false, message_key: "error-MCP-101" },
            Self::ProjectNotRegistered => Entry { id: "MCP-201", group: Group::Mcp, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The requested path is not inside a registered project.", since: "0.1.0", deprecated: false, message_key: "error-MCP-201" },
            Self::SymbolNotFound => Entry { id: "MCP-202", group: Group::Mcp, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "No symbol with this id or qualified name exists in the newest snapshot.", since: "0.1.0", deprecated: false, message_key: "error-MCP-202" },
            Self::ProjectNotScanned => Entry { id: "MCP-203", group: Group::Mcp, class: Class::NotFound, severity: Severity::Error, retryable: true, description: "The project has no snapshot yet; scan it first.", since: "0.1.0", deprecated: false, message_key: "error-MCP-203" },
            Self::McpSwitchedOff => Entry { id: "MCP-204", group: Group::Mcp, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "MCP is switched off in the settings; no tool runs until it is switched on again.", since: "1.1.0", deprecated: false, message_key: "error-MCP-204" },
            Self::ResponseLimitExceeded => Entry { id: "MCP-501", group: Group::Mcp, class: Class::Limit, severity: Severity::Info, retryable: false, description: "The result was truncated to the configured limit: its size, or for usages the requested depth (parameter depth).", since: "0.1.0", deprecated: false, message_key: "error-MCP-501" },
            Self::CliArgumentsInvalid => Entry { id: "CLI-101", group: Group::Cli, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "Command-line arguments are invalid.", since: "0.1.0", deprecated: false, message_key: "error-CLI-101" },
            Self::WatchNeedsFolder => Entry { id: "CLI-102", group: Group::Cli, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "Watch mode needs a local folder; a Git URL cannot be watched.", since: "0.1.0", deprecated: false, message_key: "error-CLI-102" },
            Self::SecretInputInvalid => Entry { id: "CLI-103", group: Group::Cli, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "No secret could be read from the terminal or standard input, or it was empty.", since: "0.1.0", deprecated: false, message_key: "error-CLI-103" },
            Self::MessageKeyMissing => Entry { id: "I18N-201", group: Group::I18n, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "A message key is missing for the active language (falls back to English).", since: "0.1.0", deprecated: false, message_key: "error-I18N-201" },
            Self::ExportBundleMissing => Entry { id: "EXP-201", group: Group::Exp, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The built export page of the UI is missing or unusable.", since: "0.1.0", deprecated: false, message_key: "error-EXP-201" },
            Self::ExportRunning => Entry { id: "EXP-501", group: Group::Exp, class: Class::Limit, severity: Severity::Error, retryable: true, description: "An export of the same project is already running; try again when it has ended (ADR 0090).", since: "1.0.0", deprecated: false, message_key: "error-EXP-501" },
            Self::ExportTooLarge => Entry { id: "EXP-502", group: Group::Exp, class: Class::Limit, severity: Severity::Error, retryable: false, description: "The project has more references than export.max_references allows, so the export page would be too large for a browser (ADR 0090).", since: "1.0.0", deprecated: false, message_key: "error-EXP-502" },
            Self::ExportWriteFailed => Entry { id: "EXP-601", group: Group::Exp, class: Class::External, severity: Severity::Error, retryable: false, description: "The export file could not be written.", since: "0.1.0", deprecated: false, message_key: "error-EXP-601" },
            Self::AnnotationTargetNotFound => Entry { id: "ANN-101", group: Group::Ann, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The symbol an annotation is meant for is not in the newest snapshot of the project.", since: "0.1.0", deprecated: false, message_key: "error-ANN-101" },
            Self::AnnotationTextTooLong => Entry { id: "ANN-102", group: Group::Ann, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The text or the title of an annotation is longer than the configured limit.", since: "0.1.0", deprecated: false, message_key: "error-ANN-102" },
            Self::AnnotationInvalid => Entry { id: "ANN-103", group: Group::Ann, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The fields of an annotation do not fit its kind (for example a due date on a note), or a required text or title is missing or empty.", since: "0.1.0", deprecated: false, message_key: "error-ANN-103" },
            Self::AnnotationAssigneeTooLong => Entry { id: "ANN-104", group: Group::Ann, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The assignee of a task is longer than the configured limit.", since: "0.1.0", deprecated: false, message_key: "error-ANN-104" },
            Self::AnnotationTargetTooLong => Entry { id: "ANN-105", group: Group::Ann, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The qualified name or a parameter type of the symbol of an annotation is longer than the configured limit, or the symbol has more parameter types than allowed.", since: "0.1.0", deprecated: false, message_key: "error-ANN-105" },
            Self::AnnotationNotFound => Entry { id: "ANN-201", group: Group::Ann, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "No annotation with this id exists.", since: "0.1.0", deprecated: false, message_key: "error-ANN-201" },
            Self::AlertNotFound => Entry { id: "ANN-202", group: Group::Ann, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "No alert with this id exists.", since: "0.1.0", deprecated: false, message_key: "error-ANN-202" },
            Self::CriticalAlreadyMarked => Entry { id: "ANN-301", group: Group::Ann, class: Class::Conflict, severity: Severity::Error, retryable: false, description: "The symbol already has a critical mark; a symbol has at most one.", since: "0.1.0", deprecated: false, message_key: "error-ANN-301" },
            Self::ComparisonOrderInvalid => Entry { id: "CMP-101", group: Group::Cmp, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "The base of a comparison is not an older snapshot than its target; the base is the older scan, the target the newer one (ADR 0097).", since: "1.1.0", deprecated: false, message_key: "error-CMP-101" },
            Self::SnapshotNotFound => Entry { id: "CMP-201", group: Group::Cmp, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "A snapshot of the comparison does not exist or retention has removed it; only the retained scans of the project can be compared, and a project with one scan has nothing to compare (ADR 0097).", since: "1.1.0", deprecated: false, message_key: "error-CMP-201" },
            Self::NamingRulesDiffer => Entry { id: "CMP-301", group: Group::Cmp, class: Class::Conflict, severity: Severity::Error, retryable: true, description: "The two snapshots were scanned with different naming rules, so their symbols cannot be matched by name; a full scan of the project writes a snapshot with the current rules and the comparison can be repeated (ADR 0097).", since: "1.1.0", deprecated: false, message_key: "error-CMP-301" },
            Self::ApiUnreachable => Entry { id: "UI-201", group: Group::Ui, class: Class::NotFound, severity: Severity::Error, retryable: false, description: "The UI cannot reach the local server.", since: "0.1.0", deprecated: false, message_key: "error-UI-201" },
            Self::UnexpectedUiError => Entry { id: "UI-901", group: Group::Ui, class: Class::Internal, severity: Severity::Error, retryable: false, description: "An uncaught exception was converted at a feature boundary (bug).", since: "0.1.0", deprecated: false, message_key: "error-UI-901" },
            Self::LiteralFound => Entry { id: "CHK-101", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A literal outside the allowed exceptions was found.", since: "0.1.0", deprecated: false, message_key: "error-CHK-101" },
            Self::DuplicateBlock => Entry { id: "CHK-102", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A code block duplicates existing code.", since: "0.1.0", deprecated: false, message_key: "error-CHK-102" },
            Self::LayerViolation => Entry { id: "CHK-103", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A dependency points against the allowed direction.", since: "0.1.0", deprecated: false, message_key: "error-CHK-103" },
            Self::FunctionTooLong => Entry { id: "CHK-104", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A function exceeds the configured length.", since: "0.1.0", deprecated: false, message_key: "error-CHK-104" },
            Self::ComplexityTooHigh => Entry { id: "CHK-105", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A function exceeds the configured cognitive complexity.", since: "0.1.0", deprecated: false, message_key: "error-CHK-105" },
            Self::TooManyParameters => Entry { id: "CHK-106", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "A function has more parameters than the configured maximum.", since: "0.9.0", deprecated: false, message_key: "error-CHK-106" },
            Self::RuleViolation => Entry { id: "CHK-107", group: Group::Chk, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "Code breaks an architecture rule of the project.", since: "1.1.0", deprecated: false, message_key: "error-CHK-107" },
            Self::JobNotCancellable => Entry { id: "JOB-101", group: Group::Job, class: Class::InvalidInput, severity: Severity::Error, retryable: false, description: "There is no such job, it has ended already or its program cannot be stopped from here.", since: "1.1.0", deprecated: false, message_key: "error-JOB-101" },
            Self::JobCancelled => Entry { id: "JOB-102", group: Group::Job, class: Class::InvalidInput, severity: Severity::Info, retryable: true, description: "A statistics query or an export was cancelled from the list of background jobs; nothing was returned (ADR 0123).", since: "1.1.0", deprecated: false, message_key: "error-JOB-102" },
        }
    }

    /// Looks a code up by its id such as `SRC-201`.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "APP-201" => Some(Self::DataDirUnavailable),
            "APP-202" => Some(Self::LaunchFileUnavailable),
            "APP-301" => Some(Self::InstanceAlreadyRunning),
            "APP-901" => Some(Self::UnexpectedInternalError),
            "APP-601" => Some(Self::BrowserStartFailed),
            "APP-602" => Some(Self::LanguagePacksUnavailable),
            "APP-603" => Some(Self::TrayStartFailed),
            "APP-604" => Some(Self::ConfirmWindowFailed),
            "APP-605" => Some(Self::ProjectFileOpenFailed),
            "APP-606" => Some(Self::LogFolderOpenFailed),
            "APP-607" => Some(Self::LogFileUnavailable),
            "CFG-101" => Some(Self::ConfigInvalidValue),
            "CFG-102" => Some(Self::ConfigParseFailed),
            "CFG-103" => Some(Self::ConfigUnknownKey),
            "CFG-104" => Some(Self::ProjectFileNotWritable),
            "CFG-105" => Some(Self::Level2SwitchOff),
            "CFG-106" => Some(Self::ProjectFileChanged),
            "CFG-107" => Some(Self::BridgeRuleTooWide),
            "CFG-108" => Some(Self::BaselineNotWritable),
            "PRJ-101" => Some(Self::ProjectSourceInvalid),
            "PRJ-102" => Some(Self::ProjectNameInvalid),
            "PRJ-103" => Some(Self::ProjectScopeInvalid),
            "PRJ-104" => Some(Self::ProjectRetentionInvalid),
            "PRJ-201" => Some(Self::ProjectNotFound),
            "PRJ-301" => Some(Self::ProjectAlreadyRegistered),
            "PRJ-302" => Some(Self::SnapshotInProgress),
            "PRJ-303" => Some(Self::ScanCancelled),
            "PRJ-304" => Some(Self::CheckInProgress),
            "PRJ-501" => Some(Self::TooManyScans),
            "PRJ-502" => Some(Self::ScanReportNotStored),
            "PRJ-503" => Some(Self::ScanMemoryLimit),
            "PRJ-504" => Some(Self::Level2NoLanguage),
            "SRC-201" => Some(Self::SourcePathNotFound),
            "SRC-202" => Some(Self::GitBranchNotFound),
            "SRC-401" => Some(Self::GitAuthRequired),
            "SRC-501" => Some(Self::SourceTooLarge),
            "SRC-601" => Some(Self::GitFetchFailed),
            "SRC-602" => Some(Self::WatcherFailed),
            "PRS-101" => Some(Self::FileEncodingUnsupported),
            "PRS-102" => Some(Self::FileUnreadable),
            "PRS-103" => Some(Self::FileSyntaxErrors),
            "PRS-201" => Some(Self::LanguagePackMissing),
            "PRS-301" => Some(Self::LanguagePackInvalid),
            "PRS-501" => Some(Self::ParseTimeout),
            "RES-101" => Some(Self::ScipIndexInvalid),
            "RES-201" => Some(Self::IndexerUnavailable),
            "RES-301" => Some(Self::AmbiguousReference),
            "RES-302" => Some(Self::ScipMappingTooLow),
            "RES-303" => Some(Self::ScipTooManyCreatedSymbols),
            "RES-304" => Some(Self::NameTooCommon),
            "RES-501" => Some(Self::ScipIndexTooLarge),
            "RES-502" => Some(Self::IndexerTimeout),
            "RES-503" => Some(Self::IndexerOutputTooLarge),
            "RES-504" => Some(Self::IndexerMemoryLimit),
            "RES-601" => Some(Self::IndexerFailed),
            "IDX-301" => Some(Self::ReadModelStale),
            "STO-301" => Some(Self::SchemaMigrationFailed),
            "STO-302" => Some(Self::TransactionConflict),
            "STO-501" => Some(Self::DiskFull),
            "STO-502" => Some(Self::NotEnoughSpaceToCompact),
            "STO-601" => Some(Self::DatabaseFailed),
            "STO-901" => Some(Self::StoredDataInvalid),
            "SEC-201" => Some(Self::CredentialNotFound),
            "SEC-202" => Some(Self::CredentialDamaged),
            "SEC-301" => Some(Self::IndexerNotConfirmed),
            "SEC-401" => Some(Self::CredentialRejected),
            "SEC-402" => Some(Self::KeystoreAccessDenied),
            "SEC-403" => Some(Self::IndexerNotPermitted),
            "SEC-601" => Some(Self::KeystoreUnavailable),
            "SEC-901" => Some(Self::MemoryLockFailed),
            "NET-501" => Some(Self::RequestTimeout),
            "NET-502" => Some(Self::RateLimited),
            "NET-601" => Some(Self::OauthFlowFailed),
            "AUTH-401" => Some(Self::PermissionDenied),
            "API-101" => Some(Self::RequestInvalid),
            "API-102" => Some(Self::BindAddressNotLocal),
            "API-201" => Some(Self::CommandNotFound),
            "API-301" => Some(Self::ServerBindFailed),
            "API-401" => Some(Self::TokenMissingOrInvalid),
            "API-402" => Some(Self::HostOrOriginRejected),
            "API-403" => Some(Self::LaunchCodeInvalid),
            "API-501" => Some(Self::RequestTooLarge),
            "API-502" => Some(Self::ServerBusy),
            "API-503" => Some(Self::RequestTimedOut),
            "API-504" => Some(Self::ConfirmWindowRateLimited),
            "API-601" => Some(Self::ServerNotReachable),
            "MCP-101" => Some(Self::ToolArgumentsInvalid),
            "MCP-201" => Some(Self::ProjectNotRegistered),
            "MCP-202" => Some(Self::SymbolNotFound),
            "MCP-203" => Some(Self::ProjectNotScanned),
            "MCP-204" => Some(Self::McpSwitchedOff),
            "MCP-501" => Some(Self::ResponseLimitExceeded),
            "CLI-101" => Some(Self::CliArgumentsInvalid),
            "CLI-102" => Some(Self::WatchNeedsFolder),
            "CLI-103" => Some(Self::SecretInputInvalid),
            "I18N-201" => Some(Self::MessageKeyMissing),
            "EXP-201" => Some(Self::ExportBundleMissing),
            "EXP-501" => Some(Self::ExportRunning),
            "EXP-502" => Some(Self::ExportTooLarge),
            "EXP-601" => Some(Self::ExportWriteFailed),
            "ANN-101" => Some(Self::AnnotationTargetNotFound),
            "ANN-102" => Some(Self::AnnotationTextTooLong),
            "ANN-103" => Some(Self::AnnotationInvalid),
            "ANN-104" => Some(Self::AnnotationAssigneeTooLong),
            "ANN-105" => Some(Self::AnnotationTargetTooLong),
            "ANN-201" => Some(Self::AnnotationNotFound),
            "ANN-202" => Some(Self::AlertNotFound),
            "ANN-301" => Some(Self::CriticalAlreadyMarked),
            "CMP-101" => Some(Self::ComparisonOrderInvalid),
            "CMP-201" => Some(Self::SnapshotNotFound),
            "CMP-301" => Some(Self::NamingRulesDiffer),
            "UI-201" => Some(Self::ApiUnreachable),
            "UI-901" => Some(Self::UnexpectedUiError),
            "CHK-101" => Some(Self::LiteralFound),
            "CHK-102" => Some(Self::DuplicateBlock),
            "CHK-103" => Some(Self::LayerViolation),
            "CHK-104" => Some(Self::FunctionTooLong),
            "CHK-105" => Some(Self::ComplexityTooHigh),
            "CHK-106" => Some(Self::TooManyParameters),
            "CHK-107" => Some(Self::RuleViolation),
            "JOB-101" => Some(Self::JobNotCancellable),
            "JOB-102" => Some(Self::JobCancelled),
            _ => None,
        }
    }
}
