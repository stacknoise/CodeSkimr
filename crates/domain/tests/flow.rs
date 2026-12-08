//! The flow graph of a callable (ADR 0158).

use codeskimr_domain::{
    FlowCase, FlowEdgeKind, FlowGraph, FlowItem, FlowKind, FlowNodeId, LineRange,
};

fn lines(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last)
}

fn step(line: u32) -> FlowItem {
    FlowItem::Step(lines(line, line))
}

fn branch(line: u32, then: Vec<FlowItem>, otherwise: Vec<FlowItem>) -> FlowItem {
    FlowItem::Branch {
        condition: lines(line, line),
        span: lines(line, line + 9),
        then,
        otherwise,
    }
}

fn repeat(line: u32, body: Vec<FlowItem>) -> FlowItem {
    FlowItem::Loop {
        head: lines(line, line),
        span: lines(line, line + 9),
        body,
    }
}

fn switch(line: u32, cases: Vec<Vec<FlowItem>>, has_default: bool) -> FlowItem {
    FlowItem::Switch {
        head: lines(line, line),
        span: lines(line, line + 9),
        cases: cases.into_iter().map(|items| FlowCase { items }).collect(),
        has_default,
    }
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

fn assert_edges(graph: &FlowGraph, wanted: &[(usize, usize, FlowEdgeKind)]) {
    for &(from, to, kind) in wanted {
        assert_eq!(edge(graph, from, to), Some(kind), "edge {from} to {to}");
    }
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
        step(1),
        FlowItem::Step(lines(2, 3)),
        FlowItem::Return(lines(4, 4)),
    ]);
    let wanted = [
        FlowKind::Start,
        FlowKind::Step,
        FlowKind::Return,
        FlowKind::End,
    ];
    assert_eq!(kinds(&graph), wanted);
    assert_eq!(graph.nodes.get(1).and_then(|n| n.lines), Some(lines(1, 3)));
}

#[test]
fn a_branch_without_else_has_a_way_around() {
    let graph = FlowGraph::build(&[
        branch(1, vec![step(2)], Vec::new()),
        FlowItem::Return(lines(3, 3)),
    ]);
    // 0 start, 1 decision, 2 step, 3 return, 4 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Yes));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::No));
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Next));
}

#[test]
fn a_loop_runs_back_to_its_head_and_leaves_with_no() {
    let graph = FlowGraph::build(&[repeat(1, vec![step(2)]), step(3)]);
    // 0 start, 1 loop, 2 step, 3 step, 4 end
    assert_edges(
        &graph,
        &[
            (1, 2, FlowEdgeKind::Yes),
            (2, 1, FlowEdgeKind::Back),
            (1, 3, FlowEdgeKind::No),
        ],
    );
}

#[test]
fn break_leaves_the_loop_and_continue_goes_back() {
    let body = vec![
        branch(2, vec![FlowItem::Break], vec![FlowItem::Continue]),
        step(5),
    ];
    let graph = FlowGraph::build(&[repeat(1, body), step(7)]);
    // 0 start, 1 loop, 2 decision, 3 step 7 (the step 5 cannot run), 4 end
    assert_eq!(graph.nodes.len(), 5);
    assert_edges(
        &graph,
        &[
            (2, 3, FlowEdgeKind::Yes),
            (2, 1, FlowEdgeKind::Back),
            (1, 3, FlowEdgeKind::No),
        ],
    );
}

#[test]
fn code_after_a_return_is_left_out() {
    let graph = FlowGraph::build(&[FlowItem::Return(lines(1, 1)), step(2)]);
    let wanted = [FlowKind::Start, FlowKind::Return, FlowKind::End];
    assert_eq!(kinds(&graph), wanted);
}

#[test]
fn a_switch_without_default_may_match_no_case() {
    let cases = vec![
        vec![step(2), FlowItem::Break],
        vec![FlowItem::Return(lines(4, 4))],
    ];
    let graph = FlowGraph::build(&[switch(1, cases, false)]);
    // 0 start, 1 decision, 2 step, 3 return, 4 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Case));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::Case));
    assert_eq!(edge(&graph, 1, 4), Some(FlowEdgeKind::No));
    assert_eq!(edge(&graph, 2, 4), Some(FlowEdgeKind::Next));
}

