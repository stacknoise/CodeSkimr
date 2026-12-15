//! The command behind the page "Path" and the console command `path` (ADR 0217): the shortest
//! call path from one symbol to another, over the references of the kinds call, read, write and type use in the index.

use std::cell::Cell;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::path_search::{FoundPath, PathLimits, PathStep, find_paths};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::root_lookup::Layering;
use codeskimr_domain::{Direction, LINE_OFFSET, Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{SYMBOLS_PATH, SYMBOLS_PATH_DESCRIPTION, SYMBOLS_PATH_TITLE};
use crate::place::{Place, place};
use crate::ports::PathPorts;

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
    /// How the callee is used: `call`, `read`, `write` or `type_use`.
    pub kind: &'static str,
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

fn step_of(project: &Layering, step: &PathStep) -> Step {
    Step {
        caller: place(project, &step.from),
        callee: place(project, &step.to),
        path: step.path.to_string(),
        line: step.line + LINE_OFFSET,
        kind: step.kind.label(),
        confidence: step.confidence.label(),
        verified: step.verified,
        alternatives: step
            .alternatives
            .iter()
            .map(|one| place(project, one))
            .collect(),
    }
}

fn route_of(project: &Layering, found: &FoundPath) -> Route {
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
    fn path(&self, input: PathInput) -> Result<PathOut, CodedError> {
        let ports = &self.ports;
        let (project, snapshot) = ports.current(ProjectId::new(input.project))?;
        let project = Layering::load(project, ports.index.as_ref(), snapshot)?;
        let from = ports.symbol_label(snapshot, input.from)?;
        let to = ports.symbol_label(snapshot, input.to)?;
        let limits = PathLimits {
            depth: input.depth,
            paths: input.paths,
        };
        let clipped = Cell::new(false);
        let outcome = find_paths(&from, to.id, limits, |at| {
            let page =
                ports.references(snapshot, (at.id, Direction::Outgoing), input.include_tests)?;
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
