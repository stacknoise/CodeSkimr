//! Fakes of the ports and builders for the tests of the MCP server.
#![allow(dead_code, missing_docs)]

use std::sync::{Arc, Mutex};

use codeskimr_application::agent_explanations::memory::MemoryAgentExplanations;
use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::{
    Config, ConfigLayer, Conventions, KeySources, LayerSource, McpLimits, UnusedIgnore,
};
use codeskimr_application::conventions::ConventionChecker;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::instructions::memory::{MemoryInstructions, NoRedaction, PlacedGroups};
use codeskimr_application::mcp_tools::memory::MemoryToolSwitches;
use codeskimr_application::ports::AgentExplanationSettings;
use codeskimr_application::ports::McpToolSettings;
use codeskimr_application::ports::{
    AlertDismissal, AlertFilter, AlertPurge, AlertRaise, AnalyzeRequest, AnnotationCreation,
    AnnotationFilter, AnnotationStore, AnnotationUpdate, Clock, CodeIndex, CodeSpan, Compaction,
    DatabaseSizes, DependencyEdge, DependencyPage, DependencyQuery, DiscoveredFile, Excerpt,
    FileAnalyzer, FileDiscovery, FileFacts, FileHit, FreeSpace, ImpactPage, ImpactedSymbol,
    KeyEntry, KeyKind, KeySearch, LanguageLine, LanguageOutcome, LanguageShare, LastScan,
    Level2Report, MemberRef, PathsReport, PreviousIndex, ProjectCatalog, ProjectKeys,
    ProjectOverview, ProjectRepository, ProjectScanner, ProjectToolCheck, ReferencePlace,
    ReferencePlaces, ReferenceSite, ReferenceSites, ReportWrite, Rescanned, ScanEntry, ScanReport,
    ScanReportStore, SearchHit, SimilarHit, SimilarQuery, SimilarityIndex, SnippetFingerprinter,
    SourceText, SymbolDetail, SymbolKey, SymbolLabel, SyntaxErrorFile, SyntaxErrorSymbol,
    TypeFocus, UsageEntry, UsageIndex, UsagePage,
};
use codeskimr_application::ports::{
    ArchitectureSettings, FileHistory, FilePoint, FileText, Freshness, HotspotFile, Hotspots,
    PreviousState, ProjectFileText, ProjectFreshness, ScanChange, StoredReferences,
};
use codeskimr_application::unused::{Finding, Findings, UnusedSymbols};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ExplainAgentWrite;
use codeskimr_domain::{
    AcceptedLoss, AgentWrite, Alert, Annotation, AnnotationId, ArchitectureWrite, BodyCounts,
    Confidence, ContentHash, Direction, FileId, Fingerprint, Fingerprints, FolderPath, LanguageId,
    Layer, LayerEdge, LayerName, Loc, Metric, MetricKind, MetricValue, NamespaceEdge,
    NamespaceGraph, NamespaceNode, Position, Principal, ProbableEdge, Project, ProjectId,
    ProjectName, ProjectSource, QualifiedName, RefLabel, Reference, ReferenceId, ReferenceKind,
    RelativePath, RiskLimits, ScanLevel, ScanMode, ScanOrigin, ScanRefs, SkipReason, Snapshot,
    SnapshotId, SnapshotStats, SourceFile, Span, Symbol, SymbolBaseline, SymbolCounts, SymbolId,
    SymbolKind, SymbolLines, SymbolName, Timestamp, ToolFinding, ToolReport, ToolRole, ToolState,
    UsageQuery, Visibility,
};
use codeskimr_domain::{Assessment, RankingQuery, SyntaxProblem, SyntaxProblemKind, UnusedReason};
use codeskimr_i18n::Messages;
use codeskimr_mcp::{McpError, Ports, Tools};

/// Asserts that every result is a denial that names nothing in its parameters.
pub fn assert_all_denied<T: std::fmt::Debug>(
    results: impl IntoIterator<Item = Result<T, McpError>>,
) {
    for result in results {
        let error = result.unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
        assert!(error.report().params.is_empty());
    }
}

/// When a module stands out: from 5 places that use it, and a gap of 0.1 in stability.
pub fn risks() -> RiskLimits {
    RiskLimits {
        min_incoming: 5,
        instability_gap: 100,
        max_risks: 5,
    }
}

pub const PROJECT: ProjectId = ProjectId::new(1);

/// The main project of `PROJECT` in the tests that use `grouped_instruction_service`.
pub const MAIN_PROJECT: ProjectId = ProjectId::new(42);
pub const SNAPSHOT: SnapshotId = SnapshotId::new(10);
pub const SCANNED_AT: i64 = 1_000;
pub const NOW: i64 = 1_090;

pub fn limits() -> McpLimits {
    McpLimits {
        default_limit: 2,
        max_limit: 3,
        default_depth: 1,
        max_depth: 3,
        default_similarity_percent: 50,
        max_snippet_bytes: 64,
        context_items_short: 1,
        context_items_medium: 2,
        context_items_long: 3,
    }
}

pub fn symbol_named(id: u64, kind: SymbolKind, qualified: &str) -> Symbol {
    let name = qualified.rsplit('.').next().unwrap();
    let start = Position { line: 4, column: 0 };
    let end = Position { line: 9, column: 1 };
    Symbol {
        is_test: false,
        is_entry: false,
        min_arguments: None,
        max_arguments: None,
        form: codeskimr_domain::CallForm::Member,
        return_type: None,
        type_parameters: None,
        id: SymbolId::new(id),
        file: FileId::new(1),
        kind,
        name: SymbolName::new(name).unwrap(),
        qualified_name: QualifiedName::new(qualified).unwrap(),
        parent: None,
        visibility: Some(Visibility::Public),
        is_static: false,
        span: Span::new(start, end).unwrap(),
        signature: Some(format!("{name}()")),
        doc: Some("Does the work.".to_owned()),
        origin: codeskimr_domain::SymbolOrigin::Syntax,
    }
}

fn hit(id: u64, kind: SymbolKind, qualified: &str) -> SearchHit {
    let symbol = symbol_named(id, kind, qualified);
    SearchHit {
        symbol: symbol.id,
        name: symbol.name,
        qualified_name: symbol.qualified_name,
        kind,
        path: RelativePath::new("src/order.cs").unwrap(),
        parent: symbol.parent,
    }
}

/// The symbols of the fake index that have a parent or a module of the same name.
fn symbol_in_a_type(key: &SymbolKey) -> Option<SymbolDetail> {
    let mut other = detail();
    other.symbol = match key {
        SymbolKey::Qualified(name) if name.as_str() == "App.Dialog.Dialog" => {
            symbol_named(12, SymbolKind::Class, "App.Dialog.Dialog")
        }
        SymbolKey::Id(id) if id.get() == 10 => {
            let mut place = symbol_named(10, SymbolKind::Method, "App.Domain.Order.Place");
            place.parent = Some(SymbolId::new(1));
            place
        }
        _ => return None,
    };
    Some(other)
}

pub struct FakeIndex {
    pub scanned: bool,
    pub fail: bool,
}

impl FakeIndex {
    fn failing(&self) -> Result<(), CodedError> {
        if self.fail {
            Err(CodedError::new(ErrorCode::DatabaseFailed))
        } else {
            Ok(())
        }
    }
}

/// One row of the scan log of the fake: the scan `scan` wrote or confirmed `snapshot`.
fn logged(scan: u64, snapshot: u64, files_changed: Option<u32>) -> ScanEntry {
    ScanEntry {
        scan,
        snapshot: SnapshotId::new(snapshot),
        created: Timestamp(SCANNED_AT + i64::try_from(scan).unwrap_or_default()),
        commit: None,
        refs: ScanRefs {
            branch: (scan == 1).then(|| RefLabel::new("main").unwrap()),
            tag: None,
        },
        release: (scan == 1).then(|| "v1.0.0".to_owned()),
        base_scan: false,
        mode: ScanMode::Full,
        files: 3,
        symbols: 9,
        duration_ms: Some(40),
        files_changed,
        program_version: None,
        origin: None,
        steps: Vec::new(),
        wrote: true,
    }
}

impl CodeIndex for FakeIndex {
    /// Three scans: scan 1 wrote snapshot 1, scan 2 wrote snapshot 2 and scan 3 confirmed it.
    fn scan_history(&self, _project: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
        self.failing()?;
        Ok(vec![
            logged(3, 2, Some(0)),
            logged(2, 2, Some(1)),
            logged(1, 1, None),
        ])
    }

    fn snapshot_languages(&self, _snapshot: SnapshotId) -> Result<Vec<LanguageShare>, CodedError> {
        Ok(vec![LanguageShare {
            language: LanguageId::new("rust").unwrap(),
            files: 3,
            loc: 120,
            symbols: 9,
            parse_micros: None,
        }])
    }

    fn latest_snapshot(&self, project: ProjectId) -> Result<Option<Snapshot>, CodedError> {
        self.failing()?;
        Ok(self.scanned.then(|| Snapshot {
            id: SNAPSHOT,
            project,
            commit: None,
            created: Timestamp(SCANNED_AT),
            mode: ScanMode::Full,
            stats: SnapshotStats::default(),
        }))
    }

