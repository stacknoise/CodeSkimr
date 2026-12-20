//! The command behind the tab "Explanation" (ADR 0158): the flow of one function, method or
//! constructor as a graph, read from the code in the project folder as it is now. The code of the
//! symbol comes with it, so that nodes and lines can be linked. It hands out source text and
//! therefore needs `read_source`. Only the mode `flow` exists so far; `pseudo` and `ai` follow
//! with their own packages.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FlowReader, SignatureLanguages, SymbolDetail, SymbolKey};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    FlowEdgeKind, FlowGraph, FlowKind, FolderPath, Permission, Principal, ProjectId, QualifiedName,
    SymbolId, SymbolKind,
};
use serde::{Deserialize, Serialize};

use super::consts::{
    EDGE_BACK, EDGE_CASE, EDGE_HANDLER, EDGE_NEXT, EDGE_NO, EDGE_YES, LINE_JOIN, LINE_OFFSET,
    MODE_CODE, MODE_FLOW, NODE_DECISION, NODE_END, NODE_GUARD, NODE_LOOP, NODE_RETURN, NODE_START,
    NODE_STEP, NODE_THROW, SOURCE_MAX_BYTES, SOURCE_MAX_LINES, SYMBOLS_EXPLAIN,
    SYMBOLS_EXPLAIN_DESCRIPTION, SYMBOLS_EXPLAIN_TITLE,
};
use super::explorer::ExplorerPorts;
use super::freshness::changed_since_scan;
use super::source::{TokenOut, token_outs};
use codeskimr_domain::SnapshotId;
use codeskimr_screens::consts::EXPLAIN_FILE_MAX_LINES;
use codeskimr_screens::review_ai_ports::{DeclaredCode, ReviewReader, SymbolAsk};

/// The views of the tab "Explanation" (ADR 0158).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExplainMode {
    /// The flow diagram.
    Flow,
    /// The code alone, with an empty flow graph: for the views that need no flow diagram (the AI
    /// explanation), so that a language without a `flow.scm` can have them too.
    Code,
}

impl ExplainMode {
    /// The mode with this label, `None` for one that does not exist (yet).
    pub(crate) fn from_label(label: &str) -> Option<Self> {
        [Self::Flow, Self::Code]
            .into_iter()
            .find(|mode| mode.label() == label)
    }

    /// The word the answer names the mode by.
    const fn label(self) -> &'static str {
        match self {
            Self::Flow => MODE_FLOW,
            Self::Code => MODE_CODE,
        }
    }
}

/// The input of `symbols.explain`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExplainInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol; one of `symbol` and `name` is needed.
    #[serde(default)]
    pub symbol: Option<u64>,
    /// Qualified name of the symbol (the one with the lowest id if several have it).
    #[serde(default)]
    pub name: Option<String>,
    /// The view; the flow diagram if absent.
    #[serde(default = "default_mode")]
    pub mode: ExplainMode,
}

const fn default_mode() -> ExplainMode {
    ExplainMode::Flow
}

/// A node of the flow graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NodeOut {
    /// `start`, `step`, `decision`, `loop`, `guard`, `return`, `throw` or `end`.
    pub kind: &'static str,
    /// First line of the node in the file, counted from 1; none for the start and the end.
    pub first_line: Option<u32>,
    /// Last line of the node in the file, counted from 1.
    pub last_line: Option<u32>,
    /// First line of the whole block that a decision, a loop or a guard heads, counted from 1;
    /// none for the other nodes.
    pub block_first_line: Option<u32>,
    /// Last line of that block, counted from 1.
    pub block_last_line: Option<u32>,
}

/// An edge of the flow graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EdgeOut {
    /// Index of the node it leaves.
    pub from: usize,
    /// Index of the node it enters.
    pub to: usize,
    /// `next`, `yes`, `no`, `case`, `handler` or `back`.
    pub kind: &'static str,
}

/// The flow graph of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FlowOut {
    /// The nodes; the first is the start and the last is the end.
    pub nodes: Vec<NodeOut>,
    /// The edges.
    pub edges: Vec<EdgeOut>,
    /// `explain.flow.max_nodes`: from this many nodes on a screen folds the inner branches.
    pub max_nodes: u32,
}

