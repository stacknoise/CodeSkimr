//! The files of a project and the dependencies between them (ADR 0193, point 7): the file level
//! of the dependency matrix and of the bundled view. A file belongs to the module that owns its
//! symbols and so to the layer of that module; the dependencies are the certain references
//! between two different files, without tests.

use std::collections::{BTreeMap, BTreeSet};

use codeskimr_domain::{
    Layer, NamespaceEdge, NamespaceGraph, NamespaceNode, QualifiedName, SnapshotId, find_cycles,
    layer_position, leading_segments,
};
use serde::Serialize;

use crate::error::CodedError;
use crate::ports::{FileEdge, ReferencePlaces};

/// One file of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileRow {
    /// Path of the file, relative to the project.
    pub path: String,
    /// The module that owns the file, `None` if no namespace holds its symbols.
    pub module: Option<String>,
    /// Name of the layer of that module.
    pub layer: Option<String>,
    /// References from other files to it.
    pub incoming: u32,
    /// References from it to other files.
    pub outgoing: u32,
    /// Whether it is part of a ring of files.
    pub in_cycle: bool,
    /// Number of its outgoing dependencies that break the layering.
    pub violations: u32,
}

/// A dependency between two files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileLink {
    /// Path of the depending file.
    pub from: String,
    /// Path of the file it depends on.
    pub to: String,
    /// Number of references behind the edge.
    pub count: u32,
    /// Whether the edge breaks the layering of the two modules.
    pub violates_layering: bool,
    /// Whether the edge lies on a ring of files.
    pub in_cycle: bool,
}

/// The files that are kept, their dependencies and how many files were left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FileReport {
    /// The kept files, the most referenced first.
    pub files: Vec<FileRow>,
    /// The dependencies between kept files.
    pub links: Vec<FileLink>,
    /// How many files with a dependency the report leaves out.
    pub files_more: u32,
    /// How many rings of files there are among all files.
    pub cycles: u32,
}

/// The wishes of a report: the layers, the depth modules are merged to and the most files kept.
#[derive(Debug, Clone, Copy)]
pub struct FileScope<'a> {
    /// The layers of the project.
    pub layers: &'a [Layer],
    /// The depth the modules are merged to; zero keeps every namespace.
    pub depth: usize,
    /// The most files the report keeps.
    pub max: usize,
}

/// The files of a snapshot with their dependencies.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn file_report(
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
    scope: &FileScope<'_>,
) -> Result<FileReport, CodedError> {
    let graph = references.namespaces(snapshot)?;
    let owners = graph.owners();
    let mut votes: BTreeMap<String, BTreeMap<&str, u32>> = BTreeMap::new();
    let owned = references.file_owners(snapshot)?;
    for owner in &owned {
        let Some(node) = owners
            .owner_of(owner.symbol.as_str())
            .and_then(|at| graph.namespaces.get(at))
        else {
            continue;
        };
        let module = leading_segments(node.name.as_str(), scope.depth);
        *votes
            .entry(owner.path.as_str().to_owned())
            .or_default()
            .entry(module)
            .or_default() += 1;
    }
    let module_of = votes
        .into_iter()
        .filter_map(|(path, counted)| Some((path, majority(&counted)?)))
        .collect();
    let edges = references.file_edges(snapshot)?;
    Ok(Builder::new(&edges, &module_of, scope).report())
}

/// The module with the most symbols of a file; the first by name if several have as many, so that
/// a file with symbols of two namespaces always lands in the same one.
fn majority(counted: &BTreeMap<&str, u32>) -> Option<String> {
    counted
        .iter()
        .max_by_key(|(name, count)| (**count, std::cmp::Reverse(**name)))
        .map(|(name, _)| (*name).to_owned())
}

/// The numbers of one file while the report is built.
#[derive(Default, Clone)]
struct Tally {
    incoming: u32,
    outgoing: u32,
    violations: u32,
}

/// Prefix of the names the files get in the graph that finds the rings: the numbers of the files,
/// because a path may hold characters that a name does not.
const RING_NODE: &str = "f";

/// The rings of files: their edges, their files and how many there are.
#[derive(Default)]
struct Rings {
    edges: BTreeSet<(usize, usize)>,
    files: BTreeSet<usize>,
    count: usize,
}

/// The graph of files with everything the rows and links need.
struct Builder<'a> {
    names: Vec<&'a str>,
    edges: Vec<NamespaceEdge>,
    counts: Vec<Tally>,
    broken: Vec<bool>,
    module_of: &'a BTreeMap<String, String>,
    scope: &'a FileScope<'a>,
}

