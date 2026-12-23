//! The command behind the dependency map: the layers of the newest scan, placed by the graph
//! layout, with the aggregated dependencies between them. The layout is computed here, in Rust;
//! the UI only draws the result (blueprint 15.5).

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::Graph;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository, ReferencePlaces};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::root_lookup::Layering;
use codeskimr_domain::{
    Layer, LayerEdge, LayerLevel, LayerMap, NodePlacement, NodeSize, Permission, Project,
    ProjectId, Snapshot, SnapshotId, layer_map, only_probable,
};
use serde::{Deserialize, Serialize};

use super::consts::{BAND_PAD_DIVISOR, GRAPH_DESCRIPTION, GRAPH_LAYERS, GRAPH_TITLE};
use super::graph_focus::namespaces_out;
use super::graph_types::types_out;
use super::graph_wrap::{Extent, add_lane, arrange};

/// What a box of the map stands for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// One box per layer.
    #[default]
    Layers,
    /// One box per namespace, in the row of its layer.
    Namespaces,
    /// One type in the middle, the types that use it above and the types it uses below.
    Types,
}

/// The input of `graph.layers`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GraphInput {
    /// Id of the project.
    pub project: u64,
    /// What a box stands for; the layers if left out.
    #[serde(default)]
    pub level: Level,
    /// On the level `namespaces`: merge the namespaces into their first `depth` segments; zero (or
    /// left out) keeps every namespace.
    #[serde(default)]
    pub depth: u32,
    /// On the level `types`: id of the type in the middle.
    #[serde(default)]
    pub focus: Option<u64>,
    /// On the level `namespaces`: name of the namespace in the middle; the one with the most
    /// dependencies if left out or unknown.
    #[serde(default)]
    pub namespace: Option<String>,
}

/// One layer box of the map. `x` and `y` are the top-left corner in layout units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoxOut {
    /// Name of the layer, namespace or type; the key of the box in the links.
    pub name: String,
    /// The text of the box: the short name; the namespace path is in `context`.
    pub label: String,
    /// The path of namespaces in front of a type, as a breadcrumb; empty where there is none.
    pub context: String,
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width of the box.
    pub width: u32,
    /// Height of the box.
    pub height: u32,
    /// Row, counted from 0 at the top.
    pub rank: u32,
    /// Position in the row, counted from 0 on the left.
    pub order: u32,
    /// Name of the layer that owns the box; for a layer box its own name.
    pub layer: Option<String>,
    /// Number of types in a namespace box; `None` on the layer level.
    pub types: Option<u32>,
    /// Id of the type of a box on the level `types`; `None` on the other levels.
    pub symbol: Option<u64>,
}

impl BoxOut {
    /// A box of a layer or a namespace at its place; the label is the name.
    pub(super) fn placed(
        name: &str,
        place: &NodePlacement,
        size: NodeSize,
        layer: Option<String>,
        types: Option<u32>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            label: name.to_owned(),
            context: String::new(),
            x: place.x,
            y: place.y,
            width: size.width,
            height: size.height,
            rank: place.rank,
            order: place.order,
            layer,
            types,
            symbol: None,
        }
    }
}

/// The background of one layer: a stripe over the whole width behind the rows of its boxes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BandOut {
    /// Name of the layer.
    pub name: String,
    /// Row of the layer, counted from 0 at the top. Layers of one row (ADR 0280) have the same
    /// rank and the same stripe; the layers of the side lane come after the last row.
    pub rank: u32,
    /// Top edge.
    pub y: u32,
    /// Height of the stripe.
    pub height: u32,
    /// Whether the layer is in the side lane (ADR 0280): its stripe is the column beside the
    /// rows, so `x` and `width` say where it is.
    pub lane: bool,
    /// Left edge of the stripe of the side lane; 0 for a row.
    pub x: u32,
    /// Width of the stripe of the side lane; 0 for a row, which spans the picture.
    pub width: u32,
}

/// One dependency between two layers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkOut {
    /// The depending layer.
    pub from: String,
    /// The layer it depends on.
    pub to: String,
    /// Number of references behind the edge.
    pub count: u32,
    /// Whether the edge breaks the declared layering.
    pub violates_layering: bool,
    /// Whether the edge is part of a dependency cycle.
    pub in_cycle: bool,
}

