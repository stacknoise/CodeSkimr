//! Domain model, metrics and rules. Knows nothing about databases, file systems, networks or parsers.
//!
//! The entities follow blueprint section 6.1. IDs and validated values are newtypes (R-10),
//! so a `SymbolId` can never be passed where a `FileId` is expected.

mod access;
mod alert;
mod annotation;
mod architecture_write;
mod compare;
mod compare_filter;
mod compare_sort;
mod compare_value;
mod consts;
mod coupling;
mod error;
mod explain_agent_write;
mod file;
mod fingerprint;
mod flow;
mod git_blame;
mod git_changes;
mod git_history;
mod git_knowledge;
mod git_view;
mod glob;
mod graph_layout;
mod id_hasher;
mod instruction;
mod job;
mod layer;
mod layer_map;
mod layer_suggest;
mod line_diff;
mod measure;
mod metric;
mod metric_change;
mod metrics;
mod module_graph;
mod namespace_graph;
mod pattern_find;
mod pattern_rule;
mod pattern_sort;
mod pattern_table;
mod placement;
mod project;
mod qualified_name;
mod reference;
mod release;
mod remote;
mod report;
mod reverse_index;
mod review;
mod review_risk;
mod scope;
mod secret_url;
mod signature;
mod similar;
mod snapshot;
mod span;
mod stack_trace;
mod stack_trace_csharp;
mod stack_trace_frame;
mod stack_trace_java;
mod stack_trace_map;
mod standing_in;
mod statistics;
mod symbol;
mod task_file;
mod test_reach;
mod text;
mod text_order;
mod ticket_rules;
mod tool;
mod tool_group;
mod type_neighbours;
mod vocabulary;
mod work;
mod work_pattern;

