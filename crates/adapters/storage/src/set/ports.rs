//! The ports on the set of project files: every call goes to the file of the project it names
//! (ADR 0095).

use std::sync::Arc;

use codeskimr_application::conventions::{
    CheckDataStore, ConventionFigures, ConventionStore, DataRow, FileCheckData, HashedFile,
};
use codeskimr_application::drift::{DriftFigures, DriftHistory, DriftPoint, DriftStore};
use codeskimr_application::error::CodedError;
use codeskimr_application::ids::{project_of_raw, project_of_snapshot};
use codeskimr_application::ports::{
    AgentExplanation, AgentExplanationStore, AgentExplanationToKeep, AiAnswer, AlertDismissal,
    AlertFilter, AlertPurge, AlertRaise, AnnotationCreation, AnnotationFilter, AnnotationStore,
    AnnotationUpdate, AnswerHit, AnswerQuery, AnswerToKeep, BridgeSymbols, CandidatePage,
    CandidateQuery, Changed, CodeIndex, CodeMapRead, CodeMapRows, CodeOutline, CodeSpan,
    CodeStatistics, Compaction, ComparisonSource, Confirmation, Confirmed, ConsentGrant,
    ConsentRecord, ConsentStore, ContainerChoice, ContainerGrant, CrateRoot, DatabaseSizes,
    Decision, DependencyPage, DependencyQuery, ExplainAnswerStore, FileEdge, FileHashes,
    FileHistory, FileHit, FileOwner, FilePoint, FindingPlace, FreeSpace, GitHistoryStore, Hotspots,
    ImpactPage, InstructionCreation, InstructionStore, ItemChange, KeepOutcome, KeptAnswers,
    KeptExplanation, LanguageShare, Level2Replacement, MemberRow, NewFindings, NewReview,
    OutlineNode, PendingReference, PlacedFingerprints, PreviousIndex, PreviousState,
    ProjectCatalog, ProjectOverview, ProjectRepository, ProposalPut, RankedRows, RankingRequest,
    ReferencePlace, ReferencePlaces, ReferenceSite, ReferenceSites, ReleaseStore, Replacement,
    ReportWrite, RetentionStore, ReviewCounts, ReviewDetail, ReviewObjections, ReviewStore,
    SameName, ScanChange, ScanEntry, ScanReport, ScanReportStore, ScopeChange, ScopeStore,
    SearchHit, SimilarHit, SimilarQuery, SimilarityIndex, SnapshotData, SnapshotStore,
    StatisticsSetup, StatisticsSummary, StoredNames, StoredReferences, StoredSymbol, SymbolDetail,
    SymbolKey, SymbolLabel, SymbolState, SymbolStates, SymbolTarget, SyntaxErrorFile, TestHit,
    TestReachIndex, ToolReportStore, TypeFocus, UntestedPage, UntestedQuery, UnusedCounts,
    UsageIndex, UsagePage, WorkStore,
};
use codeskimr_application::stage::PersistStep;
use codeskimr_domain::{
    AcceptedLoss, Alert, AlertId, Annotation, AnnotationId, CommitHash, ContentHash, CrateUses,
    FileId, Fingerprints, GitCommitRead, GitHistoryCounts, GitHistorySettings, GitTicketSettings,
    Instruction, InstructionId, ItemTarget, LanguageId, Layer, LayerEdge, LayerName, MetricFact,
    NamespaceFiles, NamespaceGraph, Objection, ProbableEdge, Project, ProjectId, Proposal,
    QualifiedName, RankingQuery, Reference, RelativePath, Release, ReleaseName, ReleaseNote,
    Review, ReviewId, ScanOrigin, ScanRefs, Scope, Snapshot, SnapshotId, SourceFile, StoredCommit,
    StoredFileCommit, StoredTicket, Symbol, SymbolBaseline, SymbolFact, SymbolFacts, SymbolId,
    SymbolName, SymbolPair, TaskSource, Timestamp, ToolReport, UsageQuery, Work, WorkId, WorkKind,
    WorkName, WorkPhase, WorkTask,
};

use super::SqliteStore;
use super::consts::LOG_PROJECT_SKIPPED;
use crate::error::StorageError;
use crate::store::ProjectDb;

impl SqliteStore {
    /// The file of a project.
    fn of_project(&self, project: ProjectId) -> Result<Arc<ProjectDb>, CodedError> {
        self.db(project).map_err(CodedError::from)
    }

    /// Deletes every base scan of `project` (ADR 0305) and returns how many there were. The rows go
    /// in the background, like those of a deleted snapshot; the history stays as it is.
    ///
    /// # Errors
    /// A coded failure of the `STO` group, `PRJ-201` for an unknown project.
    pub fn delete_base_scans(&self, project: ProjectId) -> Result<u32, CodedError> {
        let db = self.of_project(project)?;
        let hidden = db.expire_all_base_snapshots(project)?;
        self.sweeps.start(db, project);
        Ok(hidden)
    }

    /// The file that holds a snapshot.
    fn of_snapshot(&self, snapshot: SnapshotId) -> Result<Arc<ProjectDb>, CodedError> {
        self.of_project(project_of_snapshot(snapshot))
    }