/// The answer of `symbols.explain`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExplainOut {
    /// The view that was asked for.
    pub mode: &'static str,
    /// Id of the symbol.
    pub symbol: u64,
    /// Qualified name.
    pub name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Id of the language pack.
    pub language: String,
    /// Whether the file changed since the newest scan, so that the lines of the symbol and the
    /// diagram may not fit it any more (as in ADR 0099); `None` if that cannot be told.
    pub stale: Option<bool>,
    /// Path of the file.
    pub path: String,
    /// First line of the symbol, counted from 1.
    pub first_line: u32,
    /// Last line of the symbol, counted from 1.
    pub last_line: u32,
    /// The lines from `first_line` on, without line ends.
    pub lines: Vec<String>,
    /// Whether the symbol is longer than the lines returned.
    pub truncated: bool,
    /// The runs of `lines` that have a colour.
    pub tokens: Vec<TokenOut>,
    /// The flow graph.
    pub flow: FlowOut,
}

/// A symbol with a body and the lines of the file it lies in.
pub(super) struct SymbolCode {
    /// The snapshot the symbol was read from.
    pub(super) snapshot: codeskimr_domain::SnapshotId,
    /// The symbol.
    pub(super) detail: SymbolDetail,
    /// First and last line of the symbol, counted from 0.
    pub(super) span: (u32, u32),
    /// The lines of the whole file.
    pub(super) file: Vec<String>,
    /// Whether the file changed since the newest scan.
    pub(super) stale: Option<bool>,
}

/// The first and the last line of the symbol.
fn lines_of(detail: &SymbolDetail) -> (u32, u32) {
    let span = &detail.symbol.span;
    (span.start().line, span.end().line)
}

impl SymbolCode {
    /// A module or a namespace: it has no text of its own and reads no file (ADR 0259).
    fn of_container(snapshot: codeskimr_domain::SnapshotId, detail: SymbolDetail) -> Self {
        Self {
            snapshot,
            detail,
            span: (0, 0),
            file: Vec::new(),
            stale: None,
        }
    }

    /// The lines of the symbol alone.
    pub(super) fn lines(&self) -> &[String] {
        let from = usize::try_from(self.span.0).unwrap_or(usize::MAX);
        let to = usize::try_from(self.span.1).map_or(usize::MAX, |last| last.saturating_add(1));
        self.file
            .get(from..to.min(self.file.len()))
            .unwrap_or_default()
    }

    /// The lines of the symbol alone, joined into one text.
    pub(super) fn text(&self) -> String {
        self.lines().join(LINE_JOIN)
    }
}

/// What the command reads.
pub struct SymbolExplainPorts {
    pub(super) explorer: Arc<ExplorerPorts>,
    pub(super) flow: Arc<dyn FlowReader>,
    pub(super) signatures: Arc<dyn SignatureLanguages>,
    /// `explain.flow.max_nodes`.
    pub(super) max_nodes: u32,
}

/// The flow diagram of a function, method or constructor.
pub struct SymbolExplain {
    pub(super) ports: Arc<SymbolExplainPorts>,
}

impl Command for SymbolExplain {
    type Input = ExplainInput;
    type Output = ExplainOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_EXPLAIN),
        title_key: SYMBOLS_EXPLAIN_TITLE,
        description_key: SYMBOLS_EXPLAIN_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<ExplainOut, CodedError> {
        self.answer(*request.principal, &request.input)
    }
}

/// Why no flow could be read: the file changed since the scan, so its lines no longer fit the
/// symbol, or the language is not covered.
fn unreadable(stale: Option<bool>) -> CodedError {
    CodedError::new(if stale == Some(true) {
        ErrorCode::FileChangedSinceScan
    } else {
        ErrorCode::LanguageNotCovered
    })
}

impl SymbolExplain {
    /// The answer of the command; the console asks it without a request of the registry.
    pub(super) fn answer(
        &self,
        principal: Principal,
        input: &ExplainInput,
    ) -> Result<ExplainOut, CodedError> {
        let code = match input.mode {
            ExplainMode::Code => self.read_declared(principal, input)?,
            ExplainMode::Flow => self.read_symbol(principal, input)?,
        };
        let (first, last) = code.span;
        let graph = match input.mode {
            ExplainMode::Code => None,
            ExplainMode::Flow => {
                let items = self
                    .ports
                    .flow
                    .read(
                        &code.detail.language,
                        &code.file.join(LINE_JOIN),
                        first..=last,
                    )
                    .ok_or_else(|| unreadable(code.stale))?;
                Some(FlowGraph::build(&items))
            }
        };
        Ok(self.assemble(
            (input.mode, &code.detail),
            code.span,
            &code.file,
            (graph.as_ref(), code.stale),
        ))
    }