    fn search(
        &self,
        _snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<SearchHit>, CodedError> {
        if query == "Invoice" {
            return Ok(vec![
                hit(5, SymbolKind::Class, "App.Domain.Invoice"),
                hit(6, SymbolKind::Class, "App.Billing.Invoice"),
            ]);
        }
        if query == "Rate" {
            return Ok(vec![
                hit(14, SymbolKind::Class, "App.Rate"),
                hit(15, SymbolKind::Class, "App.RateCard"),
                hit(13, SymbolKind::Class, "App.RotateEverything"),
            ]);
        }
        if query == "Dialog" {
            return Ok(vec![
                hit(11, SymbolKind::Module, "App.Dialog"),
                hit(12, SymbolKind::Class, "App.Dialog.Dialog"),
            ]);
        }
        if query == "Quote" {
            return Ok(vec![hit(7, SymbolKind::Class, "App.Domain.Quote")]);
        }
        let all = vec![
            hit(1, SymbolKind::Class, "App.Order"),
            hit(2, SymbolKind::Method, "App.Order.OrderTotal"),
            hit(3, SymbolKind::Constant, "App.OrderLimit"),
            hit(4, SymbolKind::Class, "App.OrderService"),
        ];
        Ok(all.into_iter().take(limit as usize).collect())
    }

    fn symbol(
        &self,
        _snapshot: SnapshotId,
        key: &SymbolKey,
    ) -> Result<Option<SymbolDetail>, CodedError> {
        let found = match key {
            SymbolKey::Id(id) => id.get() == 1,
            SymbolKey::Qualified(name) => name.as_str() == "App.Domain.Order",
        };
        if matches!(key, SymbolKey::Id(id) if id.get() == 5) {
            let mut other = detail();
            other.symbol = symbol_named(5, SymbolKind::Class, "App.Domain.Invoice");
            other.symbol.signature = Some("Invoice()".to_owned());
            return Ok(Some(other));
        }
        if matches!(key, SymbolKey::Id(id) if id.get() == 7)
            || matches!(key, SymbolKey::Qualified(name) if name.as_str() == "App.Domain.Quote")
        {
            let mut other = detail();
            other.symbol = symbol_named(7, SymbolKind::Class, "App.Domain.Quote");
            other.symbol.signature = Some("Quote(int count)".to_owned());
            return Ok(Some(other));
        }
        if let Some(inside) = symbol_in_a_type(key) {
            return Ok(Some(inside));
        }
        if matches!(key, SymbolKey::Id(id) if id.get() == 8) {
            return Ok(Some(wallet()));
        }
        if matches!(key, SymbolKey::Id(id) if id.get() == 9) {
            return Ok(Some(wallet_constructor()));
        }
        Ok(found.then(detail))
    }

    fn search_files(
        &self,
        _snapshot: SnapshotId,
        _query: &str,
        _limit: u32,
    ) -> Result<Vec<FileHit>, CodedError> {
        Ok(Vec::new())
    }

    fn code_spans(
        &self,
        _snapshot: SnapshotId,
        _path: &RelativePath,
        _lines: (u32, u32),
    ) -> Result<Vec<CodeSpan>, CodedError> {
        Ok(Vec::new())
    }

    fn probable_layer_edges(
        &self,
        _snapshot: SnapshotId,
        _layers: &[Layer],
    ) -> Result<Vec<ProbableEdge>, CodedError> {
        let edge = |from: &str, to: &str, places: u32| ProbableEdge {
            from: LayerName::new(from).unwrap(),
            to: LayerName::new(to).unwrap(),
            places,
        };
        Ok(vec![
            edge("Application", "Infrastructure", 4),
            // The certain edge Application -> Domain exists: this one is left out.
            edge("Application", "Domain", 3),
        ])
    }

    fn layer_edges(&self, _snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
        let edge = |from: &str, to: &str, count: u32, bad: bool| LayerEdge {
            from: LayerName::new(from).unwrap(),
            to: LayerName::new(to).unwrap(),
            count,
            violates_layering: bad,
            in_cycle: bad,
        };
        Ok(vec![
            edge("Application", "Domain", 7, false),
            edge("Domain", "Application", 2, true),
        ])
    }

    fn namespace_graph(&self, _snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Ok(demo_graph())
    }

    fn type_focus(
        &self,
        _snapshot: SnapshotId,
        _symbol: SymbolId,
    ) -> Result<Option<TypeFocus>, CodedError> {
        Ok(None)
    }
}

/// Three modules: the domain and the application use each other, the Web uses both.
fn demo_graph() -> NamespaceGraph {
    let node = |name: &str| NamespaceNode {
        name: QualifiedName::new(name).unwrap(),
        types: 2,
        files: 2,
    };
    let edge = |from, to, count| NamespaceEdge { from, to, count };
    NamespaceGraph {
        namespaces: vec![node("App.Domain"), node("App.Application"), node("App.Web")],
        edges: vec![edge(0, 1, 2), edge(1, 0, 7), edge(2, 1, 3), edge(2, 0, 4)],
    }
}

/// The scans of a small project: `src/Order.cs` and `src/Invoice.cs` change together in six
/// scans, `src/Cart.cs` joins them in three and one scan changes forty files.
pub struct FakeHistory;

/// In how many of the first scans `src/Cart.cs` changes with the other two files.
const CART_JOINS_SCANS: i64 = 3;

impl FileHistory for FakeHistory {
    fn hotspots(
        &self,
        _: ProjectId,
        _: u32,
        limit: u32,
        _: Option<&LanguageId>,
    ) -> Result<Hotspots, CodedError> {
        let file = |path: &str, changes, complexity, before| HotspotFile {
            path: path.to_owned(),
            changes,
            complexity,
            complexity_before: before,
            loc: 120,
            first_type: None,
        };
        Ok(Hotspots {
            scans: 10,
            total: 3,
            // As the port promises: the highest changes times complexity first, cut at `limit`.
            files: vec![
                file("src/Order.cs", 6, 12, Some(8)),
                file("src/Cart.cs", 1, 40, Some(40)),
                file("src/Invoice.cs", 4, 5, None),
            ]
            .into_iter()
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .collect(),
        })
    }

    fn file_series(&self, _: ProjectId, _: &str, _: u32) -> Result<Vec<FilePoint>, CodedError> {
        Ok(Vec::new())
    }

    fn scan_changes(
        &self,
        _: ProjectId,
        _: u32,
        _: Option<&LanguageId>,
    ) -> Result<Vec<ScanChange>, CodedError> {
        let together = |at: i64| {
            let mut paths = vec!["src/Order.cs".to_owned(), "src/Invoice.cs".to_owned()];
            if at <= CART_JOINS_SCANS {
                paths.push("src/Cart.cs".to_owned());
            }
            ScanChange {
                snapshot: u64::try_from(at).unwrap(),
                created: at,
                changed: u32::try_from(paths.len()).unwrap(),
                after_update: false,
                paths,
            }
        };
        let mut scans: Vec<ScanChange> = (1..=6).map(together).collect();
        scans.push(ScanChange {
            snapshot: 7,
            created: 7,
            changed: 40,
            after_update: false,
            paths: (0..40).map(|at| format!("src/Mass{at}.cs")).collect(),
        });
        Ok(scans)
    }

    fn first_types(&self, _: ProjectId, _: &[String]) -> Result<Vec<(String, u64)>, CodedError> {
        Ok(Vec::new())
    }
}

/// The places of the references of the three modules: two where the Web uses the domain.
pub struct FakePlaces;

impl ReferencePlaces for FakePlaces {
    fn for_each_reference(
        &self,
        _snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        for (path, line, to) in [
            ("web/Page.cs", 7, "App.Domain.Invoice.Total"),
            ("web/Page.cs", 19, "App.Domain.Invoice.Pay"),
            ("web/Page.cs", 21, "App.Application.Billing.Run"),
        ] {
            let at = Position { line, column: 4 };
            visit(ReferencePlace {
                path: RelativePath::new(path).unwrap(),
                span: Span::new(at, at).unwrap(),
                from: QualifiedName::new("App.Web.Page.Show").unwrap(),
                to: QualifiedName::new(to).unwrap(),
            });
        }
        Ok(())
    }

    fn for_each_uncertain_reference(
        &self,
        _snapshot: SnapshotId,
        _visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn namespaces(&self, _snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Ok(demo_graph())
    }
}

fn detail() -> SymbolDetail {
    let members = (2..=5)
        .map(|id| MemberRef {
            id: SymbolId::new(id),
            name: SymbolName::new(format!("member{id}")).unwrap(),
            kind: SymbolKind::Method,
        })
        .collect();
    SymbolDetail {
        same_name: 0,
        symbol: symbol_named(1, SymbolKind::Class, "App.Domain.Order"),
        path: RelativePath::new("src/order.cs").unwrap(),
        language: LanguageId::new("csharp").unwrap(),
        members,
        metrics: vec![Metric {
            symbol: SymbolId::new(1),
            kind: MetricKind::Loc,
            value: MetricValue::new(40.0).unwrap(),
        }],
    }
}

/// A type `Wallet` with a member of the same name: its constructor.
fn wallet() -> SymbolDetail {
    let mut found = detail();
    found.symbol = symbol_named(8, SymbolKind::Class, "App.Domain.Wallet");
    found.members = vec![MemberRef {
        id: SymbolId::new(9),
        name: SymbolName::new("Wallet").unwrap(),
        kind: SymbolKind::Constructor,
    }];
    found
}

/// The constructor of `Wallet`, which stands on another line than the type.
fn wallet_constructor() -> SymbolDetail {
    let mut found = detail();
    found.symbol = symbol_named(9, SymbolKind::Constructor, "App.Domain.Wallet.Wallet");
    let start = Position { line: 6, column: 4 };
    let end = Position {
        line: 6,
        column: 20,
    };
    found.symbol.span = Span::new(start, end).unwrap();
    found.members = Vec::new();
    found
}

pub struct FakeProjects;

impl ProjectRepository for FakeProjects {
    fn project(&self, id: ProjectId) -> Result<Project, CodedError> {
        if id != PROJECT && id != MAIN_PROJECT {
            return Err(CodedError::new(ErrorCode::ProjectNotFound));
        }
        Ok(Project {
            id,
            name: ProjectName::new(if id == MAIN_PROJECT { "Main" } else { "Shop" }).unwrap(),
            source: ProjectSource::Folder(FolderPath::new("/work/shop").unwrap()),
            layers: vec![
                Layer {
                    may_use: None,
                    name: LayerName::new("Domain").unwrap(),
                    namespaces: vec![QualifiedName::new("App.Domain").unwrap()],
                    level: None,
                },
                Layer {
                    may_use: Some(vec![LayerName::new("Domain").unwrap()]),
                    name: LayerName::new("Application").unwrap(),
                    namespaces: vec![QualifiedName::new("App.Application").unwrap()],
                    level: None,
                },
                Layer {
                    may_use: Some(vec![LayerName::new("Application").unwrap()]),
                    name: LayerName::new("Web").unwrap(),
                    namespaces: vec![QualifiedName::new("App.Web").unwrap()],
                    level: None,
                },
            ],
        })
    }

    fn latest_files(&self, _id: ProjectId) -> Result<Vec<SourceFile>, CodedError> {
        Ok(Vec::new())
    }

    fn latest_index(&self, _id: ProjectId) -> Result<PreviousIndex, CodedError> {
        Ok(PreviousIndex::default())
    }

    fn latest_state(&self, _id: ProjectId) -> Result<PreviousState, CodedError> {
        Ok(PreviousState {
            files: vec![pattern_file()],
            symbols: pattern_symbols(),
            snapshot: Some(SNAPSHOT),
            ..PreviousState::default()
        })
    }

    fn stored_references(
        &self,
        _snapshot: SnapshotId,
        _which: StoredReferences<'_>,
    ) -> Result<Vec<Reference>, CodedError> {
        Ok(pattern_references())
    }
}

/// The file of the types that the pattern tool finds.
fn pattern_file() -> SourceFile {
    SourceFile {
        id: FileId::new(1),
        snapshot: SNAPSHOT,
        path: RelativePath::new("src/bus.ts").unwrap(),
        language: LanguageId::new("typescript").unwrap(),
        content_hash: ContentHash::new("h").unwrap(),
        loc: Loc(10),
        syntax_problems: Vec::new(),
        legacy_text: false,
    }
}

/// `OrderObserver` (an interface with a method `notify`) with two implementers that replace it and an `EventBus` whose method
/// `subscribe` takes an observer.
fn pattern_symbols() -> Vec<Symbol> {
    let make = |id: u64, name: &str, kind: SymbolKind, parent: Option<u64>| Symbol {
        id: SymbolId::new(id),
        file: FileId::new(1),
        kind,
        name: SymbolName::new(name).unwrap(),
        qualified_name: QualifiedName::new(name).unwrap(),
        parent: parent.map(SymbolId::new),
        visibility: None,
        is_static: false,
        span: Span::new(
            Position { line: 0, column: 0 },
            Position { line: 1, column: 0 },
        )
        .unwrap(),
        signature: None,
        doc: None,
        origin: codeskimr_domain::SymbolOrigin::Syntax,
        is_test: false,
        is_entry: false,
        min_arguments: None,
        max_arguments: None,
        form: codeskimr_domain::CallForm::Member,
        return_type: None,
        type_parameters: None,
    };
    vec![
        make(1, "OrderObserver", SymbolKind::Interface, None),
        make(2, "MailObserver", SymbolKind::Class, None),
        make(3, "AuditObserver", SymbolKind::Class, None),
        make(4, "EventBus", SymbolKind::Class, None),
        make(5, "subscribe", SymbolKind::Method, Some(4)),
        make(6, "observer", SymbolKind::Parameter, Some(5)),
        make(7, "notify", SymbolKind::Method, Some(1)),
        make(8, "notify", SymbolKind::Method, Some(2)),
        make(9, "notify", SymbolKind::Method, Some(3)),
    ]
}

fn pattern_references() -> Vec<Reference> {
    let make = |id: u64, from: u64, to: u64, kind: ReferenceKind| Reference {
        id: ReferenceId::new(id),
        from: SymbolId::new(from),
        to: SymbolId::new(to),
        file: FileId::new(1),
        span: Span::new(
            Position { line: 0, column: 0 },
            Position { line: 0, column: 1 },
        )
        .unwrap(),
        kind,
        confidence: Confidence::Certain,
        verified: false,
    };
    vec![
        make(1, 2, 1, ReferenceKind::Implement),
        make(2, 3, 1, ReferenceKind::Implement),
        make(3, 6, 1, ReferenceKind::TypeUse),
    ]
}

pub struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp(NOW)
    }
}