impl<'a> Builder<'a> {
    fn new(
        file_edges: &'a [FileEdge],
        module_of: &'a BTreeMap<String, String>,
        scope: &'a FileScope<'a>,
    ) -> Self {
        let names: Vec<&str> = file_edges
            .iter()
            .flat_map(|edge| [edge.from.as_str(), edge.to.as_str()])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let at = |path: &str| names.binary_search(&path).unwrap_or_default();
        let edges: Vec<NamespaceEdge> = file_edges
            .iter()
            .map(|edge| NamespaceEdge {
                from: at(edge.from.as_str()),
                to: at(edge.to.as_str()),
                count: edge.count,
            })
            .collect();
        let mut builder = Self {
            counts: vec![Tally::default(); names.len()],
            broken: Vec::new(),
            names,
            edges,
            module_of,
            scope,
        };
        builder.broken = builder
            .edges
            .iter()
            .map(|edge| builder.breaks(edge))
            .collect();
        builder.count();
        builder
    }

    fn layer_of(&self, file: usize) -> Option<usize> {
        let module = self.module_of.get(*self.names.get(file)?)?;
        layer_position(self.scope.layers, module)
    }

    fn breaks(&self, edge: &NamespaceEdge) -> bool {
        let layers = self.scope.layers;
        let (Some(from), Some(to)) = (self.layer_of(edge.from), self.layer_of(edge.to)) else {
            return false;
        };
        matches!(
            (layers.get(from), layers.get(to)),
            (Some(source), Some(target)) if !source.allows(&target.name)
        )
    }

    fn count(&mut self) {
        for (edge, &broken) in self.edges.iter().zip(&self.broken) {
            if let Some(from) = self.counts.get_mut(edge.from) {
                from.outgoing = from.outgoing.saturating_add(edge.count);
                from.violations = from.violations.saturating_add(u32::from(broken));
            }
            if let Some(to) = self.counts.get_mut(edge.to) {
                to.incoming = to.incoming.saturating_add(edge.count);
            }
        }
    }

    /// The edges that lie on a ring and the files that are on one.
    fn rings(&self) -> Rings {
        let nodes: Vec<NamespaceNode> = (0..self.names.len())
            .filter_map(|at| QualifiedName::new(format!("{RING_NODE}{at}")).ok())
            .map(|name| NamespaceNode::counted(name, 0, 1))
            .collect();
        if nodes.len() != self.names.len() {
            return Rings::default();
        }
        let graph = NamespaceGraph {
            namespaces: nodes,
            edges: self.edges.clone(),
        };
        let rings = find_cycles(&graph);
        let on_edges = rings
            .iter()
            .flat_map(|ring| ring.edges.iter().map(|edge| (edge.from, edge.to)))
            .collect();
        let members = rings
            .iter()
            .flat_map(|ring| ring.modules.iter().copied())
            .collect();
        Rings {
            edges: on_edges,
            files: members,
            count: rings.len(),
        }
    }

    fn weight(&self, at: usize) -> u64 {
        self.counts.get(at).map_or(0, |one| {
            u64::from(one.incoming).saturating_add(u64::from(one.outgoing))
        })
    }

    /// The `max` files with the most references, the most referenced first.
    fn kept(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.names.len()).collect();
        all.sort_by_key(|&at| (std::cmp::Reverse(self.weight(at)), at));
        all.truncate(self.scope.max);
        all
    }

    fn row(&self, at: usize, in_ring: &BTreeSet<usize>) -> Option<FileRow> {
        let path = (*self.names.get(at)?).to_owned();
        let module = self.module_of.get(&path).cloned();
        let layer = self
            .layer_of(at)
            .and_then(|found| self.scope.layers.get(found))
            .map(|layer| layer.name.as_str().to_owned());
        let own = self.counts.get(at)?;
        Some(FileRow {
            path,
            module,
            layer,
            incoming: own.incoming,
            outgoing: own.outgoing,
            in_cycle: in_ring.contains(&at),
            violations: own.violations,
        })
    }

    fn link(
        &self,
        edge: &NamespaceEdge,
        broken: bool,
        ring_edges: &BTreeSet<(usize, usize)>,
    ) -> Option<FileLink> {
        Some(FileLink {
            from: (*self.names.get(edge.from)?).to_owned(),
            to: (*self.names.get(edge.to)?).to_owned(),
            count: edge.count,
            violates_layering: broken,
            in_cycle: ring_edges.contains(&(edge.from, edge.to)),
        })
    }

    fn report(&self) -> FileReport {
        let rings = self.rings();
        let kept = self.kept();
        let shown: BTreeSet<usize> = kept.iter().copied().collect();
        let links = self
            .edges
            .iter()
            .zip(&self.broken)
            .filter(|(edge, _)| shown.contains(&edge.from) && shown.contains(&edge.to))
            .filter_map(|(edge, &broken)| self.link(edge, broken, &rings.edges))
            .collect();
        FileReport {
            files: kept
                .iter()
                .filter_map(|&at| self.row(at, &rings.files))
                .collect(),
            links,
            files_more: u32::try_from(self.names.len().saturating_sub(kept.len()))
                .unwrap_or(u32::MAX),
            cycles: u32::try_from(rings.count).unwrap_or(u32::MAX),
        }
    }
}