fn try_lines_one_to_seven(finally: Vec<FlowItem>) -> FlowGraph {
    FlowGraph::build(&[FlowItem::Try {
        span: lines(1, 7),
        body: vec![step(2)],
        handlers: vec![vec![step(4)]],
        finally,
    }])
}

#[test]
fn a_try_leads_to_its_handler_and_both_run_into_finally() {
    let graph = try_lines_one_to_seven(vec![step(6)]);
    // 0 start, 1 guard, 2 body, 3 handler, 4 finally, 5 end
    assert_eq!(edge(&graph, 1, 2), Some(FlowEdgeKind::Next));
    assert_eq!(edge(&graph, 1, 3), Some(FlowEdgeKind::Handler));
    assert_eq!(edge(&graph, 2, 4), Some(FlowEdgeKind::Next));
    assert_eq!(edge(&graph, 3, 4), Some(FlowEdgeKind::Next));
}

#[test]
fn continue_and_break_in_a_switch_inside_a_loop_go_to_the_loop_and_the_switch_end() {
    let cases = vec![vec![FlowItem::Continue], vec![FlowItem::Break]];
    let body = vec![switch(2, cases, true), step(5)];
    let graph = FlowGraph::build(&[repeat(1, body)]);
    // 0 start, 1 loop, 2 decision, 3 step after the switch, 4 end
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back), "continue");
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Case), "break");
    assert_eq!(edge(&graph, 3, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 1, 4), Some(FlowEdgeKind::No));
}

#[test]
fn a_back_edge_replaces_the_label_of_the_way_it_left_by() {
    let body = vec![branch(2, vec![FlowItem::Continue], vec![FlowItem::Break])];
    let graph = FlowGraph::build(&[repeat(1, body)]);
    // 0 start, 1 loop, 2 decision, 3 end
    assert_eq!(edge(&graph, 2, 1), Some(FlowEdgeKind::Back));
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::No));
}

#[test]
fn break_and_continue_outside_of_a_loop_end_the_way_without_an_edge() {
    let graph = FlowGraph::build(&[FlowItem::Break, step(2)]);
    assert_eq!(kinds(&graph), [FlowKind::Start, FlowKind::End]);
    assert_eq!(graph.edges, Vec::new());
    let graph = FlowGraph::build(&[FlowItem::Continue]);
    assert_eq!(graph.edges, Vec::new());
}

#[test]
fn a_block_node_carries_the_whole_block_and_a_step_none() {
    let graph = FlowGraph::build(&[repeat(1, vec![step(2)]), step(12)]);
    // 0 start, 1 loop, 2 step in the body, 3 step after, 4 end
    assert_eq!(graph.nodes[1].lines, Some(lines(1, 1)));
    assert_eq!(graph.nodes[1].block, Some(lines(1, 10)));
    assert_eq!(graph.nodes[2].block, None);
    assert_eq!(graph.nodes[0].block, None);
}

#[test]
fn a_try_guard_carries_the_whole_statement() {
    let graph = try_lines_one_to_seven(Vec::new());
    assert_eq!(graph.nodes[1].block, Some(lines(1, 7)));
}

#[test]
fn a_scope_is_a_step_of_its_own_that_marks_its_block_and_does_not_merge_its_body() {
    let scope = FlowItem::Scope {
        head: lines(4, 4),
        span: lines(4, 9),
        body: vec![step(6), step(7)],
    };
    let graph = FlowGraph::build(&[step(2), step(3), scope, step(10)]);
    let nodes: Vec<_> = graph.nodes.iter().map(|n| (n.lines, n.block)).collect();
    assert_eq!(nodes[1], (Some(lines(2, 3)), None));
    assert_eq!(nodes[2], (Some(lines(4, 4)), Some(lines(4, 9))));
    assert_eq!(nodes[3], (Some(lines(6, 7)), None));
    assert_eq!(nodes[4], (Some(lines(10, 10)), None));
    assert_eq!(edge(&graph, 2, 3), Some(FlowEdgeKind::Next));
}

#[test]
fn an_alone_statement_is_not_merged_with_the_steps_around_it() {
    let graph = FlowGraph::build(&[step(1), FlowItem::Alone(lines(2, 2)), step(3), step(4)]);
    let nodes: Vec<_> = graph.nodes.iter().map(|n| n.lines).collect();
    assert_eq!(
        nodes[1..4],
        [Some(lines(1, 1)), Some(lines(2, 2)), Some(lines(3, 4))]
    );
}
