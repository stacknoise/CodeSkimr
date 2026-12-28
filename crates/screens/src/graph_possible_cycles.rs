//! The command `graph.possible_cycles`: the rings among the modules that only exist if the
//! references the resolver is not sure about count (issue 1856, ADR 0250). The same list as the
//! tool `get_dependencies` names as possible cycles: it is never counted and changes no rule.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::module_report::{PossibleCycleOut, possible_cycles};
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GRAPH_POSSIBLE_CYCLES, GRAPH_POSSIBLE_CYCLES_DESCRIPTION, GRAPH_POSSIBLE_CYCLES_TITLE,
};
use crate::diff_descriptor;

/// What `graph.possible_cycles` reads.
pub struct PossibleCyclesPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The newest scan of the project and its module graphs.
    pub index: Arc<dyn CodeIndex>,
}

/// The input of `graph.possible_cycles`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PossibleCyclesInput {
    /// Id of the project.
    pub project: u64,
    /// Merge the namespaces into their first `depth` segments, as `graph.modules` does; zero (or
    /// left out) keeps all.
    #[serde(default)]
    pub depth: u32,
}

/// The answer of `graph.possible_cycles`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PossibleCyclesOut {
    /// The scan the rings are of; `None` without a scan.
    pub snapshot: Option<u64>,
    /// The possible rings, each with the dependencies that make it only possible.
    pub cycles: Vec<PossibleCycleOut>,
}

/// Shows the possible cycles among the modules of a project.
pub struct GraphPossibleCycles {
    /// What the command reads.
    pub ports: Arc<PossibleCyclesPorts>,
}

impl Command for GraphPossibleCycles {
    type Input = PossibleCyclesInput;
    type Output = PossibleCyclesOut;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GRAPH_POSSIBLE_CYCLES,
        GRAPH_POSSIBLE_CYCLES_TITLE,
        GRAPH_POSSIBLE_CYCLES_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<PossibleCyclesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let id = ProjectId::new(request.input.project);
        ports.projects.project(id)?;
        let Some(snapshot) = ports.index.latest_snapshot(id)? else {
            return Ok(PossibleCyclesOut {
                snapshot: None,
                cycles: Vec::new(),
            });
        };
        let depth = usize::try_from(request.input.depth).unwrap_or_default();
        let certain = ports.index.namespace_graph(snapshot.id)?.collapsed(depth);
        let possible = ports
            .index
            .possible_namespace_graph(snapshot.id)?
            .collapsed(depth);
        Ok(PossibleCyclesOut {
            snapshot: Some(snapshot.id.get()),
            cycles: possible_cycles(&certain, &possible),
        })
    }
}