/// Remembers what it was asked, so a test can see how limits and depth were held.
#[derive(Default)]
pub struct FakeUsages {
    pub asked: Mutex<Vec<(UsageQuery, u32)>>,
    pub impact_asked: Mutex<Vec<(u32, u32)>>,
    pub dependencies_asked: Mutex<Vec<DependencyQuery>>,
}

fn label(id: u64, kind: SymbolKind, qualified: &str) -> SymbolLabel {
    SymbolLabel {
        id: SymbolId::new(id),
        qualified_name: QualifiedName::new(qualified).unwrap(),
        kind,
    }
}

fn entry(depth: u32, kind: ReferenceKind, confidence: Confidence) -> UsageEntry {
    let start = Position {
        line: 11,
        column: 7,
    };
    let end = Position {
        line: 11,
        column: 12,
    };
    UsageEntry {
        depth,
        reference: Reference {
            id: ReferenceId::new(u64::from(depth)),
            from: SymbolId::new(20),
            to: SymbolId::new(1),
            file: FileId::new(2),
            span: Span::new(start, end).unwrap(),
            kind,
            confidence,
            verified: false,
        },
        path: RelativePath::new("src/app/service.cs").unwrap(),
        from: label(20, SymbolKind::Method, "App.Application.Service.Run"),
        to: label(1, SymbolKind::Class, "App.Domain.Order"),
    }
}

fn affected(id: u64, qualified: &str, visibility: Option<Visibility>) -> ImpactedSymbol {
    ImpactedSymbol {
        label: label(id, SymbolKind::Method, qualified),
        depth: 1,
        verified: false,
        visibility,
        path: RelativePath::new("src/app/service.cs").unwrap(),
    }
}

impl UsageIndex for FakeUsages {
    fn usages(
        &self,
        _snapshot: SnapshotId,
        query: &UsageQuery,
        limit: u32,
    ) -> Result<UsagePage, CodedError> {
        self.asked.lock().unwrap().push((*query, limit));
        let mut verified = entry(1, ReferenceKind::Call, Confidence::Certain);
        verified.reference.verified = true;
        let all = vec![
            verified,
            entry(2, ReferenceKind::Read, Confidence::Probable),
            entry(2, ReferenceKind::TypeUse, Confidence::Certain),
        ];
        let total = all.len();
        let entries = match query.direction {
            Direction::Incoming => all.into_iter().take(limit as usize).collect(),
            Direction::Outgoing => Self::calls_of(query.symbol),
        };
        let total = match query.direction {
            Direction::Incoming => total,
            Direction::Outgoing => entries.len(),
        };
        Ok(UsagePage { total, entries })
    }

    fn impact(
        &self,
        _snapshot: SnapshotId,
        _symbol: SymbolId,
        depth: u32,
        limit: u32,
    ) -> Result<ImpactPage, CodedError> {
        self.impact_asked.lock().unwrap().push((depth, limit));
        let mut verified = affected(20, "App.Application.Service.Run", Some(Visibility::Public));
        verified.verified = true;
        let all = vec![
            verified,
            affected(
                21,
                "App.Application.Service.Helper",
                Some(Visibility::Private),
            ),
            affected(22, "App.Domain.Invoice.Pay", Some(Visibility::Public)),
            affected(23, "Other.Thing", None),
        ];
        let total = all.len();
        let names = all
            .iter()
            .map(|one| one.label.qualified_name.clone())
            .collect();
        Ok(ImpactPage {
            total,
            symbols: all.into_iter().take(limit as usize).collect(),
            names,
            probable_end: 0,
        })
    }

    fn dependencies(
        &self,
        _snapshot: SnapshotId,
        query: &DependencyQuery,
        limit: u32,
    ) -> Result<DependencyPage, CodedError> {
        self.dependencies_asked.lock().unwrap().push(*query);
        let all = Self::far_sides();
        Ok(DependencyPage {
            total: all.len(),
            edges: all.into_iter().take(limit as usize).collect(),
        })
    }
}

/// What the project folder says: as the scan saw it, unless a test sets it otherwise. It counts
/// how often the folder was read and whether a reading could be reused.
pub struct FakeFreshness {
    pub state: Mutex<Freshness>,
    pub reads: Mutex<Vec<bool>>,
}

impl Default for FakeFreshness {
    fn default() -> Self {
        Self {
            state: Mutex::new(Freshness {
                stale: Some(false),
                ..Freshness::default()
            }),
            reads: Mutex::default(),
        }
    }
}

impl FakeFreshness {
    /// A folder whose files `paths` changed since the scan.
    pub fn changed(paths: &[&str]) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(Freshness {
                stale: Some(true),
                changed: paths.iter().map(|path| (*path).to_owned()).collect(),
                changed_more: 0,
            }),
            reads: Mutex::default(),
        })
    }

    /// A folder that cannot be told.
    pub fn unknown() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(Freshness::unknown()),
            reads: Mutex::default(),
        })
    }
}

impl ProjectFreshness for FakeFreshness {
    fn freshness(&self, _project: ProjectId, listed: usize, reuse: bool) -> Freshness {
        self.reads.lock().unwrap().push(reuse);
        let mut state = self.state.lock().unwrap().clone();
        state.changed.truncate(listed);
        state
    }
}

/// Scans nothing: remembers who asked and answers with snapshot 11, or fails.
#[derive(Default)]
pub struct FakeScanner {
    pub asked: Mutex<Vec<(Principal, ProjectId)>>,
    /// The paths of each question, in the same order.
    pub asked_paths: Mutex<Vec<Vec<String>>>,
    /// What the scan reports of its paths.
    pub paths: PathsReport,
    pub fail: bool,
}

impl ProjectScanner for FakeScanner {
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        self.asked.lock().unwrap().push((*principal, project));
        self.asked_paths.lock().unwrap().push(paths.to_vec());
        if self.fail {
            return Err(CodedError::new(ErrorCode::UnexpectedInternalError));
        }
        let snapshot = Snapshot {
            id: SnapshotId::new(11),
            project,
            commit: None,
            created: Timestamp(NOW - 5),
            mode: ScanMode::Incremental,
            stats: SnapshotStats {
                files: 3,
                symbols: 40,
                references: 90,
            },
        };
        Ok(Rescanned {
            snapshot,
            paths: self.paths.clone(),
        })
    }
}

fn far_side(id: u64, qualified: &str, count: u32) -> DependencyEdge {
    DependencyEdge {
        other: label(id, SymbolKind::Class, qualified),
        path: RelativePath::new("src/far.cs").unwrap(),
        count,
    }
}

impl FakeUsages {
    /// The calls out of one symbol: `Quote` (7) calls `Invoice` (5) with a guess, `Invoice` calls
    /// `Order` (1) for sure.
    fn calls_of(symbol: SymbolId) -> Vec<UsageEntry> {
        let call = |from: (u64, &str), to: (u64, &str), confidence| {
            let mut one = entry(1, ReferenceKind::Call, confidence);
            one.from = label(from.0, SymbolKind::Class, from.1);
            one.to = label(to.0, SymbolKind::Class, to.1);
            one
        };
        match symbol.get() {
            7 => vec![call(
                (7, "App.Domain.Quote"),
                (5, "App.Domain.Invoice"),
                Confidence::Probable,
            )],
            5 => vec![call(
                (5, "App.Domain.Invoice"),
                (1, "App.Domain.Order"),
                Confidence::Certain,
            )],
            _ => Vec::new(),
        }
    }

    /// What the fake index finds around `App.Domain.Order`, whichever way it is asked.
    fn far_sides() -> Vec<DependencyEdge> {
        vec![
            far_side(22, "App.Domain.Invoice", 4),
            far_side(20, "App.Application.Service", 2),
            far_side(40, "Other.Thing", 1),
        ]
    }
}

/// Stored fingerprints: symbol 1 has some, the three functions it finds are made up.
pub struct FakeSimilarity {
    pub asked: Mutex<Vec<(u32, Option<SymbolId>, u32)>>,
    /// Whether symbol 1 has stored fingerprints.
    pub has_prints: bool,
}

/// Stored references: every file has one of a Web page into the domain, which the Web layer may
/// not use, and one into the application, which it may.
pub struct FakeReferences;

impl ReferenceSites for FakeReferences {
    fn references_from(
        &self,
        _snapshot: SnapshotId,
        files: &[RelativePath],
    ) -> Result<Vec<ReferenceSite>, CodedError> {
        let span = Span::new(
            Position { line: 6, column: 0 },
            Position { line: 9, column: 1 },
        )
        .unwrap();
        let site = |path: &RelativePath, to: &str| ReferenceSite {
            path: path.clone(),
            from: QualifiedName::new("App.Web.Page.Show").unwrap(),
            span,
            to: QualifiedName::new(to).unwrap(),
        };
        Ok(files
            .iter()
            .flat_map(|path| {
                [
                    site(path, "App.Domain.Order"),
                    site(path, "App.Application.Service.Place"),
                    site(path, "App.Domain.Customer"),
                ]
            })
            .collect())
    }
}

pub fn prints(hashes: &[u64]) -> Fingerprints {
    let entries = (0..).zip(hashes).map(|(position, hash)| Fingerprint {
        hash: *hash,
        position,
    });
    Fingerprints::from_entries(entries.collect())
}

impl SimilarityIndex for FakeSimilarity {
    fn fingerprints_of(
        &self,
        _snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<Fingerprints>, CodedError> {
        Ok((self.has_prints && symbol.get() == 1).then(|| prints(&[1, 2, 3])))
    }

    fn similar(
        &self,
        _snapshot: SnapshotId,
        query: &SimilarQuery<'_>,
    ) -> Result<Vec<SimilarHit>, CodedError> {
        let (minimum_percent, limit) = (query.minimum_percent, query.limit);
        self.asked
            .lock()
            .unwrap()
            .push((minimum_percent, query.exclude, limit));
        let start = Position { line: 4, column: 0 };
        let end = Position { line: 9, column: 1 };
        let all = [(30, 92), (31, 71), (32, 55)];
        Ok(all
            .iter()
            .map(|(id, percent)| SimilarHit {
                symbol: SymbolId::new(*id),
                qualified_name: QualifiedName::new(format!("App.Copy{id}")).unwrap(),
                kind: SymbolKind::Method,
                path: RelativePath::new("src/copy.cs").unwrap(),
                span: Span::new(start, end).unwrap(),
                percent: *percent,
            })
            .filter(|hit| hit.percent >= minimum_percent)
            .take(limit as usize)
            .collect())
    }
}

/// Fingerprints every snippet of the language `csharp` as `[7, 8]`; anything else has no pack,
/// and a snippet that says `short` is too short to have fingerprints.
pub struct FakeSnippets;

impl SnippetFingerprinter for FakeSnippets {
    fn fingerprint(&self, language: &LanguageId, source: &str) -> Result<Fingerprints, CodedError> {
        if language.as_str() != "csharp" {
            return Err(CodedError::new(ErrorCode::LanguagePackMissing));
        }
        Ok(if source.contains("short") {
            Fingerprints::default()
        } else {
            prints(&[7, 8])
        })
    }
}

/// A disk with one function of 50 code lines.
pub struct FakeDisk;

/// The fake disk has no text lines: a function never carries the marker of a reasoned exception.
impl SourceText for FakeDisk {
    fn excerpt(
        &self,
        _: &FolderPath,
        _: &RelativePath,
        _: (u32, u32),
        _: (u32, u64),
    ) -> Result<Excerpt, CodedError> {
        Ok(Excerpt {
            lines: Vec::new(),
            truncated: false,
        })
    }
}

impl FileDiscovery for FakeDisk {
    fn discover(
        &self,
        _root: &FolderPath,
        _previous: &[SourceFile],
        _cancel: &CancelToken,
    ) -> Result<Vec<DiscoveredFile>, CodedError> {
        Ok(vec![DiscoveredFile {
            path: RelativePath::new("src/big.cs").unwrap(),
            language: LanguageId::new("csharp").unwrap(),
            content_hash: ContentHash::new("h").unwrap(),
            changed: true,
        }])
    }
}

impl FileAnalyzer for FakeDisk {
    fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
        let file = SourceFile {
            loc: Loc(60),
            content_hash: request.file.content_hash.clone(),
            language: request.file.language.clone(),
            path: request.file.path.clone(),
            snapshot: request.snapshot,
            id: request.ids.file(),
            syntax_problems: Vec::new(),
            legacy_text: false,
        };
        let id = request.ids.symbol().get();
        let mut function = symbol_named(id, SymbolKind::Method, "App.Big.Run");
        function.file = file.id;
        let function_id = function.id;
        let counts = SymbolCounts {
            symbol: function_id,
            loc: Loc(50),
            body: Some(BodyCounts {
                cognitive: Some(20),
                parameters: Some(7),
                literals: Some(3),
                ..BodyCounts::default()
            }),
            counted: true,
        };
        Ok(FileFacts {
            check_names: Vec::new(),
            file,
            symbols: vec![function],
            pending: Vec::new(),
            fingerprints: Vec::new(),
            hashes: Vec::new(),
            counts: vec![counts],
            literal_sites: vec![SymbolLines {
                symbol: function_id,
                lines: vec![4, 4, 9],
            }],
        })
    }
}