    /// The file that holds an annotation.
    fn of_annotation(&self, annotation: AnnotationId) -> Result<Arc<ProjectDb>, CodedError> {
        self.of_project(project_of_raw(annotation.get()))
    }

    /// The file that holds an alert.
    fn of_alert(&self, alert: AlertId) -> Result<Arc<ProjectDb>, CodedError> {
        self.of_project(project_of_raw(alert.get()))
    }
}

/// Implements methods of a port that only hand the call on to the file their first argument
/// names: `$file` finds the file from the argument.
macro_rules! forward {
    ($port:ident via $file:ident: $(fn $name:ident(&self, $key:ident: $kty:ty $(, $arg:ident: $aty:ty)* $(,)?) -> $ret:ty;)+) => {
        $(
            fn $name(&self, $key: $kty $(, $arg: $aty)*) -> $ret {
                $port::$name(&*self.$file($key)?, $key $(, $arg)*)
            }
        )+
    };
}

impl ProjectRepository for SqliteStore {
    forward! { ProjectRepository via of_project:
        fn project(&self, id: ProjectId) -> Result<Project, CodedError>;
        fn scope(&self, id: ProjectId) -> Result<Scope, CodedError>;
        fn latest_files(&self, id: ProjectId) -> Result<Vec<SourceFile>, CodedError>;
        fn latest_index(&self, id: ProjectId) -> Result<PreviousIndex, CodedError>;
        fn latest_state(&self, id: ProjectId) -> Result<PreviousState, CodedError>;
        fn latest_head(&self, id: ProjectId) -> Result<PreviousState, CodedError>;
        fn latest_naming_rules(&self, id: ProjectId) -> Result<Option<String>, CodedError>;
        fn latest_program_version(&self, id: ProjectId) -> Result<Option<String>, CodedError>;
    }

    fn project_for_removal(&self, id: ProjectId) -> Result<Project, CodedError> {
        let db = self.db_any(id).map_err(CodedError::from)?;
        ProjectRepository::project_for_removal(&*db, id)
    }

    forward! { ProjectRepository via of_snapshot:
        fn snapshot_symbols(&self, snapshot: SnapshotId) -> Result<Vec<Symbol>, CodedError>;
        fn stored_references(&self, snapshot: SnapshotId, which: StoredReferences<'_>) -> Result<Vec<Reference>, CodedError>;
        fn verified_files(&self, snapshot: SnapshotId) -> Result<Vec<FileId>, CodedError>;
        fn reference_pairs(&self, snapshot: SnapshotId, files: &[FileId], without: &[SymbolId]) -> Result<Vec<SymbolPair>, CodedError>;
        fn stored_names(&self, snapshot: SnapshotId, which: StoredNames<'_>) -> Result<Vec<PendingReference>, CodedError>;
    }
}

impl SnapshotStore for SqliteStore {
    fn persist(&self, data: SnapshotData) -> Result<Snapshot, CodedError> {
        let project = data.snapshot.project;
        let db = self.of_project(project)?;
        let stored = SnapshotStore::persist(&*db, data)?;
        self.sweeps.start(db, project);
        Ok(stored)
    }

    fn persist_with_steps(
        &self,
        data: SnapshotData,
        step: &dyn Fn(PersistStep),
    ) -> Result<Snapshot, CodedError> {
        let project = data.snapshot.project;
        let db = self.of_project(project)?;
        let stored = SnapshotStore::persist_with_steps(&*db, data, step)?;
        self.sweeps.start(db, project);
        Ok(stored)
    }

    fn replace_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
        let db = self.of_snapshot(replacement.snapshot)?;
        SnapshotStore::replace_level2(&*db, replacement)
    }

    fn extend_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
        let db = self.of_snapshot(replacement.snapshot)?;
        SnapshotStore::extend_level2(&*db, replacement)
    }

    fn ambiguous_places_of(&self, snapshot: SnapshotId) -> Result<Option<u64>, CodedError> {
        SnapshotStore::ambiguous_places_of(&*self.of_snapshot(snapshot)?, snapshot)
    }

    fn confirm(&self, scan: &Confirmation) -> Result<Option<Confirmed>, CodedError> {
        let db = self.of_project(scan.project)?;
        let confirmed = SnapshotStore::confirm(&*db, scan)?;
        self.sweeps.start(db, scan.project);
        Ok(confirmed)
    }

    fn label_origin(&self, snapshot: SnapshotId, origin: ScanOrigin) -> Result<(), CodedError> {
        SnapshotStore::label_origin(&*self.of_snapshot(snapshot)?, snapshot, origin)
    }

    fn label_scan(&self, snapshot: SnapshotId, refs: &ScanRefs) -> Result<(), CodedError> {
        SnapshotStore::label_scan(&*self.of_snapshot(snapshot)?, snapshot, refs)
    }

    fn next_free_ids(&self, project: ProjectId) -> Result<(u64, u64), CodedError> {
        SnapshotStore::next_free_ids(&*self.of_project(project)?, project)
    }

    fn save_crate_roots(
        &self,
        snapshot: SnapshotId,
        roots: &[CrateRoot],
    ) -> Result<(), CodedError> {
        self.of_snapshot(snapshot)?
            .save_crate_roots(snapshot, roots)
    }
}

