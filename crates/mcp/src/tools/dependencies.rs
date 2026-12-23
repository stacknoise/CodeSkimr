//! `get_dependencies`.

use std::collections::BTreeMap;

use codeskimr_application::access;
use codeskimr_application::ports::{DependencyEdge, DependencyQuery};
use codeskimr_application::root_lookup::Layering;
use codeskimr_domain::{Direction, LayerEdge, Principal};
use serde::Serialize;
use serde_json::Value;

use super::usages::{cut_notice, direction_label, parse_direction};
use super::{PageWindow, Scope, SnapshotInfo, Tools, to_json};
use crate::args::DependenciesArgs;
use crate::consts::{
    ARG_DEPTH, ARG_FROM_MODULE, ARG_LAYER, ARG_SYMBOL_OR_LAYER, ARG_TO_MODULE, READ_TOOL_PERMISSION,
};
use crate::error::{CodeReport, McpError};

/// What the caller asked about.
#[derive(Serialize)]
struct Target {
    /// `symbol` or `layer`.
    kind: &'static str,
    name: String,
}

/// The dependencies between the target's layer (or the target layer itself) and one other layer.
#[derive(Serialize)]
struct LayerLink {
    layer: String,
    /// Number of references behind the link.
    count: u32,
    /// Whether the link breaks the declared layering.
    violates_layering: bool,
    in_cycle: bool,
}

/// One symbol on the far side of a dependency.
#[derive(Serialize)]
struct Dependency {
    id: u64,
    qualified_name: String,
    kind: &'static str,
    path: String,
    layer: Option<String>,
    /// Number of references between the target and this symbol.
    count: u32,
    violates_layering: bool,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    target: Target,
    direction: &'static str,
    /// Number of dependencies, also those that were cut from the list.
    total: usize,
    /// How many of them break the layering.
    violations: usize,
    layers: Vec<LayerLink>,
    /// The `offset` of the next page of `dependencies` (of `layers` for a layer); nothing if the list ends.
    next_offset: Option<usize>,
    dependencies: Vec<Dependency>,
    notice: Option<CodeReport>,
}

/// The first argument that only makes sense with `level` `module`, if one is given.
fn needs_level(args: &DependenciesArgs) -> Option<&'static str> {
    if args.depth.is_some() {
        Some(ARG_DEPTH)
    } else if args.from_module.is_some() {
        Some(ARG_FROM_MODULE)
    } else if args.to_module.is_some() {
        Some(ARG_TO_MODULE)
    } else {
        None
    }
}

/// The layer edge from `from` to `to`, if the scan recorded one.
fn edge_between<'a>(edges: &'a [LayerEdge], from: &str, to: &str) -> Option<&'a LayerEdge> {
    edges
        .iter()
        .find(|edge| edge.from.as_str() == from && edge.to.as_str() == to)
}

/// The two layers of a dependency in the order of the edge, if both are known and differ.
fn layer_pair<'a>(
    direction: Direction,
    own: Option<&'a str>,
    other: Option<&'a str>,
) -> Option<(&'a str, &'a str)> {
    let (own, other) = (own?, other?);
    if own == other {
        return None;
    }
    Some(match direction {
        Direction::Outgoing => (own, other),
        Direction::Incoming => (other, own),
    })
}

/// A dependency edge with its layer and whether it breaks the layering. Only the edges that are
/// listed are turned into a [`Dependency`], so a large type or namespace costs no text for the
/// ones that are cut.
struct Placed<'e> {
    edge: &'e DependencyEdge,
    layer: Option<String>,
    violates_layering: bool,
}

impl<'e> Placed<'e> {
    fn new(
        project: &Layering,
        layers: &[LayerEdge],
        scope: (Direction, Option<&str>),
        edge: &'e DependencyEdge,
    ) -> Self {
        let layer = project.layer_of(edge.other.qualified_name.as_str());
        let violates_layering = layer_pair(scope.0, scope.1, layer.as_deref())
            .and_then(|(from, to)| edge_between(layers, from, to))
            .is_some_and(|found| found.violates_layering);
        Self {
            edge,
            layer,
            violates_layering,
        }
    }

    fn into_dependency(self) -> Dependency {
        let edge = self.edge;
        Dependency {
            id: edge.other.id.get(),
            qualified_name: edge.other.qualified_name.as_str().to_owned(),
            kind: edge.other.kind.label(),
            path: edge.path.as_str().to_owned(),
            layer: self.layer,
            count: edge.count,
            violates_layering: self.violates_layering,
        }
    }
}

