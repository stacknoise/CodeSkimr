//! The ports: traits that the driven adapters implement (blueprint section 4.1).
//!
//! Every port is synchronous and object safe, except `CredentialStore`: its loan method takes a
//! closure (blueprint 12.3), so adapters and the composition root use it through generics.
//! Adapters that do I/O or CPU work decide themselves how to run it (Tokio, Rayon); the
//! application layer only sees finished results.

mod agent_explanations;
mod ai;
mod analysis;
mod annotations;
mod architecture;
mod autostart;
mod bridges;
mod browse;
mod catalog;
mod clock;
mod code_map;
mod compare;
mod confirmation;
mod consent;
mod container;
mod credentials;
mod digest;
mod editor_keys;
mod explain_answers;
mod flow;
mod freshness;
mod git_history;
mod groups;
mod highlight;
mod hotspots;
mod indexer;
mod instructions;
mod jobs;
mod keys;
mod level2;
mod mcp_log;
mod mcp_tools;
mod memory;
mod mentions;
mod new_findings;
mod outline;
mod pattern_languages;
mod project_login;
mod query;
mod references;
mod release;
mod report;
mod rescan;
mod retention;
mod review;
mod scan_lock;
mod scope;
mod signature_languages;
mod similarity;
mod source;
mod states;
mod statistics;
mod storage;
mod test_reach;
mod tools;
mod usages;
mod version;
mod work;
mod work_plans;
mod work_remote;
mod work_scanner;

