//! The flow graph of a callable (ADR 0158).

use codeskimr_domain::{
    FlowCase, FlowEdgeKind, FlowGraph, FlowItem, FlowKind, FlowNodeId, LineRange,
};

fn lines(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last)
}

fn kinds(graph: &FlowGraph) -> Vec<FlowKind> {
    graph.nodes.iter().map(|node| node.kind).collect()
}

fn edge(graph: &FlowGraph, from: usize, to: usize) -> Option<FlowEdgeKind> {
    graph
        .edges
        .iter()
        .find(|e| e.from == FlowNodeId(from) && e.to == FlowNodeId(to))
        .map(|e| e.kind)
}

#[test]
fn an_empty_callable_goes_from_start_to_end() {
    let graph = FlowGraph::build(&[]);
    assert_eq!(kinds(&graph), [FlowKind::Start, FlowKind::End]);
    assert_eq!(edge(&graph, 0, 1), Some(FlowEdgeKind::Next));
}

#[test]
fn steps_that_follow_each_other_are_one_node() {
    let graph = FlowGraph::build(&[
        FlowItem::Step(lines(1, 1)),
        FlowItem::Step(lines(2, 3)),
        FlowItem::Return(lines(4, 4)),
    ]);
    assert_eq!(
        kinds(&graph),
        [
            FlowKind::Start,
            FlowKind::Step,
            FlowKind::Return,
            FlowKind::End
        ]
    );
    assert_eq!(graph.nodes[1].lines, Some(lines(1, 3)));
}

#[test]
fn a_branch_without_else_has_a_way_around() {
    let graph = FlowGraph::build(&[
        FlowItem::Branch {
            condition: lines(1, 1),
            then: vec![FlowItem::Step(lines(2, 2))],
            otherwise: Vec::new(),
        },
        FlowItem::Return(lines(3, 3)),
    ]);
    // 0 start, 1 decision, 2 step, 3 return, 4 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Yes));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::No));
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Next));
}

#[test]
fn a_loop_runs_back_to_its_head_and_leaves_with_no() {
    let graph = FlowGraph::build(&[
        FlowItem::Loop {
            head: lines(1, 1),
            body: vec![FlowItem::Step(lines(2, 2))],
        },
        FlowItem::Step(lines(3, 3)),
    ]);
    // 0 start, 1 loop, 2 step, 3 step, 4 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Yes));
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::No));
}

#[test]
fn break_leaves_the_loop_and_continue_goes_back() {
    let graph = FlowGraph::build(&[
        FlowItem::Loop {
            head: lines(1, 1),
            body: vec![
                FlowItem::Branch {
                    condition: lines(2, 2),
                    then: vec![FlowItem::Break],
                    otherwise: vec![FlowItem::Continue],
                },
                FlowItem::Step(lines(5, 5)),
            ],
        },
        FlowItem::Step(lines(7, 7)),
    ]);
    // 0 start, 1 loop, 2 decision, 3 step 5 (unreachable, none), 3 step 7, 4 end
    assert_eq!(graph.nodes.len(), 5);
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Yes));
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::No));
}

#[test]
fn code_after_a_return_is_left_out() {
    let graph = FlowGraph::build(&[FlowItem::Return(lines(1, 1)), FlowItem::Step(lines(2, 2))]);
    assert_eq!(
        kinds(&graph),
        [FlowKind::Start, FlowKind::Return, FlowKind::End]
    );
}

#[test]
fn a_switch_without_default_may_match_no_case() {
    let graph = FlowGraph::build(&[FlowItem::Switch {
        head: lines(1, 1),
        cases: vec![
            FlowCase {
                items: vec![FlowItem::Step(lines(2, 2)), FlowItem::Break],
            },
            FlowCase {
                items: vec![FlowItem::Return(lines(4, 4))],
            },
        ],
        has_default: false,
    }]);
    // 0 start, 1 decision, 2 step, 3 return, 4 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Case));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::Case));
    assert_eq!(edge(&graph, 1, 4), Some(FlowEdgeKind::No));
    assert_eq!(edge(&graph, 2, 4), Some(FlowEdgeKind::Next));
}

#[test]
fn a_try_leads_to_its_handler_and_both_run_into_finally() {
    let graph = FlowGraph::build(&[FlowItem::Try {
        body: vec![FlowItem::Step(lines(2, 2))],
        handlers: vec![vec![FlowItem::Step(lines(4, 4))]],
        finally: vec![FlowItem::Step(lines(6, 6))],
    }]);
    // 0 start, 1 guard, 2 body, 3 handler, 4 finally, 5 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Next));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::Handler));
    assert_eq!(edge(&graph, 2, 4), Some(FlowEdgeKind::Next));
    assert_eq!(edge(&graph, 3, 4), Some(FlowEdgeKind::Next));
}

#[test]
fn continue_and_break_in_a_switch_inside_a_loop_go_to_the_loop_and_the_switch_end() {
    let graph = FlowGraph::build(&[FlowItem::Loop {
        head: lines(1, 1),
        body: vec![
            FlowItem::Switch {
                head: lines(2, 2),
                cases: vec![
                    FlowCase {
                        items: vec![FlowItem::Continue],
                    },
                    FlowCase {
                        items: vec![FlowItem::Break],
                    },
                ],
                has_default: true,
            },
            FlowItem::Step(lines(5, 5)),
        ],
    }]);
    // 0 start, 1 loop, 2 decision, 3 step after the switch, 4 end
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back), "continue");
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Case), "break");
    assert_eq!(edge(&graph, 3, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 1, 4), Some(FlowEdgeKind::No));
}

#[test]
fn a_back_edge_replaces_the_label_of_the_way_it_left_by() {
    let graph = FlowGraph::build(&[FlowItem::Loop {
        head: lines(1, 1),
        body: vec![FlowItem::Branch {
            condition: lines(2, 2),
            then: vec![FlowItem::Continue],
            otherwise: vec![FlowItem::Break],
        }],
    }]);
    // 0 start, 1 loop, 2 decision, 3 end
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::No));
}

#[test]
fn break_and_continue_outside_of_a_loop_end_the_way_without_an_edge() {
    let graph = FlowGraph::build(&[FlowItem::Break, FlowItem::Step(lines(2, 2))]);
    assert_eq!(kinds(&graph), [FlowKind::Start, FlowKind::End]);
    assert_eq!(graph.edges, Vec::new());
    let graph = FlowGraph::build(&[FlowItem::Continue]);
    assert_eq!(graph.edges, Vec::new());
}
