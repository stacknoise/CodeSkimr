//! The layers of the dependency map as a layout.

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        Layer, LayerEdge, LayerLevel, LayerName, LayoutParams, NodeSize, ProbableEdge,
        QualifiedName, layer_map,
    };

    const SIZE: NodeSize = NodeSize {
        width: 100,
        height: 40,
    };
    const PARAMS: LayoutParams = LayoutParams {
        rank_gap: 30,
        node_gap: 20,
        sweeps: 4,
        placement_passes: 2,
    };

    fn name(text: &str) -> LayerName {
        LayerName::new(text).unwrap()
    }

    fn layer(text: &str) -> Layer {
        Layer {
            may_use: None,
            name: name(text),
            namespaces: vec![QualifiedName::new(text).unwrap()],
            level: None,
        }
    }

    fn edge(from: &str, to: &str) -> LayerEdge {
        LayerEdge {
            from: name(from),
            to: name(to),
            count: 1,
            violates_layering: false,
            in_cycle: false,
        }
    }

    #[test]
    fn declared_layers_sit_in_their_declared_order_from_top_to_bottom() {
        let layers = [layer("ui"), layer("app"), layer("domain")];
        let map = layer_map(&layers, &[edge("domain", "ui")], &[], SIZE, &PARAMS).unwrap();
        let rows: Vec<u32> = map.layout.placements.iter().map(|p| p.rank).collect();
        assert_eq!(rows, [0, 1, 2]);
        let tops: Vec<u32> = map.layout.placements.iter().map(|p| p.y).collect();
        assert!(tops[0] < tops[1] && tops[1] < tops[2]);
    }

    #[test]
    fn a_layer_without_edges_still_gets_a_box() {
        let layers = [layer("ui"), layer("app")];
        let map = layer_map(&layers, &[], &[], SIZE, &PARAMS).unwrap();
        assert_eq!(map.names.len(), 2);
        assert_eq!(map.layout.placements.len(), 2);
    }

    #[test]
    fn a_layer_only_the_edges_name_is_added_after_the_declared_ones() {
        let layers = [layer("ui")];
        let map = layer_map(&layers, &[edge("ui", "gone")], &[], SIZE, &PARAMS).unwrap();
        let names: Vec<&str> = map.names.iter().map(LayerName::as_str).collect();
        assert_eq!(names, ["ui", "gone"]);
        assert!(map.layout.placements[1].rank > map.layout.placements[0].rank);
    }

    #[test]
    fn a_name_that_is_declared_twice_is_one_box() {
        let layers = [layer("ui"), layer("ui")];
        let map = layer_map(&layers, &[], &[], SIZE, &PARAMS).unwrap();
        assert_eq!(map.names.len(), 1);
    }

    #[test]
    fn no_layers_and_no_edges_give_an_empty_picture() {
        let map = layer_map(&[], &[], &[], SIZE, &PARAMS).unwrap();
        assert_eq!(map.names.len(), 0);
        assert_eq!(map.layout.width, 0);
    }

    #[test]
    fn the_same_input_gives_the_same_picture() {
        let layers = [layer("ui"), layer("app"), layer("domain")];
        let edges = [
            edge("ui", "app"),
            edge("app", "domain"),
            edge("ui", "domain"),
        ];
        let first = layer_map(&layers, &edges, &[], SIZE, &PARAMS).unwrap();
        assert_eq!(
            first,
            layer_map(&layers, &edges, &[], SIZE, &PARAMS).unwrap()
        );
    }

    #[test]
    fn a_probable_dependency_keeps_the_declared_rows_and_ignores_unknown_layers() {
        let layers = [layer("a"), layer("b"), layer("c")];
        let probable = |from: &str, to: &str| ProbableEdge {
            from: name(from),
            to: name(to),
            places: 1,
        };
        let hints = [probable("a", "c"), probable("a", "gone")];
        let map = layer_map(&layers, &[edge("b", "c")], &hints, SIZE, &PARAMS).unwrap();
        let rows: Vec<u32> = map.layout.placements.iter().map(|p| p.rank).collect();
        assert_eq!(rows, [0, 1, 2]);
        assert_eq!(map.names.len(), 3);
    }

    fn at_level(text: &str, level: LayerLevel) -> Layer {
        Layer {
            level: Some(level),
            ..layer(text)
        }
    }

    /// The rows of the boxes of `layers` without edges.
    fn rows_of(layers: &[Layer]) -> Vec<u32> {
        let map = layer_map(layers, &[], &[], SIZE, &PARAMS).unwrap();
        map.layout.placements.iter().map(|p| p.rank).collect()
    }

    #[test]
    fn layers_with_the_same_level_share_one_row() {
        let layers = [
            layer("ui"),
            at_level("adapters", LayerLevel::Row(2)),
            at_level("i18n", LayerLevel::Row(2)),
            layer("domain"),
        ];
        assert_eq!(rows_of(&layers), [0, 1, 1, 2]);
        let map = layer_map(&layers, &[], &[], SIZE, &PARAMS).unwrap();
        let place = &map.layout.placements;
        assert_ne!(place[1].x, place[2].x);
        assert_eq!(place[1].y, place[2].y);
    }

    #[test]
    fn a_layer_without_level_stands_in_the_row_of_its_position() {
        let layers = [
            layer("ui"),
            at_level("late", LayerLevel::Row(3)),
            layer("domain"),
        ];
        assert_eq!(rows_of(&layers), [0, 1, 1]);
    }

    #[test]
    fn the_side_lane_is_left_out_of_the_layout_and_listed() {
        let layers = [
            layer("ui"),
            at_level("web", LayerLevel::Side),
            layer("domain"),
        ];
        let map = layer_map(&layers, &[edge("web", "domain")], &[], SIZE, &PARAMS).unwrap();
        let names: Vec<&str> = map.names.iter().map(LayerName::as_str).collect();
        assert_eq!(names, ["ui", "domain"]);
        let side: Vec<&str> = map.side.iter().map(LayerName::as_str).collect();
        assert_eq!(side, ["web"]);
        assert_eq!(map.layout.placements.len(), 2);
    }
}
