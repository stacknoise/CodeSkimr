//! Aggregated dependencies between layers.

use crate::project::LayerName;

/// Aggregated dependency between two namespaces or layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerEdge {
    /// Depending side.
    pub from: LayerName,
    /// Depended-upon side.
    pub to: LayerName,
    /// Number of references behind the edge.
    pub count: u32,
    /// Whether the edge breaks the declared layering.
    pub violates_layering: bool,
    /// Whether the edge is part of a dependency cycle.
    pub in_cycle: bool,
}

/// A dependency between two layers that only `probable` references show (issue #1061): a name that
/// the resolver could not narrow down to one symbol. It is no edge of the layer graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbableEdge {
    /// Depending side.
    pub from: LayerName,
    /// Depended-upon side.
    pub to: LayerName,
    /// How many places (not candidates) refer into the layer, and to no candidate of their own.
    pub places: u32,
}

/// The probable pairs that no certain edge has: a pair that is certain already needs no hint.
#[must_use]
pub fn only_probable(certain: &[LayerEdge], found: Vec<ProbableEdge>) -> Vec<ProbableEdge> {
    found
        .into_iter()
        .filter(|edge| {
            !certain
                .iter()
                .any(|known| known.from == edge.from && known.to == edge.to)
        })
        .collect()
}

/// The imports that name a package of the workspace and no symbol of it (ADR 0136). The code
/// that the package generates or a macro makes is not in the source files, so level 1 knows the
/// dependency but not what it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateUses {
    /// The name by which code writes the package.
    pub name: String,
    /// The qualified name of the module symbol of its root file, which tells the layer it is in.
    pub module: String,
    /// How many imports point to the package as a whole.
    pub places: u32,
}
