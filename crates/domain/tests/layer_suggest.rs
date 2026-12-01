//! Layers suggested from the dependencies (ADR 0145).

use codeskimr_domain::{
    ModelError, NamespaceEdge, NamespaceGraph, NamespaceNode, QualifiedName, suggest_layers,
};

fn graph(names: &[&str], edges: &[(usize, usize, u32)]) -> Result<NamespaceGraph, ModelError> {
    Ok(NamespaceGraph {
        namespaces: names
            .iter()
            .map(|name| {
                Ok(NamespaceNode {
                    name: QualifiedName::new(*name)?,
                    types: 1,
                })
            })
            .collect::<Result<_, ModelError>>()?,
        edges: edges
            .iter()
            .map(|&(from, to, count)| NamespaceEdge { from, to, count })
            .collect(),
    })
}

const NAMES: [&str; 8] = [
    "audit",
    "billing",
    "config_flow",
    "core",
    "core.errors",
    "lonely",
    "schedule",
    "sensor",
];

/// audit, core and core.errors are used by all; billing uses them; sensor uses billing.
fn shop() -> Result<NamespaceGraph, ModelError> {
    graph(
        &NAMES,
        &[
            (1, 3, 5),
            (1, 0, 2),
            (6, 3, 4),
            (7, 1, 3),
            (2, 3, 2),
            (3, 4, 1),
            (4, 3, 1),
        ],
    )
}

#[test]
fn levels_become_layers_from_the_namespaces_that_use_nothing() -> Result<(), ModelError> {
    let suggestion = suggest_layers(&shop()?, 6);
    let layers: Vec<(&str, Vec<&str>, Vec<&str>)> = suggestion
        .layers
        .iter()
        .map(|layer| {
            (
                layer.name.as_str(),
                layer.namespaces.iter().map(String::as_str).collect(),
                layer.may_use.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        layers,
        vec![
            ("layer-1", vec!["audit", "core", "core.errors"], vec![]),
            (
                "layer-2",
                vec!["billing", "config_flow", "schedule"],
                vec!["layer-1"]
            ),
            ("layer-3", vec!["sensor"], vec!["layer-2"]),
        ]
    );
    assert_eq!(suggestion.unplaced, vec!["lonely"]);
    assert_eq!(suggestion.references, 18);
    Ok(())
}

#[test]
fn the_weaker_edge_of_a_ring_is_a_back_reference() -> Result<(), ModelError> {
    let suggestion = suggest_layers(
        &graph(&["a", "b", "c"], &[(0, 1, 5), (1, 0, 1), (2, 0, 3)])?,
        6,
    );
    assert_eq!(suggestion.back_references.len(), 1);
    let back = &suggestion.back_references[0];
    assert_eq!(
        (back.from.as_str(), back.to.as_str(), back.count),
        ("b", "a", 1)
    );
    assert_eq!(back.from_layer, "layer-1");
    assert_eq!(suggestion.layers[0].back_references, 1);
    Ok(())
}

#[test]
fn too_many_levels_merge_where_the_fewest_references_lie_between() -> Result<(), ModelError> {
    // a < b < c < d in a chain; the edge b -> a has the fewest references.
    let chain = graph(&["a", "b", "c", "d"], &[(1, 0, 1), (2, 1, 9), (3, 2, 9)])?;
    let suggestion = suggest_layers(&chain, 3);
    let names: Vec<Vec<&str>> = suggestion
        .layers
        .iter()
        .map(|layer| layer.namespaces.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(names, vec![vec!["a", "b"], vec!["c"], vec!["d"]]);
    assert!(suggestion.back_references.is_empty());
    Ok(())
}

#[test]
fn a_namespace_below_another_one_follows_its_layer() -> Result<(), ModelError> {
    let nested = graph(
        &["app", "app.util", "base"],
        &[(0, 2, 4), (1, 2, 1), (0, 1, 3)],
    )?;
    let suggestion = suggest_layers(&nested, 6);
    assert_eq!(suggestion.followed_parent, vec!["app.util"]);
    let owner = |name: &str| {
        suggestion
            .layers
            .iter()
            .find(|layer| layer.namespaces.iter().any(|n| n == name))
            .map(|layer| layer.name.clone())
    };
    assert_eq!(owner("app"), owner("app.util"));
    Ok(())
}

#[test]
fn a_graph_without_edges_proposes_nothing() -> Result<(), ModelError> {
    let suggestion = suggest_layers(&graph(&["a", "b"], &[])?, 6);
    assert!(suggestion.layers.is_empty());
    assert_eq!(suggestion.unplaced, vec!["a", "b"]);
    Ok(())
}

#[test]
fn the_same_graph_gives_the_same_proposal() -> Result<(), ModelError> {
    assert_eq!(suggest_layers(&shop()?, 6), suggest_layers(&shop()?, 6));
    Ok(())
}
