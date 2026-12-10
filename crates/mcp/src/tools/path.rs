//! `find_path` (ADR 0217): the shortest call path between two symbols.

use codeskimr_application::access;
use std::cell::Cell;

use codeskimr_application::path_search::{
    FoundPath, PathLimits, PathOutcome, PathStep, find_paths,
};
use codeskimr_application::ports::{SymbolDetail, SymbolLabel};
use codeskimr_domain::{Confidence, Direction, Principal, UsageQuery};
use serde::Serialize;
use serde_json::Value;

use super::usages::{Place, place};
use super::{Scope, SnapshotInfo, Tools, parse_key, to_json};
use crate::args::PathArgs;
use crate::consts::{ARG_DEPTH, LINE_OFFSET, READ_TOOL_PERMISSION};
use crate::error::McpError;

#[derive(Serialize)]
struct Step {
    caller: Place,
    callee: Place,
    path: String,
    line: u32,
    confidence: &'static str,
    verified: bool,
    /// For a presumed call, the other symbols the place may reach.
    alternatives: Vec<Place>,
}

fn step(step: &PathStep) -> Step {
    Step {
        caller: place(&step.from),
        callee: place(&step.to),
        path: step.path.as_str().to_owned(),
        line: step.line + LINE_OFFSET,
        confidence: step.confidence.label(),
        verified: step.verified,
        alternatives: step.alternatives.iter().map(place).collect(),
    }
}

#[derive(Serialize)]
struct Route {
    length: usize,
    /// `certain` only if every step is: a path is as certain as its weakest step.
    confidence: &'static str,
    presumed_steps: usize,
    layers: Vec<String>,
    steps: Vec<Step>,
}

fn route(project: &codeskimr_domain::Project, found: &FoundPath) -> Route {
    let mut layers: Vec<String> = Vec::new();
    let ends = found.steps.first().map(|first| &first.from);
    for label in ends
        .into_iter()
        .chain(found.steps.iter().map(|one| &one.to))
    {
        let name = project.layer_name_of(label.qualified_name.as_str());
        if let Some(name) = name.filter(|name| layers.last() != Some(name)) {
            layers.push(name);
        }
    }
    let presumed_steps = found.presumed_steps();
    Route {
        length: found.steps.len(),
        confidence: if presumed_steps == 0 {
            Confidence::Certain.label()
        } else {
            Confidence::Probable.label()
        },
        presumed_steps,
        layers,
        steps: found.steps.iter().map(step).collect(),
    }
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    from: Place,
    to: Place,
    /// Steps deep that were searched.
    depth: u32,
    routes: Vec<Route>,
    /// `true` if a limit stopped the search before it was done.
    cut: bool,
}

impl Tools {
    /// The shortest call paths from one symbol to another, shortest first.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid symbol or a depth of
    /// zero, `MCP-202` if a symbol does not exist, `MCP-201` and `MCP-203` for the project, or
    /// the code of a failing port.
    pub fn find_path(&self, principal: &Principal, args: &PathArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        parse_key(&args.from)?;
        parse_key(&args.to)?;
        if args.depth == Some(0) {
            return Err(McpError::ArgumentsInvalid(ARG_DEPTH.to_owned()));
        }
        let scope = self.scope(args.project)?;
        let from = self.find_symbol(&scope, &args.from)?;
        let to = self.find_symbol(&scope, &args.to)?;
        let (outcome, clipped) = self.search_paths(&scope, (&from, &to), args)?;
        to_json(&Answer {
            snapshot: scope.info,
            from: super::usages::place_of(&from.symbol),
            to: super::usages::place_of(&to.symbol),
            depth: outcome.depth,
            routes: outcome
                .paths
                .iter()
                .map(|found| route(&scope.project, found))
                .collect(),
            cut: outcome.cut || clipped,
        })
    }
}

impl Tools {
    /// Runs the search over the index; also says whether a symbol had more calls than one page.
    fn search_paths(
        &self,
        scope: &Scope,
        (from, to): (&SymbolDetail, &SymbolDetail),
        args: &PathArgs,
    ) -> Result<(PathOutcome, bool), McpError> {
        let start = SymbolLabel {
            id: from.symbol.id,
            qualified_name: from.symbol.qualified_name.clone(),
            kind: from.symbol.kind,
        };
        let limits = PathLimits {
            depth: args.depth.unwrap_or_default(),
            paths: args.paths.unwrap_or_default(),
        };
        let include_tests = args.include_tests.unwrap_or(false);
        let clipped = Cell::new(false);
        let outcome = find_paths(&start, to.symbol.id, limits, |at| {
            let query = UsageQuery {
                symbol: at.id,
                direction: Direction::Outgoing,
                depth: 1,
                include_tests,
            };
            let page = self
                .usage_index()
                .usages(scope.snapshot.id, &query, self.max_limit())?;
            clipped.set(clipped.get() || page.total > page.entries.len());
            Ok(page.entries)
        })?;
        Ok((outcome, clipped.get()))
    }
}
