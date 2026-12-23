//! `get_dependencies` with `level` `module` (ADR 0108): the modules of the project with their
//! coupling and stability, the rings and the dependencies that end them, the dependencies
//! against the layering and the modules that stand out. The numbers come from
//! [`ModuleReport`], the same report the tab "Modules" of the UI reads.

use codeskimr_application::module_places::{Between, PlaceOut, places_between};
use codeskimr_application::module_report::{
    CycleOut, ModuleReport, ModuleRow, PossibleCycleOut, RiskOut, ViolationOut, possible_cycles,
};
use serde::Serialize;
use serde_json::Value;

use super::usages::cut_notice;
use super::{SnapshotInfo, Tools, to_json};
use crate::args::DependenciesArgs;
use crate::consts::{ARG_FROM_MODULE, ARG_LEVEL, ARG_TO_MODULE, LEVEL_MODULE};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct ModulesAnswer {
    snapshot: SnapshotInfo,
    level: &'static str,
    /// Number of modules, also those that were cut from the list.
    total: usize,
    /// The `offset` of the next page of `modules`; nothing if the last module is listed.
    next_offset: Option<usize>,
    /// The most referenced modules first.
    modules: Vec<ModuleRow>,
    /// The rings among all modules, each with the dependencies that end it.
    cycles: Vec<CycleOut>,
    /// The rings that only probable references close (the resolver is not sure about the
    /// dependencies in `unsure`); no ring of `cycles` is repeated.
    possible_cycles: Vec<PossibleCycleOut>,
    /// The dependencies against the layering among all modules.
    violations: Vec<ViolationOut>,
    /// The modules that stand out, the most used first.
    risks: Vec<RiskOut>,
    notice: Option<CodeReport>,
}

#[derive(Serialize)]
struct PlacesAnswer<'a> {
    snapshot: SnapshotInfo,
    level: &'static str,
    /// The depending module.
    from: &'a str,
    /// The module it depends on.
    to: &'a str,
    /// Number of places, also those that were cut from the list.
    total: usize,
    /// The `offset` of the next page of `places`; nothing if the last place is listed.
    next_offset: Option<usize>,
    /// The places of the dependency in the order of the files.
    places: Vec<PlaceOut>,
    notice: Option<CodeReport>,
}

/// Whether the arguments ask for the modules and for nothing else.
fn asks_for_modules(args: &DependenciesArgs) -> bool {
    args.level.as_deref() == Some(LEVEL_MODULE)
        && args.symbol.is_none()
        && args.layer.is_none()
        && args.direction.is_none()
        && args.include_tests.is_none()
}

impl Tools {
    /// The answer for `level` `module`. Every other value of `level`, and any of `symbol`,
    /// `layer`, `direction` and `include_tests` next to it, is `MCP-101` with
    /// `params.detail = level`. With `from_module` and `to_module` the answer lists the places of
    /// that one dependency; one of the two alone is `MCP-101` with the name of the missing one.
    pub(super) fn module_answer(&self, args: &DependenciesArgs) -> Result<Value, McpError> {
        if !asks_for_modules(args) {
            return Err(McpError::ArgumentsInvalid(ARG_LEVEL.to_owned()));
        }
        match (args.from_module.as_deref(), args.to_module.as_deref()) {
            (None, None) => self.modules_table(args),
            (Some(from), Some(to)) => self.places_answer(args, (from, to)),
            (Some(_), None) => Err(McpError::ArgumentsInvalid(ARG_TO_MODULE.to_owned())),
            (None, Some(_)) => Err(McpError::ArgumentsInvalid(ARG_FROM_MODULE.to_owned())),
        }
    }

    fn modules_table(&self, args: &DependenciesArgs) -> Result<Value, McpError> {
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let depth = usize::try_from(args.depth.unwrap_or_default()).unwrap_or_default();
        let full = self.index().namespace_graph(scope.snapshot.id)?;
        let graph = full.collapsed(depth);
        let report = ModuleReport::of(&graph, &scope.project.layers).judged_on(&full, depth);
        let possible = self
            .index()
            .possible_namespace_graph(scope.snapshot.id)?
            .collapsed(depth);
        let (shown, next_offset) = window.page_of(report.kept(window.fetch()));
        to_json(&ModulesAnswer {
            snapshot: scope.info.clone(),
            level: LEVEL_MODULE,
            total: graph.namespaces.len(),
            next_offset,
            modules: report.rows(&shown),
            cycles: report.cycles(),
            possible_cycles: possible_cycles(&graph, &possible),
            violations: report.violation_rows(),
            risks: report.risks(self.risks()),
            notice: window.notice(next_offset, Some(graph.namespaces.len())),
        })
    }

    fn places_answer(
        &self,
        args: &DependenciesArgs,
        ends: (&str, &str),
    ) -> Result<Value, McpError> {
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let depth = usize::try_from(args.depth.unwrap_or_default()).unwrap_or_default();
        let between = Between {
            from: ends.0,
            to: ends.1,
            depth,
        };
        let found = places_between(self.places(), scope.snapshot.id, &between, window.fetch())?;
        let next_offset = window.next_offset(found.total);
        let (places, _) = window.page_of(found.places);
        to_json(&PlacesAnswer {
            snapshot: scope.info.clone(),
            level: LEVEL_MODULE,
            from: ends.0,
            to: ends.1,
            notice: cut_notice(window, found.total, None),
            total: found.total,
            next_offset,
            places,
        })
    }
}
