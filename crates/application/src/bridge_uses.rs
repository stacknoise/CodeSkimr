//! The symbols that use a symbol over a bridge rule (ADR 0126), read for the screens that list
//! usages: the usages screen and the comparison of two scans. A bridge use is declared by the
//! project, not found in the code, so it is always listed apart from the usages of the scan and
//! never counts as certain or probable.

use std::sync::Arc;

use codeskimr_domain::{Direction, ProjectId, RelativePath, SnapshotId, SymbolId};

use crate::bridge_main_view::CrossNeighbour;
use crate::bridges::{BridgeLinks, BridgeView};
use crate::config::{BridgeKind, Bridges};
use crate::error::CodedError;
use crate::ports::{CodeIndex, ProjectRepository, SymbolKey, SymbolLabel};

/// The bridges of a project in one snapshot, asked by the id of the project.
pub trait BridgeSource: Send + Sync {
    /// The rules of the project and what they link in `snapshot`. A project without rules has an
    /// empty view, and so has one whose project file cannot be read: the usages of the scan must
    /// not fail with it.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project.
    fn view_of(&self, project: ProjectId, snapshot: SnapshotId) -> Result<BridgeView, CodedError>;

    /// The links that reach from `symbol` of a sub project into other sub projects of its main
    /// project (ADR 0256); empty for any other project, and for a main project whose rules cannot
    /// be read, because the usages of the scan must not fail with them.
    fn cross_of(
        &self,
        project: ProjectId,
        symbol: SymbolId,
        direction: Direction,
    ) -> Vec<CrossNeighbour> {
        let _ = (project, symbol, direction);
        Vec::new()
    }
}

/// A view that holds no rule: what a project without bridges has.
#[must_use]
pub fn empty_view() -> BridgeView {
    BridgeView {
        bridges: Bridges {
            max_links: 0,
            rule: Vec::new(),
        },
        outcomes: Arc::new(Vec::new()),
    }
}

/// The bridges of a project that the project repository knows, over the links of `links`.
pub struct ProjectBridges {
    projects: Arc<dyn ProjectRepository>,
    links: Arc<dyn BridgeLinks>,
}

impl ProjectBridges {
    /// Bridges of the projects of `projects`, linked by `links`.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>, links: Arc<dyn BridgeLinks>) -> Self {
        Self { projects, links }
    }
}

impl BridgeSource for ProjectBridges {
    fn view_of(&self, project: ProjectId, snapshot: SnapshotId) -> Result<BridgeView, CodedError> {
        let found = self.projects.project(project)?;
        Ok(self
            .links
            .view(&found, snapshot)
            .unwrap_or_else(|_| empty_view()))
    }

    fn cross_of(
        &self,
        project: ProjectId,
        symbol: SymbolId,
        direction: Direction,
    ) -> Vec<CrossNeighbour> {
        self.links
            .sub_uses(project, symbol, direction)
            .unwrap_or_default()
    }
}

/// No bridge at all: for a surface or a test that has no project file.
pub struct NoBridges;

impl BridgeSource for NoBridges {
    fn view_of(&self, _: ProjectId, _: SnapshotId) -> Result<BridgeView, CodedError> {
        Ok(empty_view())
    }
}

/// The symbol at the other end of a bridge link, with the rule that made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeNeighbour {
    /// The name of the rule.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// The symbol at the other end.
    pub symbol: SymbolLabel,
    /// The file of that symbol.
    pub path: RelativePath,
}

/// The neighbours of `symbol` over the links of `view`, at most `limit` of them (0: all), with the
/// number of all links. A neighbour whose symbol the snapshot no longer holds is left out.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn neighbours(
    view: &BridgeView,
    (index, snapshot): (&dyn CodeIndex, SnapshotId),
    (symbol, direction): (SymbolId, Direction),
    limit: usize,
) -> Result<(usize, Vec<BridgeNeighbour>), CodedError> {
    let uses = view.uses_of(symbol, direction);
    let take = if limit == 0 { uses.len() } else { limit };
    let mut found = Vec::new();
    for used in uses.iter().take(take) {
        if let Some(other) = index.symbol(snapshot, &SymbolKey::Id(used.other))? {
            found.push(BridgeNeighbour {
                rule: used.rule.clone(),
                kind: used.kind,
                contract: used.contract.clone(),
                symbol: SymbolLabel {
                    id: other.symbol.id,
                    qualified_name: other.symbol.qualified_name.clone(),
                    kind: other.symbol.kind,
                },
                path: other.path,
            });
        }
    }
    Ok((uses.len(), found))
}