    /// The symbol that the input names and the lines of its file, as the files lie now. It needs
    /// `read_source`; the AI explanation reads its text the same way.
    pub(super) fn read_symbol(
        &self,
        principal: Principal,
        input: &ExplainInput,
    ) -> Result<SymbolCode, CodedError> {
        self.read_kind(principal, input, SymbolKind::is_callable)
    }

    /// Like `read_symbol`, but also for a type and for a declaration without a body, which have
    /// no flow but can be shown and explained by the AI (ADR 0228).
    pub(super) fn read_declared(
        &self,
        principal: Principal,
        input: &ExplainInput,
    ) -> Result<SymbolCode, CodedError> {
        self.read_kind(principal, input, SymbolKind::is_explainable)
    }

    /// The symbol that the input names, if its kind passes `accepts`.
    fn read_kind(
        &self,
        principal: Principal,
        input: &ExplainInput,
        accepts: fn(SymbolKind) -> bool,
    ) -> Result<SymbolCode, CodedError> {
        access::require(&principal, Permission::ReadSource)?;
        let explorer = &self.ports.explorer;
        let snapshot = explorer.newest(input.project)?.id;
        let detail = self.find(snapshot, input)?;
        if !accepts(detail.symbol.kind) {
            return Err(CodedError::new(ErrorCode::SymbolHasNoBody));
        }
        if detail.symbol.kind.is_container() {
            return Ok(SymbolCode::of_container(snapshot, detail));
        }
        let project = explorer.projects.project(ProjectId::new(input.project))?;
        let root = explorer.roots.of_explained(&project)?;
        let file = explorer.text.excerpt(
            &root,
            &detail.path,
            (LINE_OFFSET, EXPLAIN_FILE_MAX_LINES),
            (EXPLAIN_FILE_MAX_LINES, SOURCE_MAX_BYTES),
        )?;
        if file.truncated {
            return Err(CodedError::new(ErrorCode::FileTooLongToExplain));
        }
        let stale = changed_since_scan(
            &root,
            &detail.path,
            explorer.index.file_hash(snapshot, &detail.path)?,
        );
        Ok(SymbolCode {
            snapshot,
            span: lines_of(&detail),
            detail,
            file: file.lines,
            stale,
        })
    }

    /// The symbol that the input names.
    pub(super) fn find(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        input: &ExplainInput,
    ) -> Result<SymbolDetail, CodedError> {
        let explorer = &self.ports.explorer;
        match (input.symbol, &input.name) {
            (Some(id), _) => explorer.lookup(snapshot, SymbolId::new(id)),
            (None, Some(name)) => {
                let key = QualifiedName::new(name)
                    .map(SymbolKey::Qualified)
                    .map_err(|_| CodedError::new(ErrorCode::ToolArgumentsInvalid))?;
                explorer
                    .index
                    .symbol(snapshot, &key)?
                    .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))
            }
            (None, None) => Err(CodedError::new(ErrorCode::ToolArgumentsInvalid)),
        }
    }

    /// Puts the answer together from the lines of the whole file.
    fn assemble(
        &self,
        (mode, detail): (ExplainMode, &SymbolDetail),
        (first, last): (u32, u32),
        file: &[String],
        (graph, stale): (Option<&FlowGraph>, Option<bool>),
    ) -> ExplainOut {
        let (lines, truncated) = shown_lines(file, (first, last));
        let tokens = token_outs(
            &self
                .ports
                .explorer
                .highlighter
                .highlight(&detail.path, &lines),
            &lines,
        );
        ExplainOut {
            mode: mode.label(),
            symbol: detail.symbol.id.get(),
            name: detail.symbol.qualified_name.to_string(),
            kind: detail.symbol.kind.label(),
            language: detail.language.to_string(),
            stale,
            path: detail.path.to_string(),
            first_line: first + LINE_OFFSET,
            last_line: last + LINE_OFFSET,
            truncated,
            lines,
            tokens,
            flow: graph.map_or_else(
                || FlowOut {
                    nodes: Vec::new(),
                    edges: Vec::new(),
                    max_nodes: self.ports.max_nodes,
                },
                |graph| flow_out(graph, self.ports.max_nodes),
            ),
        }
    }
}