impl CodeIndex for SqliteStore {
    forward! { CodeIndex via of_project:
        fn latest_snapshot(&self, project: ProjectId) -> Result<Option<Snapshot>, CodedError>;
        fn scan_history(&self, project: ProjectId) -> Result<Vec<ScanEntry>, CodedError>;
    }

    forward! { CodeIndex via of_snapshot:
        fn search(&self, snapshot: SnapshotId, query: &str, limit: u32) -> Result<Vec<SearchHit>, CodedError>;
        fn symbol(&self, snapshot: SnapshotId, key: &SymbolKey) -> Result<Option<SymbolDetail>, CodedError>;
        fn symbol_card(&self, snapshot: SnapshotId, id: SymbolId) -> Result<Option<SymbolDetail>, CodedError>;
        fn symbol_start_lines(&self, snapshot: SnapshotId, ids: &[SymbolId]) -> Result<std::collections::HashMap<SymbolId, u32>, CodedError>;
        fn symbols_by_name(&self, snapshot: SnapshotId, names: &[QualifiedName]) -> Result<std::collections::HashMap<String, (SymbolId, codeskimr_domain::SymbolKind)>, CodedError>;
        fn search_files(&self, snapshot: SnapshotId, query: &str, limit: u32) -> Result<Vec<FileHit>, CodedError>;
        fn code_spans(&self, snapshot: SnapshotId, path: &RelativePath, lines: (u32, u32)) -> Result<Vec<CodeSpan>, CodedError>;
        fn file_in_snapshot(&self, snapshot: SnapshotId, path: &RelativePath) -> Result<bool, CodedError>;
        fn language_files(&self, snapshot: SnapshotId, language: &LanguageId) -> Result<std::collections::BTreeSet<String>, CodedError>;
        fn file_hash(&self, snapshot: SnapshotId, path: &RelativePath) -> Result<Option<ContentHash>, CodedError>;
        fn file_symbols(&self, snapshot: SnapshotId, path: &RelativePath) -> Result<Vec<Symbol>, CodedError>;
        fn symbols_named(&self, snapshot: SnapshotId, name: &QualifiedName, limit: u32) -> Result<Vec<(Symbol, RelativePath)>, CodedError>;
        fn files_ending_with(&self, snapshot: SnapshotId, tail: &str, ignore_case: bool, limit: u32) -> Result<Vec<RelativePath>, CodedError>;
        fn layer_edges(&self, snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError>;
        fn crate_uses(&self, snapshot: SnapshotId) -> Result<Vec<CrateUses>, CodedError>;
        fn probable_layer_edges(&self, snapshot: SnapshotId, layers: &[Layer]) -> Result<Vec<ProbableEdge>, CodedError>;
        fn layer_breakers(&self, snapshot: SnapshotId, pairs: &[(LayerName, LayerName)], candidates: &[SymbolId]) -> Result<Vec<SymbolId>, CodedError>;
        fn snapshot_languages(&self, snapshot: SnapshotId) -> Result<Vec<LanguageShare>, CodedError>;
        fn namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;
        fn namespace_files(&self, snapshot: SnapshotId, names: &[String]) -> Result<Vec<NamespaceFiles>, CodedError>;
        fn possible_namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;
        fn type_focus(&self, snapshot: SnapshotId, symbol: SymbolId) -> Result<Option<TypeFocus>, CodedError>;
    }
}

impl CodeOutline for SqliteStore {
    forward! { CodeOutline via of_snapshot:
        fn outline(&self, snapshot: SnapshotId) -> Result<Vec<OutlineNode>, CodedError>;
        fn member_rows(&self, snapshot: SnapshotId, symbol: SymbolId) -> Result<Vec<MemberRow>, CodedError>;
    }
}

impl BridgeSymbols for SqliteStore {
    forward! { BridgeSymbols via of_snapshot:
        fn bridge_symbols(&self, snapshot: SnapshotId) -> Result<Vec<StoredSymbol>, CodedError>;
    }
}

impl UsageIndex for SqliteStore {
    forward! { UsageIndex via of_snapshot:
        fn usages(&self, snapshot: SnapshotId, query: &UsageQuery, limit: u32) -> Result<UsagePage, CodedError>;
        fn impact(&self, snapshot: SnapshotId, symbol: SymbolId, depth: u32, limit: u32) -> Result<ImpactPage, CodedError>;
        fn dependencies(&self, snapshot: SnapshotId, query: &DependencyQuery, limit: u32) -> Result<DependencyPage, CodedError>;
        fn containers_at(&self, snapshot: SnapshotId, lines: &[(RelativePath, u32)]) -> Result<Vec<Option<SymbolLabel>>, CodedError>;
    }
}

impl SimilarityIndex for SqliteStore {
    forward! { SimilarityIndex via of_snapshot:
        fn fingerprints_of(&self, snapshot: SnapshotId, symbol: SymbolId) -> Result<Option<Fingerprints>, CodedError>;
        fn similar(&self, snapshot: SnapshotId, query: &SimilarQuery<'_>) -> Result<Vec<SimilarHit>, CodedError>;
        fn similar_each(&self, snapshot: SnapshotId, queries: &[SimilarQuery<'_>]) -> Result<Vec<Vec<SimilarHit>>, CodedError>;
        fn fingerprinted_files(&self, snapshot: SnapshotId) -> Result<Option<Vec<(RelativePath, LanguageId)>>, CodedError>;
        fn snapshot_fingerprints(&self, snapshot: SnapshotId) -> Result<Option<Vec<PlacedFingerprints>>, CodedError>;
    }
}

impl ReferenceSites for SqliteStore {
    forward! { ReferenceSites via of_snapshot:
        fn references_from(&self, snapshot: SnapshotId, files: &[RelativePath]) -> Result<Vec<ReferenceSite>, CodedError>;
        fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;
    }
}

impl ReferencePlaces for SqliteStore {
    forward! { ReferencePlaces via of_snapshot:
        fn for_each_reference(&self, snapshot: SnapshotId, visit: &mut dyn FnMut(ReferencePlace)) -> Result<(), CodedError>;
        fn for_each_uncertain_reference(&self, snapshot: SnapshotId, visit: &mut dyn FnMut(ReferencePlace)) -> Result<(), CodedError>;
        fn for_each_ambiguous_reference(&self, snapshot: SnapshotId, visit: &mut dyn FnMut(ReferencePlace)) -> Result<(), CodedError>;
        fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;
        fn file_edges(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError>;
        fn file_links(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError>;
        fn file_owners(&self, snapshot: SnapshotId) -> Result<Vec<FileOwner>, CodedError>;
    }
}

impl SymbolStates for SqliteStore {
    forward! { SymbolStates via of_snapshot:
        fn states(&self, snapshot: SnapshotId, names: &[QualifiedName]) -> Result<Vec<SymbolState>, CodedError>;
        fn child_hashes(&self, snapshot: SnapshotId, name: &QualifiedName) -> Result<Vec<ContentHash>, CodedError>;
        fn remaining_references(&self, snapshot: SnapshotId, name: &QualifiedName, simple: &SymbolName) -> Result<u32, CodedError>;
        fn same_simple_name(&self, snapshot: SnapshotId, simple: &SymbolName) -> Result<Vec<SameName>, CodedError>;
    }
}

impl ComparisonSource for SqliteStore {
    forward! { ComparisonSource via of_snapshot:
        fn comparison_facts(&self, snapshot: SnapshotId) -> Result<Vec<SymbolFact>, CodedError>;
        fn metric_facts(&self, snapshot: SnapshotId) -> Result<Vec<MetricFact>, CodedError>;
        fn snapshot_naming_rules(&self, snapshot: SnapshotId) -> Result<Option<String>, CodedError>;
    }
}

impl CodeStatistics for SqliteStore {
    forward! { CodeStatistics via of_snapshot:
        fn symbol_facts(&self, snapshot: SnapshotId, setup: StatisticsSetup<'_>) -> Result<Vec<SymbolFacts>, CodedError>;
        fn file_facts(&self, snapshot: SnapshotId, path: &RelativePath, setup: StatisticsSetup<'_>) -> Result<Vec<SymbolFacts>, CodedError>;
        fn prepare(&self, snapshot: SnapshotId, setup: StatisticsSetup<'_>) -> Result<(), CodedError>;
        fn unused_facts(&self, snapshot: SnapshotId, query: &RankingQuery, setup: StatisticsSetup<'_>) -> Result<Vec<SymbolFacts>, CodedError>;
        fn unused_counts(&self, snapshot: SnapshotId, query: &RankingQuery, setup: StatisticsSetup<'_>) -> Result<UnusedCounts, CodedError>;
        fn summary(&self, snapshot: SnapshotId, query: &RankingQuery, setup: StatisticsSetup<'_>) -> Result<StatisticsSummary, CodedError>;
    }

    fn ranked(&self, request: &RankingRequest<'_>) -> Result<RankedRows, CodedError> {
        CodeStatistics::ranked(&*self.of_snapshot(request.snapshot)?, request)
    }
}

impl TestReachIndex for SqliteStore {
    forward! { TestReachIndex via of_snapshot:
        fn untested(&self, snapshot: SnapshotId, query: &UntestedQuery, setup: StatisticsSetup<'_>) -> Result<UntestedPage, CodedError>;
        fn unreached_ids(&self, snapshot: SnapshotId, setup: StatisticsSetup<'_>) -> Result<Option<Vec<SymbolId>>, CodedError>;
        fn tests_for(&self, snapshot: SnapshotId, symbol: SymbolId, ask: (bool, usize), setup: StatisticsSetup<'_>) -> Result<(usize, Vec<TestHit>), CodedError>;
    }
}

impl ConsentStore for SqliteStore {
    forward! { ConsentStore via of_project:
        fn consent(&self, project: ProjectId) -> Result<ConsentRecord, CodedError>;
    }

    fn store_consent(&self, grant: &ConsentGrant) -> Result<(), CodedError> {
        ConsentStore::store_consent(&*self.of_project(grant.project())?, grant)
    }

    fn container_choice(&self, project: ProjectId) -> Result<ContainerChoice, CodedError> {
        ConsentStore::container_choice(&*self.of_project(project)?, project)
    }

    fn store_container(&self, grant: &ContainerGrant) -> Result<(), CodedError> {
        ConsentStore::store_container(&*self.of_project(grant.project())?, grant)
    }
}

impl AgentExplanationStore for SqliteStore {
    fn candidates(&self, query: &CandidateQuery<'_>) -> Result<CandidatePage, CodedError> {
        AgentExplanationStore::candidates(&*self.of_project(query.project)?, query)
    }

    fn target(
        &self,
        snapshot: SnapshotId,
        symbol: u64,
    ) -> Result<Option<SymbolTarget>, CodedError> {
        AgentExplanationStore::target(&*self.of_snapshot(snapshot)?, snapshot, symbol)
    }

    fn keep(&self, keep: &AgentExplanationToKeep<'_>) -> Result<KeepOutcome, CodedError> {
        AgentExplanationStore::keep(&*self.of_project(keep.project)?, keep)
    }

    fn kept(
        &self,
        project: ProjectId,
        target: &SymbolTarget,
    ) -> Result<Option<AgentExplanation>, CodedError> {
        AgentExplanationStore::kept(&*self.of_project(project)?, project, target)
    }

    fn forget(&self, project: ProjectId, target: &SymbolTarget) -> Result<bool, CodedError> {
        AgentExplanationStore::forget(&*self.of_project(project)?, project, target)
    }

    fn count(&self, project: ProjectId) -> Result<u32, CodedError> {
        AgentExplanationStore::count(&*self.of_project(project)?, project)
    }
}

impl ExplainAnswerStore for SqliteStore {
    fn kept_answer(&self, project: ProjectId, key: &str) -> Result<Option<AiAnswer>, CodedError> {
        ExplainAnswerStore::kept_answer(&*self.of_project(project)?, project, key)
    }

    fn keep_answer(&self, keep: &AnswerToKeep<'_>) -> Result<(), CodedError> {
        ExplainAnswerStore::keep_answer(&*self.of_project(keep.project)?, keep)
    }

    fn search_answers(&self, query: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError> {
        ExplainAnswerStore::search_answers(&*self.of_project(query.project)?, query)
    }

    fn kept_explanations(&self, project: ProjectId) -> Result<Vec<KeptExplanation>, CodedError> {
        ExplainAnswerStore::kept_explanations(&*self.of_project(project)?, project)
    }

    fn count_answers(&self, project: ProjectId) -> Result<u32, CodedError> {
        ExplainAnswerStore::count_answers(&*self.of_project(project)?, project)
    }

    fn forget_answers(&self, project: ProjectId) -> Result<(), CodedError> {
        ExplainAnswerStore::forget_answers(&*self.of_project(project)?, project)
    }

    fn count_all_answers(&self) -> Result<KeptAnswers, CodedError> {
        let mut total = KeptAnswers::default();
        for entry in self.entries().map_err(CodedError::from)? {
            match self.db_any(entry.project) {
                Ok(db) => {
                    let kept = ExplainAnswerStore::count_all_answers(&*db)?;
                    total.answers = total.answers.saturating_add(kept.answers);
                }
                Err(error) => {
                    total.unreachable = total.unreachable.saturating_add(1);
                    tracing::warn!(
                        event = LOG_PROJECT_SKIPPED,
                        project = entry.project.get(),
                        error = %error
                    );
                }
            }
        }
        Ok(total)
    }

    fn forget_all_answers(&self) -> Result<u32, CodedError> {
        let mut unreachable = u32::MIN;
        for entry in self.entries().map_err(CodedError::from)? {
            match self.db_any(entry.project) {
                Ok(db) => {
                    ExplainAnswerStore::forget_all_answers(&*db)?;
                }
                Err(error) => {
                    unreachable = unreachable.saturating_add(1);
                    tracing::warn!(
                        event = LOG_PROJECT_SKIPPED,
                        project = entry.project.get(),
                        error = %error
                    );
                }
            }
        }
        Ok(unreachable)
    }
}

impl ScopeStore for SqliteStore {
    fn store_scope(&self, project: ProjectId, scope: &Scope) -> Result<(), CodedError> {
        ScopeStore::store_scope(&*self.of_project(project)?, project, scope)
    }
}

impl CodeMapRead for SqliteStore {
    forward! { CodeMapRead via of_project:
        fn code_map(&self, project: ProjectId, limit: u32) -> Result<CodeMapRows, CodedError>;
    }
}

impl FileHistory for SqliteStore {
    forward! { FileHistory via of_project:
        fn hotspots(&self, project: ProjectId, window: u32, limit: u32, language: Option<&LanguageId>) -> Result<Hotspots, CodedError>;
        fn file_series(&self, project: ProjectId, path: &str, window: u32) -> Result<Vec<FilePoint>, CodedError>;
        fn scan_changes(&self, project: ProjectId, window: u32, language: Option<&LanguageId>) -> Result<Vec<ScanChange>, CodedError>;
        fn first_types(&self, project: ProjectId, paths: &[String]) -> Result<Vec<(String, u64)>, CodedError>;
    }
}

impl GitHistoryStore for SqliteStore {
    forward! { GitHistoryStore via of_project:
        fn git_settings(&self, project: ProjectId) -> Result<GitHistorySettings, CodedError>;
        fn store_git_settings(&self, project: ProjectId, settings: &GitHistorySettings) -> Result<(), CodedError>;
        fn git_ticket_settings(&self, project: ProjectId) -> Result<GitTicketSettings, CodedError>;
        fn store_git_ticket_settings(&self, project: ProjectId, settings: &GitTicketSettings) -> Result<(), CodedError>;
        fn git_counts(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError>;
        fn clear_git_history(&self, project: ProjectId) -> Result<GitHistoryCounts, CodedError>;
        fn import_git_commits(&self, project: ProjectId, commits: &[GitCommitRead]) -> Result<u64, CodedError>;
        fn git_file_commits(&self, project: ProjectId, path: &str, limit: u32) -> Result<Vec<StoredFileCommit>, CodedError>;
        fn git_tickets(&self, project: ProjectId, limit: u32, pattern: Option<u32>) -> Result<Vec<StoredTicket>, CodedError>;
        fn git_commits_without_ticket(&self, project: ProjectId) -> Result<u64, CodedError>;
        fn git_ticket_commits(&self, project: ProjectId, ticket: &str, limit: u32) -> Result<Vec<StoredCommit>, CodedError>;
        fn git_ticket_ranges(&self, project: ProjectId, ticket: &str, limit: u32) -> Result<Vec<codeskimr_domain::StoredTicketRanges>, CodedError>;
        fn git_hotspots(&self, project: ProjectId, since: i64, limit: u32, language: Option<&LanguageId>) -> Result<codeskimr_application::ports::Hotspots, CodedError>;
        fn git_commit_changes(&self, project: ProjectId, since: i64, language: Option<&LanguageId>, limit: u32) -> Result<codeskimr_application::ports::GitCommitChanges, CodedError>;
        fn store_git_blame(&self, project: ProjectId, path: &str, read: &codeskimr_domain::GitBlameRead, now: i64) -> Result<(), CodedError>;
        fn git_blame(&self, project: ProjectId, path: &str) -> Result<Option<codeskimr_domain::StoredBlame>, CodedError>;
        fn store_git_knowledge(&self, project: ProjectId, read: &codeskimr_domain::KnowledgeRead, now: i64) -> Result<(), CodedError>;
        fn git_knowledge(&self, project: ProjectId) -> Result<Option<codeskimr_domain::StoredKnowledge>, CodedError>;
    }
}

impl ReviewStore for SqliteStore {
    fn create_review(&self, new: &NewReview) -> Result<ReviewDetail, CodedError> {
        ReviewStore::create_review(&*self.of_project(new.project)?, new)
    }

    forward! { ReviewStore via of_project:
        fn reviews(&self, project: ProjectId) -> Result<Vec<Review>, CodedError>;
        fn review(&self, project: ProjectId, id: ReviewId) -> Result<ReviewDetail, CodedError>;
        fn review_counts(&self, project: ProjectId) -> Result<Vec<ReviewCounts>, CodedError>;
        fn change_item(&self, project: ProjectId, id: ReviewId, change: &ItemChange) -> Result<(), CodedError>;
        fn change_scope(&self, project: ProjectId, id: ReviewId, change: &ScopeChange) -> Result<ReviewDetail, CodedError>;
        fn delete_review(&self, project: ProjectId, id: ReviewId) -> Result<(), CodedError>;
    }
}

impl ReviewObjections for SqliteStore {
    forward! { ReviewObjections via of_project:
        fn object(&self, project: ProjectId, id: ReviewId, target: &ItemTarget, objection: &Objection) -> Result<(), CodedError>;
        fn withdraw(&self, project: ProjectId, id: ReviewId, target: &ItemTarget, now: Timestamp) -> Result<(), CodedError>;
        fn objections(&self, project: ProjectId, id: ReviewId) -> Result<Vec<(ItemTarget, Objection)>, CodedError>;
    }
}

impl WorkStore for SqliteStore {
    forward! { WorkStore via of_project:
        fn follow_work(&self, project: ProjectId, kind: WorkKind, name: &WorkName, now: Timestamp) -> Result<Work, CodedError>;
        fn renew_work(&self, project: ProjectId, kind: WorkKind, name: &WorkName, now: Timestamp) -> Result<Work, CodedError>;
        fn set_end_commit(&self, project: ProjectId, id: WorkId, commit: &CommitHash, now: Timestamp) -> Result<(), CodedError>;
        fn works(&self, project: ProjectId) -> Result<Vec<Work>, CodedError>;
        fn work(&self, project: ProjectId, id: WorkId) -> Result<Work, CodedError>;
        fn set_phase(&self, project: ProjectId, id: WorkId, phase: WorkPhase, now: Timestamp) -> Result<(), CodedError>;
        fn set_fork_commit(&self, project: ProjectId, id: WorkId, commit: &CommitHash, now: Timestamp) -> Result<(), CodedError>;
        fn set_task(&self, project: ProjectId, id: WorkId, task: Option<(&WorkTask, TaskSource)>, now: Timestamp) -> Result<(), CodedError>;
        fn mark_work_state(&self, project: ProjectId, snapshot: SnapshotId, work: WorkId) -> Result<(), CodedError>;
        fn work_scans(&self, project: ProjectId, work: WorkId) -> Result<Vec<ScanEntry>, CodedError>;
        fn expire_work_states(&self, project: ProjectId, work: WorkId, keep: u32) -> Result<u64, CodedError>;
        fn expire_ended_work_states(&self, project: ProjectId, ended_before: Timestamp) -> Result<u64, CodedError>;
    }
}

impl FileHashes for SqliteStore {
    forward! { FileHashes via of_snapshot:
        fn file_hashes(&self, snapshot: SnapshotId, paths: &[RelativePath]) -> Result<Vec<Option<ContentHash>>, CodedError>;
    }
}

impl ReleaseStore for SqliteStore {
    forward! { ReleaseStore via of_project:
        fn name_snapshot(&self, project: ProjectId, snapshot: SnapshotId, name: &ReleaseName, note: Option<&ReleaseNote>) -> Result<(), CodedError>;
        fn clear_release(&self, project: ProjectId, snapshot: SnapshotId) -> Result<(), CodedError>;
        fn releases(&self, project: ProjectId) -> Result<Vec<Release>, CodedError>;
        fn release_snapshot(&self, project: ProjectId, name: &ReleaseName) -> Result<Option<SnapshotId>, CodedError>;
    }
}

impl RetentionStore for SqliteStore {
    forward! { RetentionStore via of_project:
        fn project_recent_scans(&self, project: ProjectId) -> Result<Option<u32>, CodedError>;
        fn store_recent_scans(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError>;
    }

    fn delete_snapshots(&self, project: ProjectId, snapshots: &[u64]) -> Result<u32, CodedError> {
        let db = self.of_project(project)?;
        let hidden = RetentionStore::delete_snapshots(&*db, project, snapshots)?;
        self.sweeps.start(db, project);
        Ok(hidden)
    }
}

impl ToolReportStore for SqliteStore {
    forward! { ToolReportStore via of_project:
        fn load(&self, project: ProjectId) -> Result<Option<ToolReport>, CodedError>;
        fn replace(&self, project: ProjectId, report: &ToolReport) -> Result<(), CodedError>;
    }
}

impl DriftHistory for SqliteStore {
    forward! { DriftHistory via of_project:
        fn drift_points(&self, project: ProjectId) -> Result<Vec<DriftPoint>, CodedError>;
    }
}

impl DriftStore for SqliteStore {
    forward! { DriftStore via of_snapshot:
        fn stored_digest(&self, snapshot: SnapshotId) -> Result<Option<String>, CodedError>;
        fn record_drift(&self, snapshot: SnapshotId, figures: &DriftFigures) -> Result<(), CodedError>;
    }
}

impl ConventionStore for SqliteStore {
    forward! { ConventionStore via of_snapshot:
        fn record_conventions(&self, snapshot: SnapshotId, figures: &ConventionFigures) -> Result<(), CodedError>;
        fn has_figures(&self, snapshot: SnapshotId) -> Result<bool, CodedError>;
    }
}

impl CheckDataStore for SqliteStore {
    forward! { CheckDataStore via of_project:
        fn load_check_data(&self, project: ProjectId, key: &str, files: &[HashedFile]) -> Result<std::collections::HashMap<RelativePath, FileCheckData>, CodedError>;
        fn save_check_data(&self, project: ProjectId, key: &str, rows: &[DataRow]) -> Result<(), CodedError>;
        fn sweep_check_data(&self, project: ProjectId, key: &str) -> Result<u64, CodedError>;
    }
}

impl NewFindings for SqliteStore {
    forward! { NewFindings via of_snapshot:
        fn places(&self, snapshot: SnapshotId) -> Result<Option<std::collections::HashSet<FindingPlace>>, CodedError>;
    }
}

impl ScanReportStore for SqliteStore {
    forward! { ScanReportStore via of_project:
        fn report(&self, project: ProjectId) -> Result<Option<ScanReport>, CodedError>;
    }

    fn store_report(&self, write: &ReportWrite) -> Result<(), CodedError> {
        ScanReportStore::store_report(&*self.of_project(write.project)?, write)
    }
}

impl ProjectCatalog for SqliteStore {
    fn overviews(&self) -> Result<Vec<ProjectOverview>, CodedError> {
        let mut all = Vec::new();
        for entry in self.entries().map_err(CodedError::from)? {
            let Ok(db) = self.db_any(entry.project) else {
                all.push(
                    self.unreadable_overview(entry.project)
                        .map_err(CodedError::from)?,
                );
                continue;
            };
            for mut overview in ProjectCatalog::overviews(&*db)? {
                overview.database = self.database_info(entry.project, entry.removing);
                all.push(overview);
            }
        }
        Ok(all)
    }

    forward! { ProjectCatalog via of_project:
        fn languages(&self, project: ProjectId) -> Result<Vec<LanguageShare>, CodedError>;
        fn syntax_error_files(&self, project: ProjectId) -> Result<Vec<SyntaxErrorFile>, CodedError>;
        fn database_sizes(&self, project: ProjectId) -> Result<DatabaseSizes, CodedError>;
        fn compact(&self, project: ProjectId, free_space: FreeSpace<'_>) -> Result<Compaction, CodedError>;
    }
}

impl AnnotationStore for SqliteStore {
    fn create_annotation(&self, creation: &AnnotationCreation) -> Result<Annotation, CodedError> {
        let db = self.of_project(creation.annotation.project)?;
        AnnotationStore::create_annotation(&*db, creation)
    }

    fn update_annotation(&self, update: &AnnotationUpdate) -> Result<Annotation, CodedError> {
        let db = self.of_project(update.annotation.project)?;
        AnnotationStore::update_annotation(&*db, update)
    }

    fn list_annotations(&self, filter: &AnnotationFilter) -> Result<Vec<Annotation>, CodedError> {
        // A project that does not exist has no annotations, as before: callers answer "not found".
        match self.db(filter.project) {
            Ok(db) => AnnotationStore::list_annotations(&*db, filter),
            Err(StorageError::ProjectNotFound) => Ok(Vec::new()),
            Err(other) => Err(other.into()),
        }
    }

    forward! { AnnotationStore via of_annotation:
        fn delete_annotation(&self, id: AnnotationId) -> Result<(), CodedError>;
        fn baseline(&self, annotation: AnnotationId) -> Result<Option<SymbolBaseline>, CodedError>;
        fn store_baseline(&self, annotation: AnnotationId, baseline: &SymbolBaseline) -> Result<(), CodedError>;
    }

    fn refresh_targets(&self, project: ProjectId, snapshot: SnapshotId) -> Result<u64, CodedError> {
        AnnotationStore::refresh_targets(&*self.of_project(project)?, project, snapshot)
    }

    fn accepted_losses(&self, project: ProjectId) -> Result<Vec<AcceptedLoss>, CodedError> {
        match self.db(project) {
            Ok(db) => AnnotationStore::accepted_losses(&*db, project),
            Err(StorageError::ProjectNotFound) => Ok(Vec::new()),
            Err(other) => Err(other.into()),
        }
    }

    fn raise_alert(&self, raise: &AlertRaise) -> Result<Alert, CodedError> {
        AnnotationStore::raise_alert(&*self.of_annotation(raise.annotation)?, raise)
    }

    fn list_alerts(&self, filter: &AlertFilter) -> Result<Vec<Alert>, CodedError> {
        match self.db(filter.project) {
            Ok(db) => AnnotationStore::list_alerts(&*db, filter),
            Err(StorageError::ProjectNotFound) => Ok(Vec::new()),
            Err(other) => Err(other.into()),
        }
    }

    fn dismiss_alert(&self, dismissal: &AlertDismissal) -> Result<Alert, CodedError> {
        AnnotationStore::dismiss_alert(&*self.of_alert(dismissal.alert)?, dismissal)
    }

    fn purge_dismissed(&self, purge: &AlertPurge) -> Result<u64, CodedError> {
        let mut deleted = 0;
        for entry in self.entries().map_err(CodedError::from)? {
            if entry.removing {
                continue;
            }
            // One file that does not open must not stop the sweep over the others.
            match self
                .of_project(entry.project)
                .and_then(|db| AnnotationStore::purge_dismissed(&*db, purge))
            {
                Ok(count) => deleted += count,
                Err(error) => tracing::warn!(
                    event = LOG_PROJECT_SKIPPED,
                    project = entry.project.get(),
                    error = %error
                ),
            }
        }
        Ok(deleted)
    }
}

impl InstructionStore for SqliteStore {
    fn create_instruction(
        &self,
        creation: &InstructionCreation,
    ) -> Result<Instruction, CodedError> {
        InstructionStore::create_instruction(&*self.of_project(creation.new.project)?, creation)
    }

    fn replace_instruction(&self, replacement: &Replacement) -> Result<Changed, CodedError> {
        InstructionStore::replace_instruction(&*self.of_project(replacement.project)?, replacement)
    }

    fn put_proposal(&self, put: &ProposalPut) -> Result<Proposal, CodedError> {
        InstructionStore::put_proposal(&*self.of_project(put.project)?, put)
    }

    fn approve(&self, decision: &Decision) -> Result<Changed, CodedError> {
        InstructionStore::approve(&*self.of_project(decision.project)?, decision)
    }

    fn reject(&self, decision: &Decision) -> Result<(), CodedError> {
        InstructionStore::reject(&*self.of_project(decision.project)?, decision)
    }

    fn delete_instruction(&self, project: ProjectId, id: InstructionId) -> Result<(), CodedError> {
        InstructionStore::delete_instruction(&*self.of_project(project)?, project, id)
    }

    fn list_instructions(&self, project: ProjectId) -> Result<Vec<Instruction>, CodedError> {
        InstructionStore::list_instructions(&*self.of_project(project)?, project)
    }

    fn list_proposals(&self, project: ProjectId) -> Result<Vec<Proposal>, CodedError> {
        InstructionStore::list_proposals(&*self.of_project(project)?, project)
    }

    fn list_decisions(
        &self,
        project: ProjectId,
    ) -> Result<Vec<codeskimr_application::ports::DecidedInstruction>, CodedError> {
        InstructionStore::list_decisions(&*self.of_project(project)?, project)
    }

    fn count_waiting(&self, project: ProjectId) -> Result<u32, CodedError> {
        InstructionStore::count_waiting(&*self.of_project(project)?, project)
    }
}

impl codeskimr_application::ports::ProjectLogins for SqliteStore {
    fn set_credential(
        &self,
        id: ProjectId,
        credential: Option<&codeskimr_domain::CredentialId>,
    ) -> Result<Project, CodedError> {
        Self::set_credential(self, id, credential)
    }
}