pub fn checker() -> Arc<ConventionChecker> {
    let disk = Arc::new(FakeDisk);
    Arc::new(ConventionChecker::new(
        disk.clone(),
        disk.clone(),
        disk,
        Conventions {
            max_function_lines: 40,
            max_cognitive_complexity: 15,
            max_parameters: 5,
            max_constructor_parameters: 0,
            duplicate_similarity_percent: 85,
            duplicate_min_lines: 5,
            duplicate_max_owners: 50,
            test_folders: vec!["tests".to_owned()],
            test_patterns: Vec::new(),
            exempt_calls: Vec::new(),
            allowed_numbers: Vec::new(),
            allowed_strings: Vec::new(),
            disabled_rules: Vec::new(),
            warning_rules: Vec::new(),
            info_rules: Vec::new(),
        },
    ))
}

pub fn tools_with(index: FakeIndex) -> Tools {
    tools_using(index, Arc::new(FakeUsages::default()))
}

pub fn tools_without_prints() -> Tools {
    build(scanned(), Arc::new(FakeUsages::default()), false)
}

fn scanned() -> FakeIndex {
    FakeIndex {
        scanned: true,
        fail: false,
    }
}

pub fn tools_using(index: FakeIndex, usages: Arc<FakeUsages>) -> Tools {
    build(index, usages, true)
}

pub fn tools_scanning(scanner: Arc<FakeScanner>) -> Tools {
    assemble(
        (scanned(), Arc::new(FakeUsages::default()), true),
        scanner,
        Arc::new(FakeToolCheck::default()),
    )
}

fn build(index: FakeIndex, usages: Arc<FakeUsages>, has_prints: bool) -> Tools {
    assemble(
        (index, usages, has_prints),
        Arc::new(FakeScanner::default()),
        Arc::new(FakeToolCheck::default()),
    )
}

/// Tools whose tool check is `check`.
pub fn tools_checking(check: Arc<FakeToolCheck>) -> Tools {
    assemble(
        (scanned(), Arc::new(FakeUsages::default()), true),
        Arc::new(FakeScanner::default()),
        check,
    )
}

fn assemble(
    setup: (FakeIndex, Arc<FakeUsages>, bool),
    scanner: Arc<FakeScanner>,
    tool_check: Arc<FakeToolCheck>,
) -> Tools {
    assemble_with(limits(), setup, scanner, tool_check)
}

/// Tools that may list up to `max_limit` entries, for a test that needs the whole answer.
pub fn tools_listing(max_limit: u32) -> Tools {
    assemble_with(
        McpLimits {
            max_limit,
            ..limits()
        },
        (scanned(), Arc::new(FakeUsages::default()), true),
        Arc::new(FakeScanner::default()),
        Arc::new(FakeToolCheck::default()),
    )
}

fn assemble_with(
    limits: McpLimits,
    setup: (FakeIndex, Arc<FakeUsages>, bool),
    scanner: Arc<FakeScanner>,
    tool_check: Arc<FakeToolCheck>,
) -> Tools {
    assemble_fresh(
        limits,
        setup,
        (scanner, tool_check),
        Arc::new(FakeFreshness::default()),
    )
}

/// Tools that scan with `scanner` and see the project folder as `freshness` says (ADR 0232).
pub fn tools_fresh(scanner: Arc<FakeScanner>, freshness: Arc<FakeFreshness>) -> Tools {
    assemble_fresh(
        limits(),
        (scanned(), Arc::new(FakeUsages::default()), true),
        (scanner, Arc::new(FakeToolCheck::default())),
        freshness,
    )
}

fn assemble_fresh(
    limits: McpLimits,
    (index, usages, has_prints): (FakeIndex, Arc<FakeUsages>, bool),
    (scanner, tool_check): (Arc<FakeScanner>, Arc<FakeToolCheck>),
    freshness: Arc<FakeFreshness>,
) -> Tools {
    assemble_diffs(
        limits,
        (index, usages, has_prints),
        (scanner, tool_check),
        (freshness, Arc::new(FakeDiffs)),
    )
}

/// The tools of a project whose comparison of two scans is `diffs`.
pub fn tools_verifying(
    diffs: Arc<dyn codeskimr_application::compare::ScanDiffs>,
    scanner: Arc<FakeScanner>,
    freshness: Arc<FakeFreshness>,
) -> Tools {
    assemble_diffs(
        limits(),
        (scanned(), Arc::new(FakeUsages::default()), true),
        (scanner, Arc::new(FakeToolCheck::default())),
        (freshness, diffs),
    )
}

fn assemble_diffs(
    limits: McpLimits,
    (index, usages, has_prints): (FakeIndex, Arc<FakeUsages>, bool),
    (scanner, tool_check): (Arc<FakeScanner>, Arc<FakeToolCheck>),
    (freshness, compare): Diffing,
) -> Tools {
    let ports = Ports {
        index: Arc::new(index),
        usages,
        similarity: Arc::new(FakeSimilarity {
            asked: Mutex::default(),
            has_prints,
        }),
        scanner,
        tool_check,
        compare,
        freshness,
        ..base_ports()
    };
    Tools::new(ports, (limits, risks()), PROJECT)
}

/// The freshness of the folder and the comparison of two scans, as a test fixes them.
type Diffing = (
    Arc<FakeFreshness>,
    Arc<dyn codeskimr_application::compare::ScanDiffs>,
);

/// Every port over the fakes, as most tests need them: a scanned project, agents may write
/// nothing. A test replaces the fields it is about.
fn base_ports() -> Ports {
    Ports {
        projects: Arc::new(FakeProjects),
        index: Arc::new(scanned()),
        usages: Arc::new(FakeUsages::default()),
        similarity: Arc::new(FakeSimilarity {
            asked: Mutex::default(),
            has_prints: true,
        }),
        references: Arc::new(FakeReferences),
        places: Arc::new(FakePlaces),
        snippets: Arc::new(FakeSnippets),
        checker: checker(),
        clock: Arc::new(FixedClock),
        scanner: Arc::new(FakeScanner::default()),
        catalog: Arc::new(FakeCatalog),
        tool_check: Arc::new(FakeToolCheck::default()),
        messages: Arc::new(Messages::load().unwrap()),
        keys: Arc::new(FakeKeys),
        key_sources: key_sources(),
        annotations: Arc::new(FakeAnnotations::default()),
        instructions: instruction_service(&Arc::new(MemoryInstructions::default())),
        architecture: architecture_service(ArchitectureWrite::Off).0,
        reports: Arc::new(FakeReports),
        history: Arc::new(FakeHistory),
        unused: Arc::new(FakeUnused),
        test_reach: reach(),
        rules: Arc::new(FakeRules),
        bridges: Arc::new(FakeBridges),
        compare: Arc::new(FakeDiffs),
        mentions: Arc::new(FakeMentions),
        text: Arc::new(FakeText),
        roots: Arc::new(FakeRoots),
        pattern_languages: Arc::new(judged_languages()),
        drift: Arc::new(FakeDrift),
        freshness: Arc::new(FakeFreshness::default()),
        explanations: Arc::new(MemoryAgentExplanations::default()),
        tool_switches: Arc::new(MemoryToolSwitches::default()),
        work_plans: plan_desk(true),
    }
}

pub fn tools() -> Tools {
    tools_with(FakeIndex {
        scanned: true,
        fail: false,
    })
}

/// The languages of the project: C# and Go.
pub struct FakeCatalog;

impl ProjectCatalog for FakeCatalog {
    fn overviews(&self) -> Result<Vec<ProjectOverview>, CodedError> {
        Ok(vec![ProjectOverview {
            project: FakeProjects.project(PROJECT)?,
            latest: None,
            types: 0,
            languages: Vec::new(),
            warnings: Vec::new(),
            left_out: Vec::new(),
            removing: false,
            database: None,
        }])
    }

    fn languages(&self, _id: ProjectId) -> Result<Vec<LanguageShare>, CodedError> {
        Ok(["csharp", "go"]
            .into_iter()
            .map(|name| LanguageShare {
                language: LanguageId::new(name).unwrap(),
                files: 3,
                loc: 120,
                symbols: 30,
                parse_micros: None,
            })
            .collect())
    }

    fn syntax_error_files(&self, _id: ProjectId) -> Result<Vec<SyntaxErrorFile>, CodedError> {
        Ok(vec![
            SyntaxErrorFile {
                path: RelativePath::new("src/Broken.cs").unwrap(),
                language: LanguageId::new("csharp").unwrap(),
                loc: 12,
                symbol: Some(SyntaxErrorSymbol {
                    id: 1,
                    name: "Demo.Broken".to_owned(),
                    kind: "class".to_owned(),
                }),
                problems: vec![SyntaxProblem {
                    kind: SyntaxProblemKind::Missing,
                    line: 4,
                    column: 11,
                    detail: ";".to_owned(),
                    snippet: "    int x = 1".to_owned(),
                }],
            },
            SyntaxErrorFile {
                path: RelativePath::new("src/Empty.cs").unwrap(),
                language: LanguageId::new("csharp").unwrap(),
                loc: 3,
                symbol: None,
                problems: Vec::new(),
            },
        ])
    }

    fn database_sizes(&self, _: ProjectId) -> Result<DatabaseSizes, CodedError> {
        Ok(DatabaseSizes::default())
    }

    fn compact(&self, _: ProjectId, _: FreeSpace<'_>) -> Result<Compaction, CodedError> {
        Ok(Compaction::default())
    }
}

/// A stored report of a browser scan at level 2: C# checked in part, Go without its tools, and
/// Rust not confirmed.
pub struct FakeReports;

impl ScanReportStore for FakeReports {
    fn store_report(&self, _write: &ReportWrite) -> Result<(), CodedError> {
        Err(CodedError::new(ErrorCode::DatabaseFailed))
    }

