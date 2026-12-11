//! The command behind the tab "Path" and the console command `path` (ADR 0217): the shortest
//! call path from one symbol to another, over the references of kind call in the index.

use std::cell::Cell;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::path_search::{FoundPath, PathLimits, PathStep, find_paths};
use codeskimr_application::ports::{SymbolKey, SymbolLabel};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Direction, LINE_OFFSET, Permission, Project, ProjectId, SymbolId, UsageQuery,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    DIRECT_DEPTH, SYMBOLS_PATH, SYMBOLS_PATH_DESCRIPTION, SYMBOLS_PATH_TITLE, USAGES_LIMIT,
};
use crate::ports::PathPorts;

/// A symbol on the screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// Id of the symbol.
    pub id: u64,
    /// Qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Name of the layer that owns it.
    pub layer: Option<String>,
}

// codeskimr: allow CHK-102 maps a symbol label into the place of the path view
fn place(project: &Project, label: &SymbolLabel) -> Place {
    Place {
        id: label.id.get(),
        qualified_name: label.qualified_name.to_string(),
        kind: label.kind.label(),
        layer: project.layer_name_of(label.qualified_name.as_str()),
    }
}

/// The input of `symbols.path`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct PathInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol the path starts at.
    pub from: u64,
    /// Id of the symbol the path ends at.
    pub to: u64,
    /// Most steps; zero or absent means the default, never more than the maximum.
    #[serde(default)]
    pub depth: u32,
    /// Most paths to list; zero or absent means the default.
    #[serde(default)]
    pub paths: usize,
    /// Whether calls from test code count.
    #[serde(default)]
    pub include_tests: bool,
}

/// One call of a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The symbol that makes the call.
    pub caller: Place,
    /// The symbol that is called.
    pub callee: Place,
    /// File of the call.
    pub path: String,
    /// Line of the call, from 1.
    pub line: u32,
    /// `certain` or `probable`.
    pub confidence: &'static str,
    /// Whether level 2 produced the reference.
    pub verified: bool,
    /// For a presumed call, the other symbols the place may reach.
    pub alternatives: Vec<Place>,
}

/// One path, shortest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Route {
    /// Number of steps.
    pub length: usize,
    /// `certain` if every step is, else `probable`: the weakest step decides.
    pub confidence: &'static str,
    /// How many steps are only presumed.
    pub presumed_steps: usize,
    /// The names of the layers the path crosses, in order, without repeats in a row.
    pub layers: Vec<String>,
    /// The calls in order.
    pub steps: Vec<Step>,
}

/// The answer of `symbols.path`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathOut {
    /// Id of the snapshot the answer is from.
    pub snapshot: u64,
    /// The start.
    pub from: Place,
    /// The target.
    pub to: Place,
    /// Steps deep that were searched.
    pub depth: u32,
    /// The paths, shortest first.
    pub routes: Vec<Route>,
    /// Whether a limit stopped the search before it was done.
    pub cut: bool,
}

fn label_of(detail: &codeskimr_application::ports::SymbolDetail) -> SymbolLabel {
    SymbolLabel {
        id: detail.symbol.id,
        qualified_name: detail.symbol.qualified_name.clone(),
        kind: detail.symbol.kind,
    }
}

fn step_of(project: &Project, step: &PathStep) -> Step {
    Step {
        caller: place(project, &step.from),
        callee: place(project, &step.to),
        path: step.path.to_string(),
        line: step.line + LINE_OFFSET,
        confidence: step.confidence.label(),
        verified: step.verified,
        alternatives: step
            .alternatives
            .iter()
            .map(|one| place(project, one))
            .collect(),
    }
}

fn route_of(project: &Project, found: &FoundPath) -> Route {
    let steps: Vec<Step> = found
        .steps
        .iter()
        .map(|one| step_of(project, one))
        .collect();
    let presumed_steps = found.presumed_steps();
    Route {
        length: steps.len(),
        confidence: if presumed_steps == 0 {
            codeskimr_domain::Confidence::Certain.label()
        } else {
            codeskimr_domain::Confidence::Probable.label()
        },
        presumed_steps,
        layers: found.layers(project),
        steps,
    }
}

/// The shortest call path between two symbols.
pub struct SymbolPath {
    /// What the command reads.
    pub ports: Arc<PathPorts>,
}

impl SymbolPath {
    fn symbol(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        id: u64,
    ) -> Result<SymbolLabel, CodedError> {
        let detail = self
            .ports
            .index
            .symbol(snapshot, &SymbolKey::Id(SymbolId::new(id)))?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        Ok(label_of(&detail))
    }

    fn path(&self, input: PathInput) -> Result<PathOut, CodedError> {
        let ports = &self.ports;
        let (project, snapshot) = ports.current(ProjectId::new(input.project))?;
        let from = self.symbol(snapshot, input.from)?;
        let to = self.symbol(snapshot, input.to)?;
        let limits = PathLimits {
            depth: input.depth,
            paths: input.paths,
        };
        let clipped = Cell::new(false);
        let outcome = find_paths(&from, to.id, limits, |at| {
            let query = UsageQuery {
                symbol: at.id,
                direction: Direction::Outgoing,
                depth: DIRECT_DEPTH,
                include_tests: input.include_tests,
            };
            let page = ports.usages.usages(snapshot, &query, USAGES_LIMIT)?;
            clipped.set(clipped.get() || page.total > page.entries.len());
            Ok(page.entries)
        })?;
        Ok(PathOut {
            snapshot: snapshot.get(),
            from: place(&project, &from),
            to: place(&project, &to),
            depth: outcome.depth,
            routes: outcome
                .paths
                .iter()
                .map(|found| route_of(&project, found))
                .collect(),
            cut: outcome.cut || clipped.get(),
        })
    }
}

impl Command for SymbolPath {
    type Input = PathInput;
    type Output = PathOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_PATH),
        title_key: SYMBOLS_PATH_TITLE,
        description_key: SYMBOLS_PATH_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<PathOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        self.path(request.input)
    }
}