/// The answer of `graph.layers`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct GraphOut {
    /// Id of the snapshot drawn, `None` before the first scan.
    pub snapshot: Option<u64>,
    /// Width of the whole picture.
    pub width: u32,
    /// Height of the whole picture.
    pub height: u32,
    /// The placed boxes: the layers in layout order of the project, or the namespaces.
    pub boxes: Vec<BoxOut>,
    /// The stripes of the layers that have boxes, outer layers first.
    pub bands: Vec<BandOut>,
    /// The dependencies between the layers.
    pub links: Vec<LinkOut>,
    /// On the level `types`: the type in the middle and what the picture leaves out.
    pub focus: Option<FocusOut>,
    /// On the level `layers`: the packages of the workspace whose imports name no symbol (ADR 0136).
    pub unresolved: Vec<UnresolvedOut>,
    /// On the level `layers`: the dependencies that only probable references show, apart from
    /// the certain `links` (issue #1061, mock 68 A).
    pub probable: Vec<ProbableOut>,
}

/// A dependency between two layers that only probable references show: a name that fits several
/// symbols, none of them in the layer of the caller. No rule judges it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbableOut {
    /// The depending layer.
    pub from: String,
    /// The layer it may depend on.
    pub to: String,
    /// How many places refer into the layer.
    pub places: u32,
}

/// The imports that name a package of the workspace and no symbol of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnresolvedOut {
    /// The package as code writes it.
    pub package: String,
    /// The layer that holds the package, if one does.
    pub layer: Option<String>,
    /// How many imports point to the package as a whole.
    pub places: u32,
}

/// The type in the middle of a map on the level `types`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FocusOut {
    /// Id of the type; `None` for a namespace.
    pub symbol: Option<u64>,
    /// Qualified name of the type, as the name of its box.
    pub name: String,
    /// Number of types that use it and are not drawn.
    pub users_more: u32,
    /// Number of types it uses that are not drawn.
    pub used_more: u32,
}

/// What the map reads: the project repository for the layers, the index for the layer graph, and
/// the configured look of the picture.
pub struct GraphPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) index: Arc<dyn CodeIndex>,
    pub(super) references: Arc<dyn ReferencePlaces>,
    pub(super) look: Graph,
}

/// Places the layers of a project and the dependencies between them.
pub struct GraphLayers {
    pub(super) ports: Arc<GraphPorts>,
}

fn link_out(edge: &LayerEdge) -> LinkOut {
    LinkOut {
        from: edge.from.as_str().to_owned(),
        to: edge.to.as_str().to_owned(),
        count: edge.count,
        violates_layering: edge.violates_layering,
        in_cycle: edge.in_cycle,
    }
}

fn boxes_out(map: &LayerMap, look: &Graph) -> Vec<BoxOut> {
    let size = look.node_size();
    map.names
        .iter()
        .zip(&map.layout.placements)
        .map(|(name, place)| {
            let layer = Some(name.as_str().to_owned());
            BoxOut::placed(name.as_str(), place, size, layer, None)
        })
        .collect()
}

/// The stripes behind the rows: one per layer that owns a box, as high as the boxes of its row
/// plus half the gap between rows above and below. Layers in one row get the same stripe
/// (ADR 0280); the layers of the side lane get the column of their boxes.
pub(super) fn bands_out(layers: &[Layer], boxes: &[BoxOut], look: &Graph) -> Vec<BandOut> {
    let pad = look.rank_gap / BAND_PAD_DIVISOR;
    let lane = lane_edge(layers, boxes, pad);
    layers
        .iter()
        .filter_map(|layer| band_of(layer, boxes, pad, lane))
        .collect()
}

/// Where the side lane starts and how far the pictures reach down: the rows end at the lane and
/// the lane runs along all rows. `None` without a side lane.
fn lane_edge(layers: &[Layer], boxes: &[BoxOut], pad: u32) -> Option<(u32, u32)> {
    let side = |found: &&BoxOut| {
        layers.iter().any(|layer| {
            layer.level == Some(LayerLevel::Side)
                && found.layer.as_deref() == Some(layer.name.as_str())
        })
    };
    let left = boxes.iter().filter(side).map(|found| found.x).min()?;
    let bottom = boxes.iter().map(|found| found.y + found.height).max()?;
    Some((left.saturating_sub(pad), bottom + pad))
}