/// The lines of the symbol from the file, at most `SOURCE_MAX_LINES`, and whether more were cut.
fn shown_lines(file: &[String], (first, last): (u32, u32)) -> (Vec<String>, bool) {
    let from = usize::try_from(first).unwrap_or(usize::MAX);
    let to = usize::try_from(last).map_or(usize::MAX, |last| last.saturating_add(1));
    let all = file.get(from..to.min(file.len())).unwrap_or_default();
    let shown = all
        .len()
        .min(usize::try_from(SOURCE_MAX_LINES).unwrap_or(usize::MAX));
    (all.iter().take(shown).cloned().collect(), shown < all.len())
}

fn flow_out(graph: &FlowGraph, max_nodes: u32) -> FlowOut {
    FlowOut {
        nodes: graph
            .nodes
            .iter()
            .map(|node| NodeOut {
                kind: node_label(node.kind),
                first_line: node.lines.map(|range| range.first + LINE_OFFSET),
                last_line: node.lines.map(|range| range.last + LINE_OFFSET),
                block_first_line: node.block.map(|range| range.first + LINE_OFFSET),
                block_last_line: node.block.map(|range| range.last + LINE_OFFSET),
            })
            .collect(),
        edges: graph
            .edges
            .iter()
            .map(|edge| EdgeOut {
                from: edge.from.0,
                to: edge.to.0,
                kind: edge_label(edge.kind),
            })
            .collect(),
        max_nodes,
    }
}

const fn node_label(kind: FlowKind) -> &'static str {
    match kind {
        FlowKind::Start => NODE_START,
        FlowKind::Step => NODE_STEP,
        FlowKind::Decision => NODE_DECISION,
        FlowKind::Loop => NODE_LOOP,
        FlowKind::Guard => NODE_GUARD,
        FlowKind::Return => NODE_RETURN,
        FlowKind::Throw => NODE_THROW,
        FlowKind::End => NODE_END,
    }
}

const fn edge_label(kind: FlowEdgeKind) -> &'static str {
    match kind {
        FlowEdgeKind::Next => EDGE_NEXT,
        FlowEdgeKind::Yes => EDGE_YES,
        FlowEdgeKind::No => EDGE_NO,
        FlowEdgeKind::Case => EDGE_CASE,
        FlowEdgeKind::Handler => EDGE_HANDLER,
        FlowEdgeKind::Back => EDGE_BACK,
    }
}

/// Lets the AI code review (ADR 0257) read symbols the way the explanation does.
pub struct ExplainReader(pub(super) Arc<SymbolExplainPorts>);

impl ExplainReader {
    /// The reader of the explanation over the same ports.
    fn reader(&self) -> SymbolExplain {
        SymbolExplain {
            ports: Arc::clone(&self.0),
        }
    }
}

/// The input of the reading of the symbol that `ask` names.
fn input_of(ask: &SymbolAsk) -> ExplainInput {
    ExplainInput {
        project: ask.project,
        symbol: ask.symbol,
        name: ask.name.clone(),
        mode: ExplainMode::Code,
    }
}

impl ReviewReader for ExplainReader {
    fn newest(&self, project: u64) -> Result<SnapshotId, CodedError> {
        Ok(self.0.explorer.newest(project)?.id)
    }

    fn find(&self, snapshot: SnapshotId, ask: &SymbolAsk) -> Result<SymbolDetail, CodedError> {
        self.reader().find(snapshot, &input_of(ask))
    }

    fn declared(&self, principal: Principal, ask: &SymbolAsk) -> Result<DeclaredCode, CodedError> {
        let code = self.reader().read_declared(principal, &input_of(ask))?;
        Ok(DeclaredCode {
            first_line: code.span.0,
            lines: code.lines().to_vec(),
            detail: code.detail,
        })
    }

    fn root(&self, project: u64) -> Result<FolderPath, CodedError> {
        let found = self.0.explorer.projects.project(ProjectId::new(project))?;
        self.0.explorer.roots.of_explained(&found)
    }
}
