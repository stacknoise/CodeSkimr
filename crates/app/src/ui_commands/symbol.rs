//! The command that shows one symbol of the explorer: breadcrumb, metrics and member table.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{MemberRow, SymbolDetail};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::root_lookup::Layering;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, SnapshotId, SymbolId, Visibility, signature_parameters};
use serde::{Deserialize, Serialize};

use super::consts::{
    BREADCRUMB_DEPTH, EXPLORER_SYMBOL, LINE_OFFSET, SYMBOL_DESCRIPTION, SYMBOL_TITLE,
};
use super::explorer::ExplorerPorts;
use super::rating;

/// A symbol in the breadcrumb.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Crumb {
    /// Id of the symbol.
    pub id: u64,
    /// Simple name.
    pub name: String,
    /// Kind label.
    pub kind: &'static str,
}

/// One measured value of the symbol.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MetricRow {
    /// Metric label.
    pub kind: &'static str,
    /// The value.
    pub value: f64,
    /// `good`, `medium` or `poor` against the configured thresholds; `None` if there are none.
    pub rating: Option<&'static str>,
}

/// One row of the member table.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MemberOut {
    /// Id of the member.
    pub id: u64,
    /// Simple name.
    pub name: String,
    /// Qualified name: with `kind` it is the key of the annotations of the member (ADR 0068).
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Visibility label, if there is one.
    pub visibility: Option<&'static str>,
    /// Signature as written.
    pub signature: Option<String>,
    /// The parameters of the signature as written if another member of the type has the same kind
    /// and name (an overload), else empty: with the kind and the qualified name they are the key
    /// of the annotations of the member (ADR 0068).
    pub parameters: Vec<String>,
    /// Cyclomatic complexity, if measured.
    pub complexity: Option<f64>,
    /// Rating of the complexity.
    pub complexity_rating: Option<&'static str>,
    /// Number of places that use it.
    pub usages: u32,
    /// First line, counted from 1.
    pub first_line: u32,
    /// Last line, counted from 1.
    pub last_line: u32,
}

/// The answer of `explorer.symbol`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SymbolOut {
    /// Id of the snapshot the answer is from.
    pub snapshot: u64,
    /// Id of the symbol.
    pub id: u64,
    /// Simple name.
    pub name: String,
    /// Qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Visibility label, if there is one.
    pub visibility: Option<&'static str>,
    /// Whether the symbol is static.
    pub is_static: bool,
    /// Where the symbol comes from: `syntax` (level 1) or `index` (created by level 2, ADR 0055).
    pub origin: &'static str,
    /// Path of the declaring file.
    pub path: String,
    /// Id of the language pack of the declaring file.
    pub language: String,
    /// First line, counted from 1.
    pub first_line: u32,
    /// Last line, counted from 1.
    pub last_line: u32,
    /// Signature as written.
    pub signature: Option<String>,
    /// Documentation comment.
    pub doc: Option<String>,
    /// Name of the layer of the project that owns the symbol; `None` if no layer does.
    pub layer: Option<String>,
    /// Enclosing symbols, outermost first.
    pub breadcrumb: Vec<Crumb>,
    /// The module (namespace) the symbol sits in: the first enclosing symbol that is no type, or
    /// the qualified name of the outermost type without its last part. Left out of the answer for
    /// a symbol without one (#1178).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// Measured values.
    pub metrics: Vec<MetricRow>,
    /// Member table in declaration order.
    pub members: Vec<MemberOut>,
}

/// The input of `explorer.symbol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SymbolInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol.
    pub symbol: u64,
}

/// The parameters of an overloaded member, none for a member whose kind and name are unique.
pub(super) fn overload_parameters(row: &MemberRow, rows: &[MemberRow]) -> Vec<String> {
    let overloaded = rows.iter().any(|other| {
        other.id != row.id && other.kind == row.kind && other.qualified_name == row.qualified_name
    });
    match (&row.signature, overloaded) {
        (Some(signature), true) => signature_parameters(signature),
        _ => Vec::new(),
    }
}

fn member_out(row: &MemberRow, rows: &[MemberRow], thresholds: &MetricThresholds) -> MemberOut {
    MemberOut {
        id: row.id.get(),
        name: row.name.to_string(),
        qualified_name: row.qualified_name.to_string(),
        kind: row.kind.label(),
        visibility: row.visibility.map(Visibility::label),
        signature: row.signature.clone(),
        parameters: overload_parameters(row, rows),
        complexity: row.complexity,
        complexity_rating: row
            .complexity
            .map(|value| rating::complexity(value, thresholds)),
        usages: row.usages,
        first_line: row.first_line + LINE_OFFSET,
        last_line: row.last_line + LINE_OFFSET,
    }
}

