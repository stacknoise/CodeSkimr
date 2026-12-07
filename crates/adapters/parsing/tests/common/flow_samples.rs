//! Expected flows that several languages share, because their samples have the same line layout
//! (ADR 0158). Needs `common/flow.rs` as the module `support` of the test that includes it.

use codeskimr_domain::{FlowCase, FlowItem};

use crate::support::{at, read_as, step};

/// What the method `total` of the sample `TOTAL` (a loop, a branch and a return after a first
/// step) reads as, in every language whose sample has the same line layout.
pub fn total_items() -> Vec<FlowItem> {
    vec![
        step(2),
        FlowItem::Loop {
            head: at(3, 3),
            span: at(3, 4),
            body: vec![step(4)],
        },
        FlowItem::Branch {
            condition: at(5, 5),
            span: at(5, 8),
            then: vec![step(7)],
            otherwise: Vec::new(),
        },
        FlowItem::Return(at(9, 9)),
    ]
}

/// What the sample `RUN` (a loop around a switch with a default, a try with a handler and a
/// finally, and a throw) reads as, in every language whose sample has the same line layout.
fn run_items() -> Vec<FlowItem> {
    let switch = FlowItem::Switch {
        head: at(3, 3),
        span: at(3, 11),
        cases: vec![
            FlowCase {
                items: vec![step(5), FlowItem::Continue],
            },
            FlowCase {
                items: vec![FlowItem::Break],
            },
            FlowCase {
                items: vec![FlowItem::Return(at(10, 10))],
            },
        ],
        has_default: true,
    };
    vec![
        FlowItem::Loop {
            head: at(2, 2),
            span: at(2, 12),
            body: vec![switch],
        },
        FlowItem::Try {
            span: at(13, 13),
            body: vec![step(13)],
            handlers: vec![vec![step(13)]],
            finally: vec![step(13)],
        },
        FlowItem::Throw(at(14, 14)),
    ]
}

/// Checks that the samples `total` and `run` of one language read as the shared expected flows.
pub fn check_samples(file: &str, total: &str, run: &str) {
    assert_eq!(read_as(file, total, 1, 10), Some(total_items()));
    assert_eq!(read_as(file, run, 1, 15), Some(run_items()));
}