/// The stripe of one layer: around all boxes of the row of its own boxes.
fn band_of(layer: &Layer, boxes: &[BoxOut], pad: u32, edge: Option<(u32, u32)>) -> Option<BandOut> {
    let rank = (boxes.iter())
        .filter(|found| found.layer.as_deref() == Some(layer.name.as_str()))
        .map(|found| found.rank)
        .min()?;
    let same = || {
        boxes
            .iter()
            .filter(move |found| found.rank == rank && found.layer.is_some())
    };
    let lane = layer.level == Some(LayerLevel::Side);
    let top = same().map(|found| found.y).min()?.saturating_sub(pad);
    let bottom = same().map(|found| found.y + found.height).max()? + pad;
    let (top, bottom) = match edge {
        Some((_, all)) if lane => (0, all),
        _ => (top, bottom),
    };
    let left = same().map(|found| found.x).min()?.saturating_sub(pad);
    let right = same().map(|found| found.x + found.width).max()? + pad;
    Some(BandOut {
        name: layer.name.as_str().to_owned(),
        rank,
        y: top,
        height: bottom - top,
        lane,
        x: if lane { left } else { 0 },
        width: if lane {
            right - left
        } else {
            edge.map_or(0, |(start, _)| start)
        },
    })
}

impl Command for GraphLayers {
    type Input = GraphInput;
    type Output = GraphOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(GRAPH_LAYERS),
        title_key: GRAPH_TITLE,
        description_key: GRAPH_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<GraphOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let Some((project, snapshot)) = newest(ports, request.input.project)? else {
            return Ok(GraphOut::default());
        };
        let look = &ports.look;
        let mut out = match request.input.level {
            Level::Layers => layers_out(ports, &project.layers, snapshot.id)?,
            Level::Namespaces => namespaces_out(
                ports,
                &project.layers,
                snapshot.id,
                (request.input.depth, request.input.namespace.as_deref()),
            )?,
            Level::Types => {
                let layering = Layering::load(project.clone(), ports.index.as_ref(), snapshot.id)?;
                types_out(ports, &layering, snapshot.id, request.input.focus)?
            }
        };
        out.snapshot = Some(snapshot.id.get());
        if request.input.level == Level::Layers {
            let size = arrange(
                &mut out.boxes,
                Extent {
                    width: out.width,
                    height: out.height,
                },
                look,
            );
            let size = add_lane(&mut out.boxes, &project.layers, size, look);
            (out.width, out.height) = (size.width, size.height);
            out.bands = bands_out(&project.layers, &out.boxes, look);
        }
        let reach = out.bands.iter().map(|band| band.y + band.height).max();
        out.height = out.height.max(reach.unwrap_or(0));
        Ok(out)
    }
}

/// The project and its newest snapshot; `None` before the first scan.
pub(super) fn newest(
    ports: &GraphPorts,
    project: u64,
) -> Result<Option<(Project, Snapshot)>, CodedError> {
    let id = ProjectId::new(project);
    let found = ports.projects.project(id)?;
    Ok(ports
        .index
        .latest_snapshot(id)?
        .map(|snapshot| (found, snapshot)))
}

fn layers_out(
    ports: &GraphPorts,
    layers: &[Layer],
    snapshot: SnapshotId,
) -> Result<GraphOut, CodedError> {
    let edges = ports.index.layer_edges(snapshot)?;
    let unresolved = ports
        .index
        .crate_uses(snapshot)?
        .into_iter()
        .map(|used| UnresolvedOut {
            layer: layers
                .iter()
                .find(|layer| layer.owns(&used.module))
                .map(|layer| layer.name.as_str().to_owned()),
            package: used.name,
            places: used.places,
        })
        .collect();
    let hinted = only_probable(&edges, ports.index.probable_layer_edges(snapshot, layers)?);
    let probable = (hinted.iter())
        .map(|edge| ProbableOut {
            from: edge.from.as_str().to_owned(),
            to: edge.to.as_str().to_owned(),
            places: edge.places,
        })
        .collect();
    let look = &ports.look;
    let (size, params) = (look.node_size(), look.layout_params());
    let map = layer_map(layers, &edges, &hinted, size, &params).map_err(CodedError::caused_by)?;
    Ok(GraphOut {
        width: map.layout.width,
        height: map.layout.height,
        boxes: boxes_out(&map, look),
        links: edges.iter().map(link_out).collect(),
        unresolved,
        probable,
        ..GraphOut::default()
    })
}

pub(super) fn layer_index(layers: &[Layer], name: &str) -> Option<usize> {
    codeskimr_domain::layer_position(layers, name)
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::LayerName;

    use super::*;

    #[test]
    fn a_dependency_keeps_its_counts_and_flags() {
        let edge = LayerEdge {
            from: LayerName::new("ui").unwrap(),
            to: LayerName::new("core").unwrap(),
            count: 7,
            violates_layering: true,
            in_cycle: false,
        };
        let link = link_out(&edge);
        assert_eq!((link.from.as_str(), link.to.as_str()), ("ui", "core"));
        assert_eq!(link.count, 7);
        assert!(link.violates_layering);
        assert!(!link.in_cycle);
    }
}