fn crumb(detail: &SymbolDetail) -> Crumb {
    Crumb {
        id: detail.symbol.id.get(),
        name: detail.symbol.name.to_string(),
        kind: detail.symbol.kind.label(),
    }
}

impl ExplorerPorts {
    pub(super) fn lookup(
        &self,
        snapshot: SnapshotId,
        id: SymbolId,
    ) -> Result<SymbolDetail, CodedError> {
        self.index
            .symbol_card(snapshot, id)?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))
    }

    /// The module of `detail`: walks up through the types around it to the first symbol that is
    /// no type; a type at the top gives its qualified name without the last part.
    fn module_of(
        &self,
        snapshot: SnapshotId,
        detail: &SymbolDetail,
    ) -> Result<Option<String>, CodedError> {
        let mut current = detail.clone();
        while let Some(parent) = current.symbol.parent {
            let up = self.lookup(snapshot, parent)?;
            if !up.symbol.kind.is_type() {
                return Ok(Some(up.symbol.qualified_name.to_string()));
            }
            current = up;
        }
        Ok(current
            .symbol
            .qualified_name
            .enclosing()
            .filter(|name| !name.is_empty())
            .map(str::to_owned))
    }

    /// The enclosing symbols of `detail`, outermost first, at most `BREADCRUMB_DEPTH` of them.
    fn breadcrumb(
        &self,
        snapshot: SnapshotId,
        detail: &SymbolDetail,
    ) -> Result<Vec<Crumb>, CodedError> {
        let mut crumbs = Vec::new();
        let mut parent = detail.symbol.parent;
        while let Some(id) = parent
            && crumbs.len() < BREADCRUMB_DEPTH
        {
            let enclosing = self.lookup(snapshot, id)?;
            parent = enclosing.symbol.parent;
            crumbs.push(crumb(&enclosing));
        }
        crumbs.reverse();
        Ok(crumbs)
    }
}

/// Where a symbol sits: its layer, its module and the symbols around it.
struct Place {
    layer: Option<String>,
    module: Option<String>,
    breadcrumb: Vec<Crumb>,
}

/// The metrics of the symbol, each with its rating against the thresholds.
fn metric_rows(detail: &SymbolDetail, thresholds: &MetricThresholds) -> Vec<MetricRow> {
    detail
        .metrics
        .iter()
        .map(|metric| MetricRow {
            kind: metric.kind.label(),
            value: metric.value.get(),
            rating: rating::metric(metric.kind, metric.value.get(), thresholds),
        })
        .collect()
}

fn answer(
    snapshot: SnapshotId,
    detail: &SymbolDetail,
    place: Place,
    rows: &[MemberRow],
    thresholds: &MetricThresholds,
) -> SymbolOut {
    let symbol = &detail.symbol;
    SymbolOut {
        snapshot: snapshot.get(),
        id: symbol.id.get(),
        name: symbol.name.to_string(),
        qualified_name: symbol.qualified_name.to_string(),
        kind: symbol.kind.label(),
        visibility: symbol.visibility.map(Visibility::label),
        is_static: symbol.is_static,
        origin: symbol.origin.label(),
        path: detail.path.to_string(),
        language: detail.language.to_string(),
        first_line: symbol.span.start().line + LINE_OFFSET,
        last_line: symbol.span.end().line + LINE_OFFSET,
        signature: symbol.signature.clone(),
        doc: symbol.doc.clone(),
        layer: place.layer,
        breadcrumb: place.breadcrumb,
        module: place.module,
        metrics: metric_rows(detail, thresholds),
        members: rows
            .iter()
            .map(|row| member_out(row, rows, thresholds))
            .collect(),
    }
}

/// One symbol of the newest snapshot with breadcrumb, metrics and member table.
pub struct ExplorerSymbol {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for ExplorerSymbol {
    type Input = SymbolInput;
    type Output = SymbolOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EXPLORER_SYMBOL),
        title_key: SYMBOL_TITLE,
        description_key: SYMBOL_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<SymbolOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let (project, newest) = ports.project_and_newest(request.input.project)?;
        let snapshot = newest
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?
            .id;
        let id = SymbolId::new(request.input.symbol);
        let detail = ports.lookup(snapshot, id)?;
        let breadcrumb = ports.breadcrumb(snapshot, &detail)?;
        let project = Layering::load(project, ports.index.as_ref(), snapshot)?;
        let layer = project.layer_of(detail.symbol.qualified_name.as_str());
        let module = ports.module_of(snapshot, &detail)?;
        let place = Place {
            layer,
            module,
            breadcrumb,
        };
        let rows = ports.outline.member_rows(snapshot, id)?;
        Ok(answer(snapshot, &detail, place, &rows, &ports.thresholds))
    }
}
