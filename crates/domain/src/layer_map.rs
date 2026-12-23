//! The dependency map of the layers as a picture: one box per layer, placed by the layered graph
//! layout (blueprint 15, screen 3). The layers keep the order they are declared in, outer layers
//! first (ADR 0031), so a reference that points against that order shows as an upward edge.

use std::collections::{HashMap, HashSet};

use crate::error::ModelError;
use crate::graph_layout::{
    Layout, LayoutEdge, LayoutGraph, LayoutNode, LayoutParams, NodeIndex, NodeSize,
};
use crate::layer::{LayerEdge, ProbableEdge};
use crate::project::{Layer, LayerName, layer_row};

/// The placed layers of one dependency map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerMap {
    /// The name of every box, indexed like the placements of the layout: the declared layers in
    /// their order, then layers that only the edges name (declared at scan time, gone since).
    pub names: Vec<LayerName>,
    /// Where every box is, and how large the picture is.
    pub layout: Layout,
    /// The layers of the side lane (ADR 0280): they stand beside all rows, so the layout does not
    /// place them; the caller puts them next to the picture.
    pub side: Vec<LayerName>,
}

/// Places the layers and the dependencies between them. Every declared layer sits in its own row
/// in its declared position, or in the row its `level` names, where layers of the same level share
/// the row (ADR 0280); a layer of the side lane is left out of the layout and listed in `side`;
/// a layer that only the edges name is placed by its edges. The probable
/// dependencies are not drawn as edges of the graph, but they pull their layers together like the
/// certain ones, so a layer that only they connect does not sit alone in a far corner.
///
/// # Errors
/// [`ModelError`] if the graph cannot be built, which would be a bug of this function.
pub fn layer_map(
    layers: &[Layer],
    edges: &[LayerEdge],
    probable: &[ProbableEdge],
    node: NodeSize,
    params: &LayoutParams,
) -> Result<LayerMap, ModelError> {
    let (names, rows, side) = layer_names(layers, edges);
    let nodes = (0..names.len())
        .map(|position| LayoutNode {
            size: node,
            rank: rows.get(position).copied(),
        })
        .collect();
    let positions: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(position, name)| (name.as_str(), position))
        .collect();
    let pairs = edges
        .iter()
        .map(|edge| (&edge.from, &edge.to))
        .chain(probable.iter().map(|edge| (&edge.from, &edge.to)));
    let links = pairs
        .filter_map(|(from, to)| {
            Some(LayoutEdge {
                from: NodeIndex::new(*positions.get(from.as_str())?),
                to: NodeIndex::new(*positions.get(to.as_str())?),
            })
        })
        .collect();
    let layout = LayoutGraph::new(nodes, links)?.layout(params);
    Ok(LayerMap {
        names,
        layout,
        side,
    })
}

/// The distinct names of the layers that stand in a row, declared layers first, the row of each
/// declared one, and the names of the side lane.
fn layer_names(
    layers: &[Layer],
    edges: &[LayerEdge],
) -> (Vec<LayerName>, Vec<u32>, Vec<LayerName>) {
    let mut names = Vec::new();
    let mut rows = Vec::new();
    let mut side = Vec::new();
    let mut seen = HashSet::new();
    for (position, layer) in layers.iter().enumerate() {
        match layer_row(layers, position) {
            Some(row) if seen.insert(layer.name.as_str()) => {
                names.push(layer.name.clone());
                rows.push(row);
            }
            None if seen.insert(layer.name.as_str()) => side.push(layer.name.clone()),
            _ => {}
        }
    }
    for name in edges.iter().flat_map(|edge| [&edge.from, &edge.to]) {
        push_new(&mut names, &mut seen, name);
    }
    (names, rows, side)
}

fn push_new<'a>(names: &mut Vec<LayerName>, seen: &mut HashSet<&'a str>, name: &'a LayerName) {
    if seen.insert(name.as_str()) {
        names.push(name.clone());
    }
}