/// The links to other layers that the dependencies add up to, in the order of the names.
fn links(
    direction: Direction,
    own: Option<&str>,
    layers: &[LayerEdge],
    found: &[Placed<'_>],
) -> Vec<LayerLink> {
    let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
    for placed in found {
        if let Some(layer) = placed.layer.as_deref() {
            *counts.entry(layer).or_default() += placed.edge.count;
        }
    }
    counts
        .into_iter()
        .filter_map(|(layer, count)| {
            let (from, to) = layer_pair(direction, own, Some(layer))?;
            let recorded = edge_between(layers, from, to);
            Some(LayerLink {
                layer: layer.to_owned(),
                count,
                violates_layering: recorded.is_some_and(|edge| edge.violates_layering),
                in_cycle: recorded.is_some_and(|edge| edge.in_cycle),
            })
        })
        .collect()
}

/// The edges of the window as dependencies.
fn listed(placed: Vec<Placed<'_>>, window: PageWindow) -> Vec<Dependency> {
    placed
        .into_iter()
        .skip(window.offset)
        .take(window.limit)
        .map(Placed::into_dependency)
        .collect()
}

/// The links of one layer to the others, straight from the recorded layer graph.
fn layer_links(direction: Direction, layer: &str, edges: &[LayerEdge]) -> Vec<LayerLink> {
    edges
        .iter()
        .filter_map(|edge| {
            let (own, other) = match direction {
                Direction::Outgoing => (&edge.from, &edge.to),
                Direction::Incoming => (&edge.to, &edge.from),
            };
            (own.as_str() == layer).then(|| LayerLink {
                layer: other.as_str().to_owned(),
                count: edge.count,
                violates_layering: edge.violates_layering,
                in_cycle: edge.in_cycle,
            })
        })
        .collect()
}

/// What the caller wants the dependencies of.
enum Subject<'a> {
    Symbol(&'a str),
    Layer(&'a str),
}

/// A question about one symbol.
struct Ask<'a> {
    text: &'a str,
    direction: Direction,
    include_tests: bool,
}

fn subject(args: &DependenciesArgs) -> Result<Subject<'_>, McpError> {
    match (args.symbol.as_deref(), args.layer.as_deref()) {
        (Some(symbol), None) => Ok(Subject::Symbol(symbol)),
        (None, Some(layer)) => Ok(Subject::Layer(layer)),
        _ => Err(McpError::ArgumentsInvalid(ARG_SYMBOL_OR_LAYER.to_owned())),
    }
}

impl Tools {
    /// The dependencies of a symbol (with everything it contains, so also of a namespace or
    /// type) or of a layer: what it uses (`outgoing`, the default) or what uses it. Each
    /// dependency says whether it breaks the layering the project declares.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for invalid arguments or an unknown
    /// layer, `MCP-202` if the symbol does not exist, `MCP-201` and `MCP-203` for the project,
    /// or the code of a failing port.
    pub fn get_dependencies(
        &self,
        principal: &Principal,
        args: &DependenciesArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        if args.level.is_some() {
            return self.module_answer(args);
        }
        if let Some(argument) = needs_level(args) {
            return Err(McpError::ArgumentsInvalid(argument.to_owned()));
        }
        let subject = subject(args)?;
        let direction = parse_direction(args.direction.as_deref(), Direction::Outgoing)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let layer_edges = self.index().layer_edges(scope.snapshot.id)?;
        let answer = match subject {
            Subject::Symbol(text) => {
                let ask = Ask {
                    text,
                    direction,
                    include_tests: args.include_tests.unwrap_or(false),
                };
                self.symbol_answer(&scope, &ask, (&layer_edges, window))?
            }
            Subject::Layer(name) => layer_answer(&scope, name, direction, &layer_edges)?,
        };
        to_json(&answer.cut_to(window))
    }

    fn symbol_answer(
        &self,
        scope: &Scope,
        ask: &Ask<'_>,
        (layers, window): (&[LayerEdge], PageWindow),
    ) -> Result<Answer, McpError> {
        let direction = ask.direction;
        let found = self.find_symbol(scope, ask.text)?;
        let query = DependencyQuery {
            symbol: found.symbol.id,
            direction,
            include_tests: ask.include_tests,
        };
        let page = self
            .usage_index()
            .dependencies(scope.snapshot.id, &query, u32::MAX)?;
        let layering = self.layering(scope)?;
        let own = layering.layer_of(found.symbol.qualified_name.as_str());
        let placed: Vec<Placed<'_>> = page
            .edges
            .iter()
            .map(|edge| Placed::new(&layering, layers, (direction, own.as_deref()), edge))
            .collect();
        let violations = placed.iter().filter(|p| p.violates_layering).count();
        let links = links(direction, own.as_deref(), layers, &placed);
        let dependencies = listed(placed, window);
        Ok(Answer {
            snapshot: scope.info.clone(),
            target: symbol_target(&found.symbol),
            direction: direction_label(direction),
            total: page.total,
            violations,
            layers: links,
            next_offset: None,
            dependencies,
            notice: None,
        })
    }
}

/// The target of an answer about one symbol.
fn symbol_target(symbol: &codeskimr_domain::Symbol) -> Target {
    Target {
        kind: crate::consts::TARGET_SYMBOL,
        name: symbol.qualified_name.as_str().to_owned(),
    }
}

fn layer_answer(
    scope: &Scope,
    name: &str,
    direction: Direction,
    edges: &[LayerEdge],
) -> Result<Answer, McpError> {
    let known = scope
        .project
        .layers
        .iter()
        .any(|layer| layer.name.as_str() == name);
    if !known {
        return Err(McpError::ArgumentsInvalid(ARG_LAYER.to_owned()));
    }
    let layers = layer_links(direction, name, edges);
    Ok(Answer {
        snapshot: scope.info.clone(),
        target: Target {
            kind: crate::consts::TARGET_LAYER,
            name: name.to_owned(),
        },
        direction: direction_label(direction),
        total: layers.len(),
        violations: layers.iter().filter(|link| link.violates_layering).count(),
        layers,
        next_offset: None,
        dependencies: Vec::new(),
        notice: None,
    })
}

impl Answer {
    /// Cuts the list to the window and adds the notice if anything was cut or the limit was lowered.
    /// The links to layers of a symbol are few and stay on every page; the list of a layer is paged.
    fn cut_to(mut self, window: PageWindow) -> Self {
        if self.dependencies.is_empty() && self.target.kind == crate::consts::TARGET_LAYER {
            self.layers = self
                .layers
                .drain(..)
                .skip(window.offset)
                .take(window.limit)
                .collect();
        } else {
            self.layers.truncate(window.limit);
        }
        self.next_offset = window.next_offset(self.total);
        self.notice = cut_notice(window, self.total, None);
        self
    }
}