pub use access::{Permission, PermissionSet, Principal};
pub use alert::{
    AcceptedLoss, Alert, AlertChange, AlertId, AlertKind, AlertSighting, AlertState, AlertTrigger,
    SymbolBaseline,
};
pub use annotation::{
    Annotation, AnnotationContent, AnnotationId, AnnotationKind, AnnotationLimits,
    AnnotationOrigin, AnnotationTarget, AnnotationText, AnnotationTitle, Assignee, Author,
    NewAnnotation, TaskStatus,
};
pub use architecture_write::ArchitectureWrite;
pub use compare::{
    ChangeReason, Comparison, ImpactCause, ImpactSubject, Matched, SymbolFact, SymbolIdentity,
    compare_symbols, compares_kind,
};
pub use compare_filter::{ChangeCause, ChangeFilter};
pub use compare_sort::{
    ChangeColumn, ChangeSort, MetricColumn, MetricSort, SortKey, compare_metric_changes, owner_of,
    short_of, sort_keyed, sorted_subjects,
};
pub use consts::{
    COLUMN_OFFSET, GENERATED_FIELD_SIGNATURE, GIT_DEPTH_MAX_MONTHS, LINE_OFFSET,
    MAX_WORK_NAME_CHARS, MODULE_NAME_SEPARATOR, NAME_SEPARATOR, ROOT_FILE_SEGMENTS,
    SOURCE_FOLDER_SEGMENT, TESTS_DIRECT_MAX_DEPTH,
};
pub use coupling::{SymbolPair, coupling, coupling_with};
pub use error::ModelError;
pub use explain_agent_write::ExplainAgentWrite;
pub use file::{
    ContentHash, FileId, LanguageId, Loc, RelativePath, SourceFile, SyntaxProblem,
    SyntaxProblemKind,
};
pub use fingerprint::{Fingerprint, FingerprintParams, Fingerprints, TokenId, winnow};
pub use flow::{
    FlowCase, FlowEdge, FlowEdgeKind, FlowGraph, FlowItem, FlowKind, FlowNode, FlowNodeId,
    LineRange,
};
pub use git_blame::{
    GitBlameAuthor, GitBlameFailure, GitBlameHunk, GitBlameRead, StoredBlame, StoredBlameHunk,
};
pub use git_changes::{ChangedLines, GitFileChange, tickets_in};
pub use git_history::{AuthorDisplay, GitCommitRead, GitHistoryCounts, GitHistorySettings};
pub use git_knowledge::{
    KnowledgeHolderRead, KnowledgeModuleRead, KnowledgeRead, StoredHolder, StoredKnowledge,
    StoredKnowledgeModule, bus_factor, names_persons,
};
pub use git_view::{
    StoredAuthor, StoredChange, StoredCommit, StoredFileCommit, StoredTicket, StoredTicketRanges,
};
pub use glob::{glob_matches, has_wildcard};
pub use graph_layout::{
    Layout, LayoutEdge, LayoutGraph, LayoutNode, LayoutParams, NodeIndex, NodePlacement, NodeSize,
};
pub use instruction::{
    AgentWrite, Approval, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionScope, InstructionStatus, InstructionVisibility, NewInstruction, NewProposal, Place,
    Proposal, ProposalId, ScopeKind, Trust,
};
pub use job::{JobId, JobKind, JobRef, JobStatus};
pub use layer::{CrateUses, LayerEdge, ProbableEdge, only_probable};
pub use layer_map::{LayerMap, layer_map};
pub use layer_suggest::{BackReference, LayerSuggestion, SuggestedLayer, suggest_layers};
pub use line_diff::{DiffRow, LineDiff, RowKind, diff_lines};
pub use measure::{BodyCounts, SymbolCounts, SymbolLines, measure};
pub use metric::{Metric, MetricKind, MetricValue};
pub use metric_change::{
    Crossing, MetricChange, MetricFact, MetricLevel, MetricMove, MetricValues, MoveDirection,
    MoveLimits, Verdict, compare_metrics, judge,
};
pub use metrics::{
    HalsteadCounts, LineKind, cyclomatic_complexity, lines_of_code, maintainability_index,
};
pub use module_graph::{
    ModuleCoupling, ModuleCycle, ModuleRisk, RiskLimits, find_cycles, find_risks, module_coupling,
};
pub use namespace_graph::{
    FileOf, NamespaceEdge, NamespaceFiles, NamespaceGraph, NamespaceNode, NamespaceOwners,
    RootLookup, leading_segments, name_parts, namespace_graph, namespace_graph_with_files,
};
pub use pattern_find::{MemberFacts, PatternPlace, PatternsFound, TypeFacts, find_patterns};
pub use pattern_rule::{PatternCertainty, PatternDemand, PatternRole, PatternRule, PatternShape};
pub use pattern_sort::{PlaceColumn, PlaceSort, find_patterns_sorted};
pub use pattern_table::PATTERN_RULES;
pub use placement::Placement;
pub use project::{
    BranchName, CredentialId, FolderPath, GitUrl, Layer, LayerLevel, LayerName, Project, ProjectId,
    ProjectName, ProjectSource, is_within, layer_position, layer_position_in, layer_row,
};
pub use qualified_name::QualifiedName;
pub use reference::{Confidence, Reference, ReferenceId, ReferenceKind};
pub use release::{Release, ReleaseName, ReleaseNote};
pub use remote::normalised_remote;
pub use report::{Level2Stage, OutcomeKind, ScanLevel, SkipReason};
pub use reverse_index::{Direction, Impact, Reached, ReverseIndex, Usage, UsageQuery};
pub use review::{
    Freshness, ItemState, ItemTarget, Objection, ObjectionKind, ObjectionReason, Progress, Review,
    ReviewId, ReviewItem, ReviewName, ReviewNote, ReviewScope, ReviewWork, Seen, progress,
};
pub use review_risk::{
    RiskAssessment, RiskFact, RiskInput, RiskLevel, RiskReason, RiskRules, assess,
};
pub use scope::{Scope, lies_below};
pub use secret_url::{without_secrets, without_userinfo};
pub use signature::signature_parameters;
pub use similar::{SimilarPair, similar_pairs, similarity_percent};
pub use snapshot::{
    CommitHash, RefLabel, ScanMode, ScanOrigin, ScanRefs, Snapshot, SnapshotId, SnapshotStats,
    Timestamp,
};
pub use span::{Position, Span};
pub use stack_trace::{
    MAX_TRACE_BYTES, MAX_TRACE_FRAMES, MAX_TRACE_LINE_BYTES, MAX_TRACE_LINES, StackTrace,
    detect_language,
};
pub use stack_trace_frame::{Frame, FrameKind, StackLanguage};
pub use stack_trace_map::{FrameStatus, MappedFrame, MappedSymbol, MappedTrace, MatchBasis};
pub use standing_in::mark_standing_in;
pub use statistics::{
    Assessment, KindGroup, Measures, Ranked, Ranking, RankingQuery, SymbolFacts, UnusedReason,
    UsageOrder, UsageSplit, UsageTally, complexity_bars, complexity_histogram, in_test_folder,
    mark_tests, rank,
};
pub use symbol::{CallForm, Symbol, SymbolId, SymbolKind, SymbolName, SymbolOrigin, Visibility};
pub use task_file::{TaskFile, clean, is_hidden};
pub use test_reach::{ReachState, TestReach, reach_from_tests};
pub use text::{DecodedText, TextEncoding, decode_source};
pub use text_order::{TextKey, text_key};
pub use ticket_rules::{FoundTicket, GitTicketSettings, TicketRules, link_template_is_valid};
pub use tool::{
    Ceiling, PrereleaseSpec, RequirementFormat, RequirementSpec, RollForwardSpec, ToolEntry,
    ToolFinding, ToolReport, ToolRole, ToolState,
};
pub use tool_group::ToolGroup;
pub use type_neighbours::{TypeLink, TypeNeighbours, TypeOwners, TypeSymbol, type_neighbours};
pub use work::{PlanState, TaskSource, Work, WorkId, WorkKind, WorkName, WorkPhase, WorkTask};
pub use work_pattern::BranchPattern;
