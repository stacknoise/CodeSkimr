//! Layers suggested from the measured dependencies (ADR 0145).
//!
//! The namespaces are the nodes of the [`NamespaceGraph`]. The edges that close a ring (the
//! resolution of [`find_cycles`]) are set aside; in what is left, every namespace gets a **level**
//! (0 if it uses nothing, else one more than the highest level it uses). A level is a layer. When
//! there are too many, the two adjacent layers with the fewest references between them merge.
//! The set-aside edges, and every other edge that points to a higher layer, are **back
//! references**: once the layers are saved, they break `may_use`.
//!
//! The result is a proposal. Nothing here reads or writes a file.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::consts::LAYER_NAME_PREFIX;
use crate::module_graph::find_cycles;
use crate::namespace_graph::{NamespaceEdge, NamespaceGraph, leading_segments, name_parts};

/// One proposed layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestedLayer {
    /// The neutral name (`layer-1` is the lowest layer, used by the most).
    pub name: String,
    /// The namespaces of the layer, ordered by name.
    pub namespaces: Vec<String>,
    /// The lower layers it uses, lowest first; empty if it uses no other layer.
    pub may_use: Vec<String>,
    /// How many references start in this layer and point to a higher one.
    pub back_references: u32,
}

/// A dependency that breaks the proposed layering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackReference {
    /// The depending namespace.
    pub from: String,
    /// The namespace it depends on.
    pub to: String,
    /// The layer of `from`.
    pub from_layer: String,
    /// The layer of `to`.
    pub to_layer: String,
    /// Number of references behind the edge.
    pub count: u32,
}

/// The proposal for one project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerSuggestion {
    /// The layers, lowest first (the order they get in the file).
    pub layers: Vec<SuggestedLayer>,
    /// The dependencies against the proposed layering, most references first.
    pub back_references: Vec<BackReference>,
    /// The references between namespaces that the proposal is based on.
    pub references: u32,
    /// The namespaces that no dependency touches; they get no layer.
    pub unplaced: Vec<String>,
    /// The namespaces that were put into the layer of the namespace above them, because a layer
    /// owns everything below its namespaces.
    pub followed_parent: Vec<String>,
}

/// The positions of the namespaces that an edge touches, ascending.
fn touched(graph: &NamespaceGraph) -> BTreeSet<usize> {
    graph
        .edges
        .iter()
        .flat_map(|edge| [edge.from, edge.to])
        .collect()
}

/// The edges without the ones that end a ring.
fn forward_edges(graph: &NamespaceGraph) -> Vec<NamespaceEdge> {
    let cut: BTreeSet<(usize, usize)> = find_cycles(graph)
        .iter()
        .flat_map(|ring| ring.resolution.iter().map(|edge| (edge.from, edge.to)))
        .collect();
    graph
        .edges
        .iter()
        .filter(|edge| !cut.contains(&(edge.from, edge.to)))
        .cloned()
        .collect()
}

/// The level of every namespace that an edge touches: the longest path to a namespace that uses
/// nothing. `edges` must have no ring.
fn levels(edges: &[NamespaceEdge], nodes: &BTreeSet<usize>) -> BTreeMap<usize, usize> {
    let mut open: BTreeMap<usize, usize> = nodes.iter().map(|&node| (node, 0)).collect();
    let mut users: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for edge in edges {
        *open.entry(edge.from).or_default() += 1;
        users.entry(edge.to).or_default().push(edge.from);
    }
    let mut level: BTreeMap<usize, usize> = nodes.iter().map(|&node| (node, 0)).collect();
    let mut ready: Vec<usize> = open
        .iter()
        .filter_map(|(&node, &uses)| (uses == 0).then_some(node))
        .collect();
    while let Some(node) = ready.pop() {
        let own = level.get(&node).copied().unwrap_or_default();
        for &user in users.get(&node).map(Vec::as_slice).unwrap_or_default() {
            let slot = level.entry(user).or_default();
            *slot = (*slot).max(own + 1);
            if let Some(uses) = open.get_mut(&user) {
                *uses -= 1;
                if *uses == 0 {
                    ready.push(user);
                }
            }
        }
    }
    level
}

/// The references between two adjacent layers `low` and `low + 1`, in either direction.
fn between(edges: &[NamespaceEdge], layer: &BTreeMap<usize, usize>, low: usize) -> u32 {
    edges
        .iter()
        .filter(|edge| {
            let ends = (layer.get(&edge.from), layer.get(&edge.to));
            matches!(ends, (Some(&a), Some(&b)) if a.min(b) == low && a.max(b) == low + 1)
        })
        .map(|edge| edge.count)
        .sum()
}

