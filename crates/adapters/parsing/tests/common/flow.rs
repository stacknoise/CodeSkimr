//! Helpers shared by the golden tests of the `flow.scm` files (ADR 0158).

use std::path::Path;

use codeskimr_application::ports::FlowReader;
use codeskimr_domain::{FlowCase, FlowItem, LineRange, RelativePath};
use codeskimr_parsing::TreeSitterFlowReader;

/// Reads the callable of `file` whose body lies inside `first..=last` (rows, counted from 0).
pub fn read_as(file: &str, text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
    let path = RelativePath::new(file).expect("path");
    TreeSitterFlowReader::new(&root).read(&path, text, first..=last)
}

/// The lines `first` to `last`.
pub fn at(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last)
}

/// A plain step on one line.
pub fn step(line: u32) -> FlowItem {
    FlowItem::Step(at(line, line))
}

/// What the method `total` of the sample `TOTAL` (a loop, a branch and a return after a first
/// step) reads as, in every language whose sample has the same line layout.
pub fn total_items() -> Vec<FlowItem> {
    vec![
        step(2),
        FlowItem::Loop {
            head: at(3, 3),
            body: vec![step(4)],
        },
        FlowItem::Branch {
            condition: at(5, 5),
            then: vec![step(7)],
            otherwise: Vec::new(),
        },
        FlowItem::Return(at(9, 9)),
    ]
}

/// What the sample `RUN` (a loop around a switch with a default, a try with a handler and a
/// finally, and a throw) reads as, in every language whose sample has the same line layout.
pub fn run_items() -> Vec<FlowItem> {
    let switch = FlowItem::Switch {
        head: at(3, 3),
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
            body: vec![switch],
        },
        FlowItem::Try {
            body: vec![step(13)],
            handlers: vec![vec![step(13)]],
            finally: vec![step(13)],
        },
        FlowItem::Throw(at(14, 14)),
    ]
}
