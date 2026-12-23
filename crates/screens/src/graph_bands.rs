//! The stripes behind the rows of the dependency map and the column of the side lane (ADR 0280),
//! worked out from the places of the boxes. The command of the map only turns its boxes into
//! [`Mark`]s and puts the answer into its output.

use codeskimr_domain::{Layer, LayerLevel, NodePlacement, NodeSize};
use serde::Serialize;

use crate::consts::{BAND_PAD_DIVISOR, LANE_MARGIN_SIDES, LANE_TOP_PADS};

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
    /// Whether the layer is in the side lane: its stripe is the column beside the rows, so `x`
    /// and `width` say where it is.
    pub lane: bool,
    /// Left edge of the stripe of the side lane; 0 for a row.
    pub x: u32,
    /// Width of a stripe: of the side lane its own, of a row the part of the picture left of the
    /// lane; 0 for a row that spans the whole picture.
    pub width: u32,
}

/// A box of the map as far as the stripes care: the layer it belongs to and its place.
#[derive(Debug, Clone, Copy)]
pub struct Mark<'a> {
    /// The layer of the box, `None` for a box that belongs to no layer.
    pub layer: Option<&'a str>,
    /// Row of the box.
    pub rank: u32,
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl<'a> Mark<'a> {
    /// A mark of the box of `layer` in row `rank` at `corner` with the size `size`.
    #[must_use]
    pub fn new(layer: Option<&'a str>, rank: u32, corner: (u32, u32), size: (u32, u32)) -> Self {
        Self {
            layer,
            rank,
            x: corner.0,
            y: corner.1,
            width: size.0,
            height: size.1,
        }
    }
}

fn is_side(layer: &Layer) -> bool {
    layer.level == Some(LayerLevel::Side)
}

/// Where the side lane starts and how far the picture reaches down: the rows end at the lane and
/// the lane runs along all rows. `None` without a side lane.
fn lane_edge(layers: &[Layer], marks: &[Mark<'_>], pad: u32) -> Option<(u32, u32)> {
    let side = |mark: &&Mark<'_>| {
        layers
            .iter()
            .any(|layer| is_side(layer) && mark.layer == Some(layer.name.as_str()))
    };
    let left = marks.iter().filter(side).map(|mark| mark.x).min()?;
    let bottom = marks.iter().map(|mark| mark.y + mark.height).max()?;
    Some((left.saturating_sub(pad), bottom + pad))
}

/// The stripe of one layer: around all boxes of the row of its own boxes.
fn band_of(
    layer: &Layer,
    marks: &[Mark<'_>],
    pad: u32,
    edge: Option<(u32, u32)>,
) -> Option<BandOut> {
    let rank = (marks.iter())
        .filter(|mark| mark.layer == Some(layer.name.as_str()))
        .map(|mark| mark.rank)
        .min()?;
    let same = || {
        marks
            .iter()
            .filter(move |mark| mark.rank == rank && mark.layer.is_some())
    };
    let lane = is_side(layer);
    let (top, bottom) = match edge {
        Some((_, all)) if lane => (0, all),
        _ => (
            same().map(|mark| mark.y).min()?.saturating_sub(pad),
            same().map(|mark| mark.y + mark.height).max()? + pad,
        ),
    };
    let left = same().map(|mark| mark.x).min()?.saturating_sub(pad);
    let right = same().map(|mark| mark.x + mark.width).max()? + pad;
    let (x, width) = if lane {
        (left, right - left)
    } else {
        (0, edge.map_or(0, |(start, _)| start))
    };
    Some(BandOut {
        name: layer.name.as_str().to_owned(),
        rank,
        y: top,
        height: bottom - top,
        lane,
        x,
        width,
    })
}

/// The stripes behind the rows: one per layer that owns a box, as high as the boxes of its row
/// plus half of `rank_gap` above and below. Layers in one row get the same stripe; the layers of the side lane
/// get the column of their boxes.
#[must_use]
pub fn bands<'a>(
    layers: &[Layer],
    marks: impl IntoIterator<Item = Mark<'a>>,
    rank_gap: u32,
) -> Vec<BandOut> {
    let pad = rank_gap / BAND_PAD_DIVISOR;
    let marks: Vec<Mark<'a>> = marks.into_iter().collect();
    let marks = marks.as_slice();
    let edge = lane_edge(layers, marks, pad);
    (layers.iter())
        .filter_map(|layer| band_of(layer, marks, pad, edge))
        .collect()
}

/// How the boxes of the side lane look and where they stand in the layout.
#[derive(Debug, Clone, Copy)]
pub struct LaneBox {
    /// Width and height of a box.
    pub size: NodeSize,
    /// Gap between two boxes.
    pub gap: u32,
    /// The row the boxes get: the one after the last row.
    pub rank: u32,
    /// The gap between two rows of the picture, which sets the padding of the lane.
    pub rank_gap: u32,
}

/// The boxes of the side lane with their places, and the size of the picture with the lane.
pub type Lane = (Vec<(String, NodePlacement)>, (u32, u32));

/// The column of the side lane beside a picture of `extent` (width, height): the layers of the lane
/// one below the other in the order of the list, and the size of the picture with the lane.
/// `None` without a side layer.
#[must_use]
pub fn lane(layers: &[Layer], extent: (u32, u32), look: LaneBox) -> Option<Lane> {
    let pad = look.rank_gap / BAND_PAD_DIVISOR;
    let step = look.size.height + look.gap;
    let side = layers.iter().filter(|layer| is_side(layer));
    let places: Vec<_> = (side.zip(0..))
        .map(|(layer, order)| {
            let place = NodePlacement {
                x: extent.0 + pad,
                y: pad * LANE_TOP_PADS + order * step,
                rank: look.rank,
                order,
            };
            (layer.name.as_str().to_owned(), place)
        })
        .collect();
    let last = places.last().map(|(_, place)| place.y + step)?;
    let width = extent.0 + pad + look.size.width + pad * LANE_MARGIN_SIDES;
    Some((places, (width, extent.1.max(last + pad))))
}
