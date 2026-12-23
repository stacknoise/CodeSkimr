//! Layered graph layout: ranks, crossings, spacing and robustness.

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        Layout, LayoutEdge, LayoutGraph, LayoutNode, LayoutParams, ModelError, NodeIndex, NodeSize,
    };

    const PARAMS: LayoutParams = LayoutParams {
        rank_gap: 40,
        node_gap: 20,
        sweeps: 8,
        placement_passes: 4,
    };

    fn node(rank: Option<u32>) -> LayoutNode {
        LayoutNode {
            size: NodeSize {
                width: 100,
                height: 30,
            },
            rank,
        }
    }

    fn edge(from: usize, to: usize) -> LayoutEdge {
        LayoutEdge {
            from: NodeIndex::new(from),
            to: NodeIndex::new(to),
        }
    }

    fn graph(count: usize, edges: &[(usize, usize)]) -> LayoutGraph {
        let nodes = (0..count).map(|_| node(None)).collect();
        LayoutGraph::new(nodes, edges.iter().map(|&(a, b)| edge(a, b)).collect()).unwrap()
    }

    fn no_overlap(layout: &Layout) {
        assert_no_overlap(
            layout,
            &vec![
                NodeSize {
                    width: 100,
                    height: 30
                };
                layout.placements.len()
            ],
        );
    }

    fn assert_no_overlap(layout: &Layout, sizes: &[NodeSize]) {
        let boxes: Vec<_> = layout.placements.iter().zip(sizes).collect();
        for (i, (a, sa)) in boxes.iter().enumerate() {
            for (b, sb) in &boxes[i + 1..] {
                let apart_x = a.x + sa.width <= b.x || b.x + sb.width <= a.x;
                let apart_y = a.y + sa.height <= b.y || b.y + sb.height <= a.y;
                assert!(apart_x || apart_y, "boxes overlap: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn empty_graph_gives_empty_layout() {
        let layout = graph(0, &[]).layout(&PARAMS);
        assert_eq!(layout.placements.len(), 0);
        assert_eq!((layout.width, layout.height), (0, 0));
    }

    #[test]
    fn edge_to_unknown_node_is_rejected() {
        let result = LayoutGraph::new(vec![node(None)], vec![edge(0, 1)]);
        assert_eq!(result.unwrap_err(), ModelError::UnknownNode);
    }

    #[test]
    fn chain_goes_down_one_row_per_step() {
        let layout = graph(3, &[(0, 1), (1, 2)]).layout(&PARAMS);
        let ranks: Vec<u32> = layout.placements.iter().map(|p| p.rank).collect();
        assert_eq!(ranks, [0, 1, 2]);
        assert_eq!(layout.placements[1].y, 30 + 40);
        assert_eq!(layout.height, 3 * 30 + 2 * 40);
    }

    #[test]
    fn cycle_and_self_loop_still_get_distinct_rows() {
        let layout = graph(3, &[(0, 1), (1, 2), (2, 0), (1, 1)]).layout(&PARAMS);
        let mut ranks: Vec<u32> = layout.placements.iter().map(|p| p.rank).collect();
        ranks.sort_unstable();
        assert_eq!(ranks, [0, 1, 2]);
    }

    #[test]
    fn fixed_ranks_are_kept_even_against_the_edge_direction() {
        let nodes = vec![node(Some(2)), node(Some(0))];
        let layout = LayoutGraph::new(nodes, vec![edge(0, 1)])
            .unwrap()
            .layout(&PARAMS);
        assert_eq!(layout.placements[0].rank, 1);
        assert_eq!(layout.placements[1].rank, 0);
    }

    #[test]
    fn huge_fixed_rank_costs_no_memory_and_closes_the_gap() {
        let nodes = vec![node(Some(u32::MAX)), node(Some(0)), node(None)];
        let layout = LayoutGraph::new(nodes, vec![edge(1, 0), edge(2, 0)])
            .unwrap()
            .layout(&PARAMS);
        let ranks: Vec<u32> = layout.placements.iter().map(|p| p.rank).collect();
        assert_eq!(ranks, [1, 0, 0]);
    }

    #[test]
    fn fixed_ranks_with_a_gap_are_closed_up_in_order() {
        let nodes = vec![node(Some(0)), node(Some(3)), node(None)];
        let layout = LayoutGraph::new(nodes, vec![edge(0, 1), edge(1, 2)])
            .unwrap()
            .layout(&PARAMS);
        let ranks: Vec<u32> = layout.placements.iter().map(|p| p.rank).collect();
        assert_eq!(ranks, [0, 1, 2]);
    }

    #[test]
    fn boxes_of_different_sizes_do_not_overlap() {
        let sizes: Vec<NodeSize> = (0..30)
            .map(|i| NodeSize {
                width: 20 + 17 * (i % 7),
                height: 10 + 9 * (i % 5),
            })
            .collect();
        let nodes = sizes
            .iter()
            .map(|&size| LayoutNode { size, rank: None })
            .collect();
        let edges = (0..29)
            .map(|i| edge(i, (i * 7 + 3) % 30))
            .chain((0..20).map(|i| edge(i, i + 5)))
            .collect();
        let layout = LayoutGraph::new(nodes, edges).unwrap().layout(&PARAMS);
        assert_no_overlap(&layout, &sizes);
    }

    #[test]
    fn crossing_edges_are_untangled() {
        // 0 and 1 on top, 2 and 3 below; the input order would cross 0->3 with 1->2.
        let layout = graph(4, &[(0, 3), (1, 2)]).layout(&PARAMS);
        let order = |i: usize| layout.placements[i].order;
        assert_eq!(order(0) < order(1), order(3) < order(2));
    }

    #[test]
    fn long_edge_does_not_push_nodes_apart_or_overlap() {
        let layout = graph(4, &[(0, 1), (1, 2), (2, 3), (0, 3)]).layout(&PARAMS);
        no_overlap(&layout);
        assert_eq!(layout.placements[3].rank, 3);
    }

    #[test]
    fn same_input_gives_same_output() {
        let g = graph(6, &[(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5), (5, 0)]);
        assert_eq!(g.layout(&PARAMS), g.layout(&PARAMS));
    }

    #[test]
    fn random_graphs_never_overlap_and_stay_in_the_picture() {
        let mut seed: u64 = 7;
        let mut next = |limit: usize| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(seed >> 33).unwrap() % limit
        };
        for count in [1, 2, 5, 40, 120] {
            let edges: Vec<(usize, usize)> =
                (0..count * 3).map(|_| (next(count), next(count))).collect();
            let layout = graph(count, &edges).layout(&PARAMS);
            no_overlap(&layout);
            for p in &layout.placements {
                assert!(p.x + 100 <= layout.width && p.y + 30 <= layout.height);
            }
        }
    }

    #[test]
    fn nodes_without_edges_stay_next_to_their_row_neighbours() {
        // Row 0 holds four lonely nodes and one that a chain of single nodes pulls to the right.
        let mut nodes: Vec<LayoutNode> = (0..4).map(|_| node(Some(0))).collect();
        nodes.push(node(Some(0)));
        nodes.extend((1..4).map(|row| node(Some(row))));
        let edges = vec![edge(4, 5), edge(5, 6), edge(6, 7)];
        let layout = LayoutGraph::new(nodes, edges).unwrap().layout(&PARAMS);
        let mut row: Vec<(u32, u32)> = layout.placements[..5]
            .iter()
            .map(|p| (p.x, p.order))
            .collect();
        row.sort_by_key(|&(_, order)| order);
        for pair in row.windows(2) {
            assert!(pair[1].0 - pair[0].0 <= 100 + 20, "gap in row: {row:?}");
        }
    }

    #[test]
    fn many_edges_in_both_directions_do_not_make_the_rows_drift_sideways() {
        // Nine layers, one box each: every layer uses all below it, and some edges go back up.
        let nodes: Vec<LayoutNode> = (0..9).map(|row| node(Some(row))).collect();
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for upper in 0..9 {
            for lower in upper + 1..9 {
                edges.push((upper, lower));
                if (upper + lower) % 3 == 0 {
                    edges.push((lower, upper));
                }
            }
        }
        let graph =
            LayoutGraph::new(nodes, edges.iter().map(|&(a, b)| edge(a, b)).collect()).unwrap();
        let layout = graph.layout(&PARAMS);
        let xs: Vec<u32> = layout.placements.iter().map(|p| p.x).collect();
        let (lowest, highest) = (xs.iter().min().unwrap(), xs.iter().max().unwrap());
        // Boxes are 100 wide: the whole picture stays within about four boxes, not a staircase.
        assert!(highest - lowest <= 3 * 100, "rows drift: {xs:?}");
    }

    #[test]
    fn several_boxes_per_row_keep_their_order_and_gap_without_drifting() {
        // Three rows of three boxes; every box uses the one at the same place and the next row's first.
        let nodes: Vec<LayoutNode> = (0..9).map(|at| node(Some(at as u32 / 3))).collect();
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for at in 0..6 {
            edges.push((at, at + 3));
            if at % 3 == 0 {
                edges.push((at + 3, at));
                edges.push((at, 6 + at % 3));
            }
        }
        let graph =
            LayoutGraph::new(nodes, edges.iter().map(|&(a, b)| edge(a, b)).collect()).unwrap();
        let layout = graph.layout(&PARAMS);
        no_overlap(&layout);
        for row in 0..3 {
            let mut boxes: Vec<_> = layout.placements.iter().filter(|p| p.rank == row).collect();
            boxes.sort_by_key(|p| p.order);
            assert!(
                boxes
                    .windows(2)
                    .all(|pair| pair[1].x >= pair[0].x + 100 + 20)
            );
        }
        assert!(
            layout.width <= 3 * (100 + 20) + 100,
            "too wide: {}",
            layout.width
        );
    }
}