    fn report(&self, _project: ProjectId) -> Result<Option<ScanReport>, CodedError> {
        let line = |language: &str, outcome| LanguageLine {
            language: LanguageId::new(language).unwrap(),
            outcome,
            at: None,
        };
        Ok(Some(ScanReport {
            last: LastScan {
                at: Timestamp(500),
                changed_at: Timestamp(500),
                level: ScanLevel::Two,
                origin: ScanOrigin::Browser,
            },
            level2: Some(Level2Report {
                at: Timestamp(510),
                origin: ScanOrigin::Browser,
                languages: vec![
                    line(
                        "csharp",
                        LanguageOutcome::Checked {
                            files: 7,
                            stale: 2,
                            failed_workspaces: 1,
                        },
                    ),
                    line("go", LanguageOutcome::Skipped(SkipReason::ToolsUnavailable)),
                    line("rust", LanguageOutcome::Skipped(SkipReason::NotConfirmed)),
                ],
            }),
        }))
    }
}

/// A tool check with a fixed answer that counts how often it ran.
pub struct FakeToolCheck {
    pub states: Vec<(&'static str, ToolState)>,
    pub runs: Mutex<u32>,
    pub fail: bool,
}

impl Default for FakeToolCheck {
    /// The indexer is not installed, the SDK is.
    fn default() -> Self {
        Self::with(&[
            ("scip-dotnet", ToolState::Missing),
            ("dotnet", ToolState::Ready),
        ])
    }
}

impl FakeToolCheck {
    pub fn with(states: &[(&'static str, ToolState)]) -> Self {
        Self {
            states: states.to_vec(),
            runs: Mutex::new(0),
            fail: false,
        }
    }
}

impl ProjectToolCheck for FakeToolCheck {
    fn check(&self, _project: ProjectId) -> Result<ToolReport, CodedError> {
        *self.runs.lock().unwrap() += 1;
        if self.fail {
            return Err(CodedError::new(ErrorCode::UnexpectedInternalError));
        }
        let finding = |(tool, state): &(&str, ToolState)| ToolFinding {
            language: LanguageId::new("csharp").unwrap(),
            tool: (*tool).to_owned(),
            role: if *tool == "dotnet" {
                ToolRole::Toolchain
            } else {
                ToolRole::Indexer
            },
            state: *state,
            found: (*state == ToolState::Ready).then(|| "8.0.404".to_owned()),
            required: Some("9.0.100".to_owned()),
            purpose_key: format!("tool-{tool}-purpose"),
            install_key: format!("tool-{tool}-install"),
        };
        Ok(ToolReport {
            checked_at: Timestamp(NOW),
            findings: self.states.iter().map(finding).collect(),
        })
    }

    fn stored(&self, _project: ProjectId) -> Result<Option<ToolReport>, CodedError> {
        self.check(PROJECT).map(Some)
    }
}

pub fn key_sources() -> KeySources {
    KeySources {
        config_folders: vec!["config".to_owned()],
        i18n_folders: vec!["locales".to_owned()],
        max_files: 10,
        max_file_kb: 1,
        max_depth: 2,
    }
}

/// The symbols without a usage: a private function, a public class, one that the exception list
/// takes out, and one test symbol that is only there when the question asks for test code.
pub struct FakeUnused;

/// The questions about the reach of the tests, answered by `FakeReach`.
fn reach() -> Arc<codeskimr_application::test_reach::TestReach> {
    Arc::new(codeskimr_application::test_reach::TestReach::new(
        Arc::new(FakeReach),
        &Config::resolve(&[]).unwrap(),
    ))
}

/// Two symbols by reach, and one test that reaches the symbol 7 in three steps.
pub struct FakeReach;

fn reach_fact(id: u64, name: &str) -> codeskimr_domain::SymbolFacts {
    codeskimr_domain::SymbolFacts {
        id: SymbolId::new(id),
        name: SymbolName::new(name).unwrap(),
        qualified_name: QualifiedName::new(format!("App.{name}")).unwrap(),
        kind: SymbolKind::Method,
        parent: None,
        visibility: Some(Visibility::Public),
        path: RelativePath::new("src/app.cs").unwrap(),
        language: LanguageId::new("csharp").unwrap(),
        test: false,
        overrides: false,
        entry: false,
        usage: codeskimr_domain::UsageTally {
            certain: 2,
            total: 3,
        },
        test_usage: codeskimr_domain::UsageTally::default(),
        measures: codeskimr_domain::Measures::default(),
    }
}

impl codeskimr_application::ports::TestReachIndex for FakeReach {
    fn untested(
        &self,
        _: SnapshotId,
        query: &codeskimr_application::ports::UntestedQuery,
        _: codeskimr_application::ports::StatisticsSetup<'_>,
    ) -> Result<codeskimr_application::ports::UntestedPage, CodedError> {
        use codeskimr_application::ports::{ReachFilter, UntestedRow};
        let all = [
            (1, "Orphan", None),
            (2, "Far", Some(4)),
            (3, "Near", Some(1)),
        ];
        let rows: Vec<UntestedRow> = all
            .iter()
            .filter(|(.., distance)| match query.filter {
                ReachFilter::All => true,
                ReachFilter::NotReached => distance.is_none(),
                ReachFilter::IndirectOnly => distance.is_some_and(|steps| steps > 2),
                ReachFilter::NeedsTest => distance.is_none_or(|steps| steps > 2),
            })
            .map(|(id, name, distance)| UntestedRow {
                facts: reach_fact(*id, name),
                distance: *distance,
                checked: distance.is_some(),
                state: codeskimr_domain::ReachState::of(*distance, 2),
            })
            .collect();
        Ok(codeskimr_application::ports::UntestedPage {
            not_counted: false,
            count_failed: false,
            totals: codeskimr_application::ports::ReachTotals {
                symbols: 3,
                direct: 1,
                indirect: 1,
                not_reached: 1,
                not_reached_public: 1,
                tests: 5,
            },
            matching: rows.len(),
            rows: rows
                .into_iter()
                .skip(query.offset)
                .take(query.limit)
                .collect(),
        })
    }

    fn tests_for(
        &self,
        _: SnapshotId,
        symbol: SymbolId,
        _: (bool, usize),
        _: codeskimr_application::ports::StatisticsSetup<'_>,
    ) -> Result<(usize, Vec<codeskimr_application::ports::TestHit>), CodedError> {
        if ![1, 7, 10].contains(&symbol.get()) {
            return Ok((0, Vec::new()));
        }
        let near = codeskimr_application::ports::TestHit {
            id: SymbolId::new(91),
            qualified_name: QualifiedName::new("AppTests.Guesses").unwrap(),
            path: RelativePath::new("tests/app_tests.cs").unwrap(),
            distance: 1,
            checked: false,
            first_step: None,
        };
        if symbol.get() == 1 {
            let mut hits = vec![near];
            hits.push(codeskimr_application::ports::TestHit {
                id: SymbolId::new(90),
                qualified_name: QualifiedName::new("AppTests.Runs").unwrap(),
                path: RelativePath::new("tests/app_tests.cs").unwrap(),
                distance: 3,
                checked: true,
                first_step: Some(QualifiedName::new("App.Entry").unwrap()),
            });
            return Ok((2, hits));
        }
        Ok((
            1,
            vec![codeskimr_application::ports::TestHit {
                id: SymbolId::new(90),
                qualified_name: QualifiedName::new("AppTests.Runs").unwrap(),
                path: RelativePath::new("tests/app_tests.cs").unwrap(),
                distance: 3,
                checked: true,
                first_step: Some(QualifiedName::new("App.Entry").unwrap()),
            }],
        ))
    }
}

/// The language whose question the fake answers with the failure of a broken exception list.
pub const BROKEN_LIST: &str = "brokenlist";

fn finding(id: u64, name: &str, assessment: Assessment, test: bool) -> Finding {
    Finding {
        id: SymbolId::new(id),
        name: name.to_owned(),
        qualified_name: format!("Demo.{name}"),
        kind: SymbolKind::Method,
        path: "src/Demo.cs".to_owned(),
        language: "csharp".to_owned(),
        assessment,
        reason: match assessment {
            Assessment::Likely => UnusedReason::Private,
            Assessment::Public => UnusedReason::Public,
            Assessment::Approximate => UnusedReason::Approximate,
        },
        test,
    }
}

impl UnusedSymbols for FakeUnused {
    fn unused(
        &self,
        _: &Project,
        _: SnapshotId,
        query: &RankingQuery,
    ) -> Result<Findings, CodedError> {
        // A question about this language stands for a project whose exception list is invalid.
        if query
            .language
            .as_ref()
            .is_some_and(|id| id.as_str() == BROKEN_LIST)
        {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let mut kept = vec![
            finding(1, "Orphan", Assessment::Likely, false),
            finding(2, "Spare", Assessment::Public, false),
        ];
        if query.include_tests {
            kept.push(finding(3, "Runs", Assessment::Likely, true));
        }
        Ok(Findings {
            kept,
            left_out: vec![(
                finding(4, "Migrate", Assessment::Likely, false),
                UnusedIgnore {
                    paths: Vec::new(),
                    symbols: vec!["*.Migrate".to_owned()],
                    reason: "called by the migration tool".to_owned(),
                },
            )],
            tests_hidden: usize::from(!query.include_tests),
        })
    }
}

const BRIDGES: &str = r#"
[[bridges.rule]]
name = "orders"
kind = "route"
contract = "GET /api/orders"
[bridges.rule.provider]
symbols = ["App.Order"]
[bridges.rule.consumer]
symbols = ["App.Domain.Invoice"]

[[bridges.rule]]
name = "wide"
kind = "name"
contract = "everything"
[bridges.rule.provider]
symbols = ["*"]
[bridges.rule.consumer]
symbols = ["*"]
"#;

/// Two bridge rules: `orders` links the consumer 5 to the provider 1, `wide` made too many links.
pub struct FakeBridges;

thread_local! {
    static BROKEN_PROJECT_FILE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    static NO_BRIDGE_RULES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes the project of this thread's tools have no bridge rules at all.
pub fn have_no_bridge_rules() {
    NO_BRIDGE_RULES.with(|none| none.set(true));
}

/// Makes the bridges of this thread's tools fail as if the project file could not be read.
pub fn break_the_project_file() {
    BROKEN_PROJECT_FILE.with(|broken| broken.set(true));
}

use codeskimr_application::bridges::{BridgeLink, RuleOutcome};

impl codeskimr_application::bridges::BridgeLinks for FakeBridges {
    fn judged(
        &self,
        bridges: &codeskimr_application::config::Bridges,
        _: SnapshotId,
    ) -> Result<codeskimr_application::bridges::BridgeView, CodedError> {
        Ok(codeskimr_application::bridges::BridgeView {
            bridges: bridges.clone(),
            outcomes: Arc::new(Vec::new()),
        })
    }

    fn rules(
        &self,
        project: &Project,
    ) -> Result<codeskimr_application::config::Bridges, CodedError> {
        Ok(self.view(project, SnapshotId::new(1))?.bridges)
    }

    fn view(
        &self,
        _: &Project,
        _: SnapshotId,
    ) -> Result<codeskimr_application::bridges::BridgeView, CodedError> {
        if BROKEN_PROJECT_FILE.with(std::cell::Cell::get) {
            return Err(CodedError::new(ErrorCode::ConfigParseFailed));
        }
        if NO_BRIDGE_RULES.with(std::cell::Cell::get) {
            let none = Config::resolve(&[]).unwrap().bridges;
            return Ok(codeskimr_application::bridges::BridgeView {
                bridges: none,
                outcomes: Arc::new(Vec::new()),
            });
        }
        let layer = ConfigLayer::parse(LayerSource::Project, BRIDGES).unwrap();
        let bridges = Config::resolve(&[layer]).unwrap().bridges;
        let linked = RuleOutcome::Linked(vec![BridgeLink {
            rule: "orders".to_owned(),
            from: SymbolId::new(5),
            to: SymbolId::new(1),
        }]);
        let wide = RuleOutcome::TooWide {
            rule: "wide".to_owned(),
            links: 900,
        };
        Ok(codeskimr_application::bridges::BridgeView {
            bridges,
            outcomes: Arc::new(vec![linked, wide]),
        })
    }
}

/// The architecture rules of the project: one `forbid` rule that two references break, one of
/// them held as an old burden by the state of the project.
pub struct FakeRules;

const RULES: &str = "[[rules.forbid]]\nfrom = \"Shop.Reports\"\nto = \"Shop.Checkout\"\n";
const HELD: &str = "held_on = \"2026-11-25\"\n\n[[entries]]\nrule = \"forbid:Shop.Reports>Shop.Checkout\"\nfrom = \"Shop.Reports.A.Old\"\nto = \"Shop.Checkout.Cart.Total\"\n";

struct Refs;

impl codeskimr_application::ports::ReferencePlaces for Refs {
    fn for_each_reference(
        &self,
        _: SnapshotId,
        visit: &mut dyn FnMut(codeskimr_application::ports::ReferencePlace),
    ) -> Result<(), CodedError> {
        for (line, from) in [(3, "Shop.Reports.A.Old"), (9, "Shop.Reports.A.Fresh")] {
            let at = codeskimr_domain::Position { line, column: 4 };
            visit(codeskimr_application::ports::ReferencePlace {
                path: RelativePath::new("Reports/A.cs").unwrap(),
                span: codeskimr_domain::Span::new(at, at).unwrap(),
                from: codeskimr_domain::QualifiedName::new(from).unwrap(),
                to: codeskimr_domain::QualifiedName::new("Shop.Checkout.Cart.Total").unwrap(),
            });
        }
        Ok(())
    }

    fn for_each_uncertain_reference(
        &self,
        _: SnapshotId,
        visit: &mut dyn FnMut(codeskimr_application::ports::ReferencePlace),
    ) -> Result<(), CodedError> {
        let at = codeskimr_domain::Position {
            line: 14,
            column: 4,
        };
        visit(codeskimr_application::ports::ReferencePlace {
            path: RelativePath::new("Reports/B.cs").unwrap(),
            span: codeskimr_domain::Span::new(at, at).unwrap(),
            from: codeskimr_domain::QualifiedName::new("Shop.Reports.B.Maybe").unwrap(),
            to: codeskimr_domain::QualifiedName::new("Shop.Checkout.Cart.Total").unwrap(),
        });
        Ok(())
    }

    fn namespaces(&self, _: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Ok(NamespaceGraph::default())
    }
}

impl codeskimr_application::rules::RulesChecks for FakeRules {
    fn check(
        &self,
        _: &Project,
        snapshot: SnapshotId,
    ) -> Result<codeskimr_application::rules::RulesReport, CodedError> {
        let layer = ConfigLayer::parse(LayerSource::Project, RULES).unwrap();
        let rules = Config::resolve(&[layer]).unwrap().rules;
        let held = codeskimr_application::rules::Baseline::parse(HELD)?;
        codeskimr_application::rules::report_covered(&rules, &[], Some(&held), &Refs, snapshot)
    }
}

/// The keys of the project: two configuration keys and one translation key.
pub struct FakeKeys;

impl ProjectKeys for FakeKeys {
    fn keys(&self, _: &FolderPath, _: &KeySearch) -> Result<Vec<KeyEntry>, CodedError> {
        let key = |name: &str, kind, path: &str, line| KeyEntry {
            name: name.to_owned(),
            kind,
            path: RelativePath::new(path).unwrap(),
            line,
        };
        Ok(vec![
            key(
                "mcp.default_limit",
                KeyKind::Config,
                "config/default.toml",
                4,
            ),
            key("mcp.max_limit", KeyKind::Config, "config/default.toml", 5),
            key("error-LIMIT-1", KeyKind::I18n, "locales/en/errors.ftl", 0),
            key("other.setting", KeyKind::Config, "config/default.toml", 9),
        ])
    }
}

/// Annotations and alerts that a test hands to the tools; nothing can be written to it.
#[derive(Default)]
pub struct FakeAnnotations {
    pub annotations: Vec<Annotation>,
    pub alerts: Vec<Alert>,
}

fn read_only<T>() -> Result<T, CodedError> {
    Err(CodedError::new(ErrorCode::UnexpectedInternalError))
}

impl AnnotationStore for FakeAnnotations {
    fn create_annotation(&self, _creation: &AnnotationCreation) -> Result<Annotation, CodedError> {
        read_only()
    }

    fn update_annotation(&self, _update: &AnnotationUpdate) -> Result<Annotation, CodedError> {
        read_only()
    }

    fn delete_annotation(&self, _id: AnnotationId) -> Result<(), CodedError> {
        read_only()
    }

    fn list_annotations(&self, filter: &AnnotationFilter) -> Result<Vec<Annotation>, CodedError> {
        Ok(self
            .annotations
            .iter()
            .filter(|found| {
                found.project == filter.project
                    && filter.kind.is_none_or(|kind| found.content.kind == kind)
                    && filter
                        .target
                        .as_ref()
                        .is_none_or(|target| &found.target == target)
            })
            .cloned()
            .collect())
    }

    fn refresh_targets(
        &self,
        _project: ProjectId,
        _snapshot: SnapshotId,
    ) -> Result<u64, CodedError> {
        read_only()
    }

    fn baseline(&self, _annotation: AnnotationId) -> Result<Option<SymbolBaseline>, CodedError> {
        read_only()
    }

    fn store_baseline(
        &self,
        _annotation: AnnotationId,
        _baseline: &SymbolBaseline,
    ) -> Result<(), CodedError> {
        read_only()
    }

    fn raise_alert(&self, _raise: &AlertRaise) -> Result<Alert, CodedError> {
        read_only()
    }

    fn accepted_losses(&self, _project: ProjectId) -> Result<Vec<AcceptedLoss>, CodedError> {
        Ok(Vec::new())
    }

    fn list_alerts(&self, filter: &AlertFilter) -> Result<Vec<Alert>, CodedError> {
        let mine: Vec<&Annotation> = self
            .annotations
            .iter()
            .filter(|found| found.project == filter.project)
            .collect();
        Ok(self
            .alerts
            .iter()
            .filter(|alert| {
                mine.iter().any(|found| found.id == alert.annotation)
                    && filter.state.is_none_or(|state| alert.state == state)
            })
            .cloned()
            .collect())
    }

    fn dismiss_alert(&self, _dismissal: &AlertDismissal) -> Result<Alert, CodedError> {
        read_only()
    }

    fn purge_dismissed(&self, _purge: &AlertPurge) -> Result<u64, CodedError> {
        read_only()
    }
}

/// Tools over the same fakes, with these annotations and alerts.
pub fn tools_annotated(annotations: FakeAnnotations) -> Tools {
    tools_over(
        annotations,
        instruction_service(&Arc::new(MemoryInstructions::default())),
    )
}

/// The service of the instructions over `store`, with the fixed clock and no redaction.
pub fn instruction_service(store: &Arc<MemoryInstructions>) -> Arc<InstructionService> {
    Arc::new(InstructionService::new(
        (store.clone(), store.clone()),
        Arc::new(NoRedaction),
        Arc::new(FixedClock),
    ))
}

/// The service of the instructions over `store`, where `PROJECT` is a sub project of
/// `MAIN_PROJECT` (ADR 0269).
pub fn grouped_instruction_service(store: &Arc<MemoryInstructions>) -> Arc<InstructionService> {
    let service = InstructionService::new(
        (store.clone(), store.clone()),
        Arc::new(NoRedaction),
        Arc::new(FixedClock),
    );
    Arc::new(service.with_groups(Arc::new(PlacedGroups {
        sub: PROJECT,
        main: MAIN_PROJECT,
    })))
}

/// Tools over the same fakes, with these annotations and this service of the instructions.
pub fn tools_over(annotations: FakeAnnotations, instructions: Arc<InstructionService>) -> Tools {
    tools_architecture(
        annotations,
        instructions,
        architecture_service(ArchitectureWrite::Off).0,
    )
}

/// Tools over the same fakes in a project whose settings let agents write instructions (as
/// proposals) and strengthen the layers and rules, so the list offers every writing tool.
pub fn tools_that_may_write() -> Tools {
    tools_explaining_in(explaining(Vec::new()))
}

/// Tools that let agents write everything, over this store of explanations.
pub fn tools_explaining_in(explained: Arc<MemoryAgentExplanations>) -> Tools {
    let service = instruction_service(&Arc::new(MemoryInstructions::default()));
    service
        .set_agent_write(PROJECT, AgentWrite::Proposal)
        .unwrap();
    tools_explaining(
        (
            FakeAnnotations::default(),
            service,
            architecture_service(ArchitectureWrite::Strengthen).0,
        ),
        explained,
    )
}

/// A store that knows these symbols (id and target) and has `explain.agent_write` on.
pub fn explaining(
    symbols: Vec<(u64, codeskimr_application::ports::SymbolTarget)>,
) -> Arc<MemoryAgentExplanations> {
    explaining_over(MemoryAgentExplanations::default(), symbols)
}

/// Like `explaining`, over a store that already knows an older snapshot.
pub fn explaining_over(
    older: MemoryAgentExplanations,
    symbols: Vec<(u64, codeskimr_application::ports::SymbolTarget)>,
) -> Arc<MemoryAgentExplanations> {
    older.set_symbols(symbols);
    older
        .set_explain_agent_write(PROJECT, ExplainAgentWrite::On)
        .unwrap();
    Arc::new(older)
}

/// The project file and the setting of the layers and rules, in memory (ADR 0188).
pub struct MemoryArchitecture {
    mode: Mutex<ArchitectureWrite>,
    /// The text of `.codeskimr.toml`.
    pub file: Mutex<String>,
}

impl ArchitectureSettings for MemoryArchitecture {
    fn architecture_write(&self, _: ProjectId) -> Result<ArchitectureWrite, CodedError> {
        Ok(*self.mode.lock().unwrap())
    }
    fn set_architecture_write(&self, _: ProjectId, v: ArchitectureWrite) -> Result<(), CodedError> {
        *self.mode.lock().unwrap() = v;
        Ok(())
    }
}

impl ProjectFileText for MemoryArchitecture {
    fn read(&self, _: ProjectId) -> Result<FileText, CodedError> {
        let text = self.file.lock().unwrap().clone();
        Ok(FileText {
            version: format!("{}:{text}", text.len()),
            text,
        })
    }
    fn replace(&self, project: ProjectId, expected: &str, text: &str) -> Result<(), CodedError> {
        if self.read(project)?.version != expected {
            return Err(CodedError::new(ErrorCode::ProjectFileChanged));
        }
        *self.file.lock().unwrap() = text.to_owned();
        Ok(())
    }
}

/// The edits of layers and rules over a file in memory with two layers and the cycle rule.
pub fn architecture_service(
    mode: ArchitectureWrite,
) -> (Arc<ArchitectureEdits>, Arc<MemoryArchitecture>) {
    let memory = Arc::new(MemoryArchitecture {
        mode: Mutex::new(mode),
        file: Mutex::new(ARCHITECTURE_FILE.to_owned()),
    });
    (
        Arc::new(ArchitectureEdits::new(memory.clone(), memory.clone())),
        memory,
    )
}

/// The project file the tests of `edit_architecture` start from.
pub const ARCHITECTURE_FILE: &str = "# notes of the team\n[[layers]]\nname = \"ui\"\nnamespaces = [\"app.ui\"]\n\n[[layers]]\nname = \"core\"\nnamespaces = [\"app.core\"]\n\n[rules]\ncycles = \"deny\"\n";

/// Tools over the same fakes, with these annotations, instructions and architecture edits.
pub fn tools_architecture(
    annotations: FakeAnnotations,
    instructions: Arc<InstructionService>,
    architecture: Arc<ArchitectureEdits>,
) -> Tools {
    tools_explaining(
        (annotations, instructions, architecture),
        Arc::new(MemoryAgentExplanations::default()),
    )
}

/// The annotations, instructions and architecture edits that a set of tools is built over.
pub type Writers = (
    FakeAnnotations,
    Arc<InstructionService>,
    Arc<ArchitectureEdits>,
);

/// Like `tools_architecture`, over this store of the explanations that agents write.
pub fn tools_explaining(writers: Writers, explained: Arc<MemoryAgentExplanations>) -> Tools {
    let (annotations, instructions, architecture) = writers;
    let ports = Ports {
        annotations: Arc::new(annotations),
        instructions,
        architecture,
        explanations: explained,
        tool_switches: writing_switched_on(),
        ..base_ports()
    };
    Tools::new(ports, (limits(), risks()), PROJECT)
}

/// The switches of a project that has switched its three writing tools on, so that the older
/// settings of the fixtures decide (ADR 0295).
pub fn writing_switched_on() -> Arc<MemoryToolSwitches> {
    let switches = MemoryToolSwitches::default();
    for tool in [
        "edit_architecture",
        "write_instruction",
        "sync_explanations",
    ] {
        switches.set_project_switch(PROJECT, tool, true).unwrap();
    }
    Arc::new(switches)
}

/// Reads a made-up line for every line asked: `code at <path>:<line>`.
pub struct FakeText;

impl SourceText for FakeText {
    fn excerpt(
        &self,
        _: &FolderPath,
        path: &RelativePath,
        (first, last): (u32, u32),
        _: (u32, u64),
    ) -> Result<Excerpt, CodedError> {
        Ok(Excerpt {
            lines: (first..=last)
                .map(|line| format!("  code at {}:{line}  ", path.as_str()))
                .collect(),
            truncated: false,
        })
    }
}

/// Finds the old name in a configuration file and in a document, and in the line of the usage.
pub struct FakeMentions;

impl codeskimr_application::ports::NameMentions for FakeMentions {
    fn mentions(
        &self,
        _root: &codeskimr_domain::FolderPath,
        name: &str,
        limits: &codeskimr_application::ports::MentionLimits,
        except: &std::collections::HashSet<(String, u32)>,
    ) -> Result<codeskimr_application::ports::Mentions, CodedError> {
        let lines = [
            ("src/app/service.cs", 11, format!("var x = {name}.Total();")),
            ("config/app.json", 2, format!("\"audit\": [\"{name}\"]")),
            ("docs/api.md", 119, format!("POST /orders calls {name}")),
        ];
        let all: Vec<_> = lines
            .into_iter()
            .filter(|(path, line, _)| !except.contains(&((*path).to_owned(), *line)))
            .map(|(path, line, text)| codeskimr_application::ports::Mention {
                path: RelativePath::new(path).unwrap(),
                line,
                text,
            })
            .collect();
        Ok(codeskimr_application::ports::Mentions {
            total: all.len(),
            items: all.into_iter().take(limits.max_items).collect(),
            skipped: 0,
        })
    }
}

/// The comparison of the two newest scans: one removed method whose two usages are listed, one of
/// them adapted and one on the checklist. A base that equals the target is the wrong order.
pub struct FakeDiffs;

fn scan_entry(id: u64) -> codeskimr_application::ports::ScanEntry {
    codeskimr_application::ports::ScanEntry {
        scan: id,
        snapshot: SnapshotId::new(id),
        created: codeskimr_domain::Timestamp(1_700_000_000 + i64::try_from(id).unwrap()),
        commit: None,
        refs: codeskimr_domain::ScanRefs::default(),
        release: None,
        base_scan: false,
        mode: codeskimr_domain::ScanMode::Full,
        files: 4,
        symbols: 9,
        duration_ms: Some(120),
        files_changed: Some(1),
        program_version: None,
        origin: None,
        steps: Vec::new(),
        wrote: true,
    }
}

fn method(id: u64, name: &str) -> codeskimr_domain::SymbolFact {
    codeskimr_domain::SymbolFact {
        id: codeskimr_domain::SymbolId::new(id),
        kind: codeskimr_domain::SymbolKind::Method,
        qualified_name: codeskimr_domain::QualifiedName::new(name).unwrap(),
        signature: Some("void Pay(int amount)".to_owned()),
        visibility: Some(codeskimr_domain::Visibility::Public),
        path: RelativePath::new("Checkout/Cart.cs").unwrap(),
        content_hash: None,
    }
}

fn usage(
    line: u32,
    status: codeskimr_application::compare::UsageStatus,
    confidence: codeskimr_domain::Confidence,
) -> codeskimr_application::compare::ImpactUsage {
    let at = codeskimr_domain::Position { line, column: 4 };
    codeskimr_application::compare::ImpactUsage {
        from: codeskimr_application::ports::SymbolLabel {
            id: codeskimr_domain::SymbolId::new(50 + u64::from(line)),
            qualified_name: codeskimr_domain::QualifiedName::new("Shop.Orders.Place").unwrap(),
            kind: codeskimr_domain::SymbolKind::Method,
        },
        path: RelativePath::new("Orders/Place.cs").unwrap(),
        reference: codeskimr_domain::Reference {
            id: codeskimr_domain::ReferenceId::new(u64::from(line)),
            from: codeskimr_domain::SymbolId::new(50),
            to: codeskimr_domain::SymbolId::new(7),
            file: codeskimr_domain::FileId::new(1),
            span: codeskimr_domain::Span::new(at, at).unwrap(),
            kind: codeskimr_domain::ReferenceKind::Call,
            confidence,
            verified: false,
        },
        status,
        line_in_holder: None,
    }
}

/// The impact of the removed symbol: its two usages, one of them not touched.
fn sample_impact(
    removed: codeskimr_domain::SymbolFact,
) -> codeskimr_application::compare::SymbolImpact {
    use codeskimr_application::compare::{Listed, SymbolImpact, UsageStatus};
    use codeskimr_domain::{Confidence, ImpactCause, ImpactSubject};
    let usages = vec![
        usage(10, UsageStatus::NotTouched, Confidence::Certain),
        usage(20, UsageStatus::Adapted, Confidence::Probable),
    ];
    SymbolImpact {
        subject: ImpactSubject {
            symbol: removed,
            cause: ImpactCause::Removed,
            moved_to: None,
        },
        usages: Listed::cut(usages, 1),
        bridged: Listed::cut(Vec::new(), 1),
    }
}

fn sample_comparison(
    request: &codeskimr_application::compare::ComparisonRequest,
) -> codeskimr_application::compare::ScanComparison {
    use codeskimr_application::compare::{Impact, LayerChanges, Listed};
    let removed = method(7, "Shop.Checkout.Cart.Pay");
    // The filter by name is the one part of the filter this stand-in honours, so that a test can
    // see that the tool passes it on; the real filter is tested with the use case.
    let wanted = request.filter.name.to_lowercase();
    let kept: Vec<_> = std::iter::once(removed)
        .filter(|symbol| {
            symbol
                .qualified_name
                .as_str()
                .to_lowercase()
                .contains(&wanted)
        })
        .collect();
    codeskimr_application::compare::ScanComparison {
        project: PROJECT,
        base: scan_entry(request.base.map_or(1, SnapshotId::get)),
        target: scan_entry(request.target.map_or(2, SnapshotId::get)),
        added: Listed::cut(Vec::new(), 10),
        removed: Listed::cut(kept.clone(), 10),
        changed: Listed::cut(Vec::new(), 10),
        moved: Listed::cut(Vec::new(), 10),
        critical: Vec::new(),
        layers: LayerChanges::default(),
        impact: request.with_impact.then(|| Impact {
            symbols: Listed::cut(kept.into_iter().map(sample_impact).collect(), 10),
            content_usages: std::collections::HashMap::new(),
        }),
        in_between: std::collections::BTreeMap::new(),
        risk: Vec::new(),
        new_finding_checked: false,
    }
}

impl codeskimr_application::compare::ScanDiffs for FakeDiffs {
    fn compare(
        &self,
        request: &codeskimr_application::compare::ComparisonRequest,
    ) -> Result<codeskimr_application::compare::ScanComparison, CodedError> {
        if request.base.is_some() && request.base == request.target {
            return Err(CodedError::new(
                codeskimr_codes::ErrorCode::ComparisonOrderInvalid,
            ));
        }
        Ok(sample_comparison(request))
    }

    fn compare_metrics(
        &self,
        request: &codeskimr_application::compare::MetricsRequest,
    ) -> Result<codeskimr_application::compare::MetricComparison, CodedError> {
        Ok(sample_metrics(request))
    }
}

/// One object that got worse between the two scans the request names.
fn sample_metrics(
    request: &codeskimr_application::compare::MetricsRequest,
) -> codeskimr_application::compare::MetricComparison {
    use codeskimr_application::compare::{Listed, MetricComparison};
    use codeskimr_domain::{
        Crossing, MetricChange, MetricFact, MetricKind, MetricMove, MetricValues, MoveDirection,
        QualifiedName, RelativePath, SymbolKind, Verdict,
    };
    let fact = |cc| MetricFact {
        kind: SymbolKind::Method,
        qualified_name: QualifiedName::new("Shop.Checkout.Cart.Pay").unwrap(),
        signature: None,
        path: RelativePath::new("src/cart.cs").unwrap(),
        values: MetricValues {
            cc: Some(cc),
            ..MetricValues::default()
        },
    };
    let worse = MetricChange {
        base: fact(6.0),
        target: fact(14.0),
        moves: vec![MetricMove {
            kind: MetricKind::CyclomaticComplexity,
            from: 6.0,
            to: 14.0,
            direction: MoveDirection::Worse,
            crossing: Some(Crossing::IntoPoor),
        }],
        verdict: Verdict::Worse,
    };
    MetricComparison {
        project: PROJECT,
        base: scan_entry(request.base.map_or(1, SnapshotId::get)),
        target: scan_entry(request.target.map_or(2, SnapshotId::get)),
        level: request.level,
        looked_at: 40,
        worse: Listed::cut(vec![worse], 10),
        better: Listed::cut(Vec::new(), 10),
    }
}

/// The languages the fake packs judge: those whose files the pattern tests use.
fn judged_languages() -> codeskimr_application::ports::FixedPatternLanguages {
    codeskimr_application::ports::FixedPatternLanguages(
        ["rust", "typescript"]
            .map(str::to_owned)
            .into_iter()
            .collect(),
    )
}

/// Two points of the drift: the newer scan has one layer violation less and a new program version.
pub struct FakeDrift;

impl codeskimr_application::drift::DriftHistory for FakeDrift {
    fn drift_points(
        &self,
        project: codeskimr_domain::ProjectId,
    ) -> Result<
        Vec<codeskimr_application::drift::DriftPoint>,
        codeskimr_application::error::CodedError,
    > {
        if project != PROJECT {
            return Err(codeskimr_application::error::CodedError::new(
                codeskimr_codes::ErrorCode::ProjectNotFound,
            ));
        }
        let point = |created, version: &str, new| codeskimr_application::drift::DriftPoint {
            created,
            program_version: version.to_owned(),
            layer_violations_new: new,
            layer_violations_old: Some(3),
            module_cycles: Some(1),
            ce_sum: 40,
            rules_digest: Some("d".to_owned()),
        };
        Ok(vec![
            point(1_000, "1.0.0", Some(4)),
            point(2_000, "1.1.0", Some(3)),
        ])
    }
}

/// A comparison of two scans in which a method of `Reports/A.cs` and the constructor of `Wallet`
/// were added, and nothing else happened: no usage is left, no symbol is critical.
pub struct FakeChangedDiffs {
    /// Whether the project has no second snapshot to compare with.
    pub single_snapshot: bool,
}

fn added_method(id: u64, name: &str, path: &str) -> codeskimr_domain::SymbolFact {
    let mut fact = method(id, name);
    fact.path = RelativePath::new(path).unwrap();
    fact
}

/// An added symbol with the level and the reasons the comparison gave it.
fn risked(
    symbol: codeskimr_domain::SymbolFact,
    (level, reasons): (
        codeskimr_domain::RiskLevel,
        Vec<codeskimr_domain::RiskReason>,
    ),
) -> codeskimr_application::compare::RiskedSymbol {
    codeskimr_application::compare::RiskedSymbol {
        symbol,
        cause: codeskimr_application::compare::RiskCause::Added,
        usages_read: true,
        assessment: codeskimr_domain::RiskAssessment { level, reasons },
    }
}

/// The levels of the two added symbols: the method needs a closer look, the constructor not.
fn changed_risk() -> Vec<codeskimr_application::compare::RiskedSymbol> {
    use codeskimr_domain::{RiskLevel, RiskReason};
    vec![
        risked(
            added_method(10, "App.Domain.Order.Place", "Reports/A.cs"),
            (
                RiskLevel::Medium,
                vec![RiskReason::Complexity, RiskReason::Hotspot],
            ),
        ),
        risked(
            added_method(9, "App.Domain.Wallet.Wallet", "src/wallet.cs"),
            (RiskLevel::Routine, Vec::new()),
        ),
    ]
}

impl codeskimr_application::compare::ScanDiffs for FakeChangedDiffs {
    fn compare(
        &self,
        request: &codeskimr_application::compare::ComparisonRequest,
    ) -> Result<codeskimr_application::compare::ScanComparison, CodedError> {
        use codeskimr_application::compare::{Impact, LayerChanges, Listed};
        if self.single_snapshot {
            return Err(CodedError::new(ErrorCode::SnapshotNotFound));
        }
        Ok(codeskimr_application::compare::ScanComparison {
            project: PROJECT,
            base: scan_entry(10),
            target: scan_entry(11),
            added: Listed::cut(
                vec![
                    added_method(10, "App.Domain.Order.Place", "Reports/A.cs"),
                    added_method(9, "App.Domain.Wallet.Wallet", "src/wallet.cs"),
                ],
                10,
            ),
            removed: Listed::cut(Vec::new(), 10),
            changed: Listed::cut(Vec::new(), 10),
            moved: Listed::cut(Vec::new(), 10),
            critical: Vec::new(),
            layers: LayerChanges::default(),
            impact: request.with_impact.then(|| Impact {
                symbols: Listed::cut(Vec::new(), 10),
                content_usages: std::collections::HashMap::new(),
            }),
            in_between: std::collections::BTreeMap::new(),
            risk: changed_risk(),
            new_finding_checked: false,
        })
    }

    fn compare_metrics(
        &self,
        request: &codeskimr_application::compare::MetricsRequest,
    ) -> Result<codeskimr_application::compare::MetricComparison, CodedError> {
        Ok(sample_metrics(request))
    }
}

/// Folders are read where they lie; a Git project has no clone here.
pub struct FakeRoots;

impl codeskimr_application::ports::SourceRoots for FakeRoots {
    fn root_of(
        &self,
        project: &codeskimr_domain::Project,
    ) -> Option<codeskimr_application::ports::SourceRoot> {
        match &project.source {
            codeskimr_domain::ProjectSource::Folder(root) => {
                Some(codeskimr_application::ports::SourceRoot {
                    code: root.clone(),
                    files: root.clone(),
                })
            }
            codeskimr_domain::ProjectSource::Git { .. } => None,
        }
    }
}

/// Tools over these switches of the app and of the project (ADR 0295); the older settings of
/// the writing tools stay as `base_ports` has them (all off).
pub fn tools_switched(switches: Arc<MemoryToolSwitches>) -> Tools {
    let ports = Ports {
        tool_switches: switches,
        ..base_ports()
    };
    Tools::new(ports, (limits(), risks()), PROJECT)
}

/// The desk of plans over memory with one branch; `followed` is whether the project follows its
/// branches.
fn plan_desk(followed: bool) -> Arc<codeskimr_application::work_plan::WorkPlanDesk> {
    codeskimr_application::work_plan_doubles::memory_desk(
        (Arc::new(FixedClock), reviews()),
        followed,
    )
}

/// Tools over a desk of plans that holds one branch; `followed` is whether the project follows
/// its branches (ADR 0317).
pub fn tools_following(followed: bool) -> Tools {
    let ports = Ports {
        work_plans: plan_desk(followed),
        ..base_ports()
    };
    Tools::new(ports, (limits(), risks()), PROJECT)
}

/// Like `tools_switched_writing`, for a server without a project of its own.
pub fn tools_switched_unscoped(switches: Arc<MemoryToolSwitches>) -> Tools {
    let ports = Ports {
        tool_switches: switches,
        ..base_ports()
    };
    Tools::unscoped(ports, (limits(), risks()))
}

/// Like `tools_switched`, with the older settings of the writing tools allowing agents to write.
pub fn tools_switched_writing(switches: Arc<MemoryToolSwitches>) -> Tools {
    let service = instruction_service(&Arc::new(MemoryInstructions::default()));
    service
        .set_agent_write(PROJECT, AgentWrite::Proposal)
        .unwrap();
    let ports = Ports {
        tool_switches: switches,
        instructions: service,
        architecture: architecture_service(ArchitectureWrite::Strengthen).0,
        ..base_ports()
    };
    Tools::new(ports, (limits(), risks()), PROJECT)
}

/// One review in memory: "Checkout rework" (id 1) with an open symbol, a symbol that was put off,
/// a file that is checked and a checked file that has changed since. The symbols of a snapshot
/// are empty; every file has the hash `hash-now`.
pub struct FakeReviews(codeskimr_application::ports::ReviewDetail);

#[cfg(test)]
fn review_item(
    target: codeskimr_domain::ItemTarget,
    state: codeskimr_domain::ItemState,
) -> codeskimr_domain::ReviewItem {
    codeskimr_domain::ReviewItem {
        target,
        state,
        freshness: codeskimr_domain::Freshness::Current,
        seen: None,
        env: None,
        checked_at: None,
        author: None,
        note: None,
    }
}

/// A file that was checked when it had the hash `seen`; the fake files now have another one.
#[cfg(test)]
fn ticked_file(path: &str, seen: &str) -> codeskimr_domain::ReviewItem {
    let mut item = review_item(
        codeskimr_domain::ItemTarget::File(RelativePath::new(path).unwrap()),
        codeskimr_domain::ItemState::Checked,
    );
    item.seen = Some(codeskimr_domain::Seen::File(
        codeskimr_domain::ContentHash::new(seen.to_owned()).unwrap(),
    ));
    item
}

#[cfg(test)]
fn symbol_target(name: &str) -> codeskimr_domain::ItemTarget {
    codeskimr_domain::ItemTarget::Symbol(codeskimr_domain::AnnotationTarget {
        kind: SymbolKind::Method,
        name: QualifiedName::new(name).unwrap(),
        parameters: vec!["int count".to_owned()],
    })
}

#[cfg(test)]
pub fn reviews() -> codeskimr_application::review::ReviewReaders {
    use codeskimr_domain::{ItemState, ItemTarget};
    let review = codeskimr_domain::Review {
        id: codeskimr_domain::ReviewId::new(1),
        project: PROJECT,
        name: codeskimr_domain::ReviewName::new("Checkout rework").unwrap(),
        scope: codeskimr_domain::ReviewScope {
            base: SnapshotId::new(5),
            targets: vec![SnapshotId::new(10)],
            base_label: None,
            target_label: None,
        },
        author: codeskimr_domain::Author::new("anna").unwrap(),
        work: None,
        created: codeskimr_domain::Timestamp(1),
        updated: codeskimr_domain::Timestamp(1),
    };
    let items = vec![
        review_item(symbol_target("Shop.Cart.Pay"), ItemState::Open),
        review_item(symbol_target("Shop.Cart.Total"), ItemState::Later),
        review_item(
            ItemTarget::File(RelativePath::new("ci/build.yml").unwrap()),
            ItemState::Checked,
        ),
        ticked_file("docs/pay.md", "hash-when-checked"),
    ];
    let fake = Arc::new(FakeReviews(codeskimr_application::ports::ReviewDetail {
        review,
        items,
    }));
    codeskimr_application::review::ReviewReaders {
        store: fake.clone(),
        states: fake.clone(),
        files: fake.clone(),
        digest: fake,
    }
}

impl codeskimr_application::ports::ReviewStore for FakeReviews {
    fn create_review(
        &self,
        _: &codeskimr_application::ports::NewReview,
    ) -> Result<codeskimr_application::ports::ReviewDetail, CodedError> {
        Ok(self.0.clone())
    }

    fn reviews(&self, _: ProjectId) -> Result<Vec<codeskimr_domain::Review>, CodedError> {
        Ok(vec![self.0.review.clone()])
    }

    fn review(
        &self,
        _: ProjectId,
        id: codeskimr_domain::ReviewId,
    ) -> Result<codeskimr_application::ports::ReviewDetail, CodedError> {
        if id == self.0.review.id {
            Ok(self.0.clone())
        } else {
            Err(CodedError::new(ErrorCode::ReviewNotFound))
        }
    }

    fn change_item(
        &self,
        _: ProjectId,
        _: codeskimr_domain::ReviewId,
        _: &codeskimr_application::ports::ItemChange,
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn change_scope(
        &self,
        _: ProjectId,
        _: codeskimr_domain::ReviewId,
        _: &codeskimr_application::ports::ScopeChange,
    ) -> Result<codeskimr_application::ports::ReviewDetail, CodedError> {
        Ok(self.0.clone())
    }

    fn delete_review(&self, _: ProjectId, _: codeskimr_domain::ReviewId) -> Result<(), CodedError> {
        Ok(())
    }
}

impl codeskimr_application::ports::SymbolStates for FakeReviews {
    fn states(
        &self,
        _: SnapshotId,
        _: &[QualifiedName],
    ) -> Result<Vec<codeskimr_application::ports::SymbolState>, CodedError> {
        Ok(Vec::new())
    }

    fn child_hashes(
        &self,
        _: SnapshotId,
        _: &QualifiedName,
    ) -> Result<Vec<codeskimr_domain::ContentHash>, CodedError> {
        Ok(Vec::new())
    }

    fn remaining_references(
        &self,
        _: SnapshotId,
        _: &QualifiedName,
        _: &codeskimr_domain::SymbolName,
    ) -> Result<u32, CodedError> {
        Ok(0)
    }

    fn same_simple_name(
        &self,
        _: SnapshotId,
        _: &codeskimr_domain::SymbolName,
    ) -> Result<Vec<codeskimr_application::ports::SameName>, CodedError> {
        Ok(Vec::new())
    }
}

impl codeskimr_application::ports::FileHashes for FakeReviews {
    fn file_hashes(
        &self,
        _: SnapshotId,
        paths: &[RelativePath],
    ) -> Result<Vec<Option<codeskimr_domain::ContentHash>>, CodedError> {
        let now = codeskimr_domain::ContentHash::new("hash-now".to_owned()).unwrap();
        Ok(paths.iter().map(|_| Some(now.clone())).collect())
    }
}

impl codeskimr_application::ports::ContentDigest for FakeReviews {
    fn digest(&self, parts: &[&str]) -> Result<codeskimr_domain::ContentHash, CodedError> {
        codeskimr_domain::ContentHash::new(format!("digest({})", parts.join("|")))
            .map_err(CodedError::caused_by)
    }
}