pub use agent_explanations::{
    AgentExplanation, AgentExplanationSettings, AgentExplanationStore, AgentExplanationToKeep,
    AgentExplanations, Candidate, CandidatePage, CandidateQuery, ExplanationState, KeepOutcome,
    StateCounts, SymbolTarget,
};
pub use ai::{
    AiAnswer, AiExplainer, AiOutput, AiProvider, AiRequest, AiSubject, AnswerLanguage, DetailLevel,
    ExplainAi, ReviewFocus,
};
pub use analysis::{
    AnalyzeRequest, FileAnalyzer, FileFacts, MetricsCalculator, PendingReference, Reach, Receiver,
    ReferenceResolver, Resolution, SnippetFingerprinter, StartingFolders, SymbolFingerprints,
    SymbolHash, WorkspaceCrate,
};
pub use annotations::{
    AlertDismissal, AlertFilter, AlertPurge, AlertRaise, AnnotationCreation, AnnotationFilter,
    AnnotationStore, AnnotationUpdate,
};
pub use architecture::{ArchitectureSettings, FileText, ProjectFileText, RepoFileAdoption};
pub use autostart::Autostart;
pub use bridges::{BridgeSymbols, StoredSymbol};
pub use browse::{BrowsedFolder, BrowsedLanguage, FolderBrowser, GitBrowser};
pub use catalog::{
    Compaction, DatabaseInfo, DatabaseSizes, DatabaseState, FreeSpace, LanguageShare,
    ProjectCatalog, ProjectOverview, SpaceUse, SyntaxErrorFile, SyntaxErrorSymbol,
};
pub use clock::Clock;
pub use code_map::{CodeMapRead, CodeMapRows, MapFile};
pub use compare::ComparisonSource;
pub use confirmation::{ConfirmationWindow, Level2Coverage, Level2Switch, WindowOutcome};
pub use consent::{
    ConsentGrant, ConsentRecord, ConsentStore, ContainerChoice, ContainerGrant, RunPermit,
};
pub use container::{
    ContainerEngine, CopyIn, CopyOut, EngineExit, EngineFailure, EngineKind, Injected,
    RUN_OUTPUT_FOLDER, RUN_PROJECT_FOLDER,
};
pub use credentials::{AuthError, Credential, CredentialStore, FIELD_SEPARATOR, LockedSecret};
pub use digest::ContentDigest;
pub use editor_keys::{
    EditorKeyDigest, EditorKeyId, EditorKeyInfo, EditorKeyStore, EditorKind, LiveEditorKey,
    NewEditorKey, PairingStarter, PairingState, StartedPairing,
};
pub use explain_answers::{
    AnswerHit, AnswerQuery, AnswerToKeep, EXPLAIN_ANSWER_MAX_CHARS,
    EXPLAIN_ANSWERS_MAX_PER_PROJECT, EXPLAIN_SEARCH_MAX_CHARS, EXPLAIN_SEARCH_MAX_HITS,
    EXPLAIN_SEARCH_MAX_WORDS, EXPLAIN_SEARCH_SNIPPET_WORDS, EXPLAIN_SNIPPET_CLOSE,
    EXPLAIN_SNIPPET_OPEN, ExplainAnswerStore, KeptAnswers, KeptExplanation,
};
pub use flow::FlowReader;
pub use freshness::{Freshness, ProjectFreshness};
pub use git_history::{
    GitBlameReader, GitCommitChanges, GitHistoryReader, GitHistoryStore, HistoryRead,
};
pub use groups::{GroupList, ProjectGroup, ProjectGroups, SubFolders, SubProjectRequest};
pub use highlight::{Coloured, SyntaxHighlighter, TokenClass, TokenSpan};
pub use hotspots::{FileHistory, FilePoint, HotFiles, HotspotFile, Hotspots, ScanChange};
pub use indexer::{
    ContainerPlan, ImportLimits, IndexArtifact, IndexJob, IndexLimits, IndexRunner, IndexerSpec,
    IndexerStatus, PLACEHOLDER_CONFIG, PLACEHOLDER_FILES, PLACEHOLDER_OUTPUT, PLACEHOLDER_PACKAGE,
    PLACEHOLDER_PROJECT, PLACEHOLDER_PROXY_HOST, PLACEHOLDER_PROXY_PORT, PLACEHOLDER_SCRIPT,
    PLACEHOLDER_SEPARATOR, ToolIssue, ToolProblem, ToolSeen, ToolSpec, matches_project_file,
};
pub use instructions::{
    Changed, DecidedInstruction, Decision, DecisionResult, InstructionCreation,
    InstructionSettings, InstructionStore, ProposalPut, Replacement, StoreLimits, TextRedactor,
};
pub use jobs::{JobEnd, JobLimits, JobProgress, JobRegister, JobRow, JobStart};
pub use keys::{KeyEntry, KeyKind, KeySearch, ProjectKeys};
pub use level2::{ImportRequest, Imported, ReferenceImporter};
pub use mcp_log::{
    McpAnswer, McpAnswers, McpCall, McpCallRow, McpLog, McpLogChoices, McpLogColumn, McpLogFilter,
    McpLogKeepSource, McpLogLevel, McpLogLimits, McpLogSort, McpLogStats, McpObserver, McpState,
    McpTransport,
};
pub use mcp_tools::{McpToolSettings, OlderToolSwitches, ToolSwitches};
pub use memory::{MemoryGauge, MemoryLimit, MemoryWatch};
pub use mentions::{Mention, MentionLimits, Mentions, NameMentions};
pub use new_findings::{FindingPlace, NewFindings};
pub use outline::{CodeOutline, MemberRow, OutlineNode};
pub use pattern_languages::{FixedPatternLanguages, PatternLanguages};
pub use project_login::ProjectLogins;
pub use query::{
    CodeIndex, CodeSpan, FileHit, MemberRef, ScanEntry, SearchHit, StepTime, SymbolDetail,
    SymbolKey, TypeFocus, TypeNeighbour,
};
pub use references::{
    FileEdge, FileOwner, ReferencePlace, ReferencePlaces, ReferenceSite, ReferenceSites,
};
pub use release::ReleaseStore;
pub use report::{
    LanguageLine, LanguageOutcome, LastScan, Level2Report, ReportWrite, ScanReport, ScanReportStore,
};
pub use rescan::{LeftOut, PathsReport, ProjectScanner, Rescanned, SkippedFile};
pub use retention::RetentionStore;
pub use review::{
    FileHashes, ItemChange, NewReview, ReviewCounts, ReviewDetail, ReviewObjections, ReviewStore,
    ScopeChange,
};
pub use scan_lock::{ScanLockGuard, ScanLocks};
pub use scope::{FolderLister, ListedFile, ScopeStore};
pub use signature_languages::{FixedSignatureLanguages, SignatureLanguages, SignatureRules};
pub use similarity::{PlacedFingerprints, SimilarHit, SimilarQuery, SimilarityIndex};
pub use source::{
    BaseScan, DiscoveredFile, Excerpt, FetchedSource, FileDiscovery, SourceAtCommit, SourceHold,
    SourceProvider, SourceRoot, SourceRoots, SourceText, SubPlacement,
};
pub use states::{SameName, SymbolState, SymbolStates};
pub use statistics::{
    CodeStatistics, LanguageReferences, RankedRows, RankingRequest, StatisticsSetup,
    StatisticsSummary, UnusedCounts,
};
pub use storage::{
    Confirmation, Confirmed, CrateRoot, Level2Replacement, PreviousIndex, PreviousState,
    ProjectRemoval, ProjectRepository, ScanWarning, SnapshotData, SnapshotStore, StoredNames,
    StoredReferences, WarningDetail,
};
pub use test_reach::{
    ReachColumn, ReachFilter, ReachSort, ReachTotals, TestHit, TestReachIndex, UnreachedSymbols,
    UntestedPage, UntestedQuery, UntestedRow,
};
pub use tools::{
    ProjectToolCheck, RequirementReader, RequirementValue, ToolCatalog, ToolPlan, ToolReportStore,
    ToolRequirement,
};
pub use usages::{
    DependencyEdge, DependencyPage, DependencyQuery, ImpactPage, ImpactedSymbol, SymbolLabel,
    UsageEntry, UsageIndex, UsagePage,
};
pub use version::ToolVersion;
pub use work::{WorkNotable, WorkNotables, WorkSignals, WorkStore};
pub use work_plans::{PlanDecision, PlanState, WorkPlan, WorkPlans};
pub use work_remote::{FetchLimits, FetchTarget, ForkPoint, ListLimits, RemoteTip, WorkRemote};
pub use work_scanner::WorkScanner;