/// Merges the adjacent layers with the fewest references between them until at most `max` are
/// left (ties: the lower pair). Layers are numbered from 0 without gaps.
fn merge_down(edges: &[NamespaceEdge], layer: &mut BTreeMap<usize, usize>, max: usize) {
    loop {
        let count = layer.values().copied().max().map_or(0, |top| top + 1);
        if count <= max.max(1) {
            return;
        }
        let low = (0..count - 1)
            .min_by_key(|&low| (between(edges, layer, low), low))
            .unwrap_or_default();
        for slot in layer.values_mut() {
            if *slot > low {
                *slot -= 1;
            }
        }
    }
}

/// The names of the namespaces above `name`, nearest first.
fn parents(name: &str) -> impl Iterator<Item = &str> {
    (1..name_parts(name).len())
        .rev()
        .map(move |depth| leading_segments(name, depth))
}

/// Puts every namespace into the layer of the nearest namespace above it that has one (a layer
/// owns everything below its namespaces, so it could not be anywhere else). Returns the names
/// that moved.
fn follow_parents(graph: &NamespaceGraph, layer: &mut BTreeMap<usize, usize>) -> BTreeSet<String> {
    let by_name: HashMap<String, usize> = layer
        .keys()
        .map(|&node| (graph.name_at(node), node))
        .collect();
    let mut order: Vec<(String, usize)> = by_name.iter().map(|(n, &p)| (n.clone(), p)).collect();
    order.sort();
    let mut moved = BTreeSet::new();
    for (name, node) in order {
        let above = parents(&name)
            .find_map(|parent| by_name.get(parent))
            .and_then(|parent| layer.get(parent).copied());
        let own = layer.get(&node).copied();
        if let (Some(above), Some(own)) = (above, own)
            && above != own
        {
            layer.insert(node, above);
            moved.insert(name);
        }
    }
    moved
}

/// Renumbers the layers from 0 without gaps, after namespaces moved out of some.
fn compact(layer: &mut BTreeMap<usize, usize>) {
    let used: BTreeSet<usize> = layer.values().copied().collect();
    let rank: HashMap<usize, usize> = used.into_iter().enumerate().map(|(r, l)| (l, r)).collect();
    for slot in layer.values_mut() {
        *slot = rank.get(slot).copied().unwrap_or_default();
    }
}

fn layer_name(index: usize) -> String {
    format!("{LAYER_NAME_PREFIX}{}", index + 1)
}

/// What the edges are for the layering: to a lower layer (allowed, and what the layer uses),
/// inside one layer (nothing), or to a higher layer (a back reference).
fn classify(
    graph: &NamespaceGraph,
    layer: &BTreeMap<usize, usize>,
) -> (BTreeMap<usize, BTreeSet<usize>>, Vec<BackReference>) {
    let mut uses: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut back = Vec::new();
    for edge in &graph.edges {
        let (Some(&from), Some(&to)) = (layer.get(&edge.from), layer.get(&edge.to)) else {
            continue;
        };
        if to < from {
            uses.entry(from).or_default().insert(to);
        } else if to > from {
            back.push(BackReference {
                from: graph.name_at(edge.from),
                to: graph.name_at(edge.to),
                from_layer: layer_name(from),
                to_layer: layer_name(to),
                count: edge.count,
            });
        }
    }
    back.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.from.cmp(&b.from)));
    (uses, back)
}

/// Proposes layers for `graph`, at most `max_layers` (at least one). The same graph gives the
/// same proposal.
#[must_use]
pub fn suggest_layers(graph: &NamespaceGraph, max_layers: usize) -> LayerSuggestion {
    let nodes = touched(graph);
    let forward = forward_edges(graph);
    let mut layer = levels(&forward, &nodes);
    merge_down(&forward, &mut layer, max_layers);
    let moved = follow_parents(graph, &mut layer);
    compact(&mut layer);
    let count = layer.values().copied().max().map_or(0, |top| top + 1);
    let (uses, back) = classify(graph, &layer);
    let layers = (0..count)
        .map(|index| SuggestedLayer {
            name: layer_name(index),
            namespaces: namespaces_in(graph, &layer, index),
            may_use: uses
                .get(&index)
                .map(|lower| lower.iter().map(|&low| layer_name(low)).collect())
                .unwrap_or_default(),
            back_references: back
                .iter()
                .filter(|reference| reference.from_layer == layer_name(index))
                .map(|reference| reference.count)
                .sum(),
        })
        .collect();
    LayerSuggestion {
        layers,
        back_references: back,
        references: graph.edges.iter().map(|edge| edge.count).sum(),
        unplaced: (0..graph.namespaces.len())
            .filter(|node| !nodes.contains(node))
            .map(|node| graph.name_at(node))
            .collect(),
        followed_parent: moved.into_iter().collect(),
    }
}

fn namespaces_in(
    graph: &NamespaceGraph,
    layer: &BTreeMap<usize, usize>,
    index: usize,
) -> Vec<String> {
    let mut found: Vec<String> = layer
        .iter()
        .filter(|&(_, &at)| at == index)
        .map(|(&node, _)| graph.name_at(node))
        .collect();
    found.sort();
    found
}
