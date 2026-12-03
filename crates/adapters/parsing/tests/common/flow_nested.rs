//! What a function with a nested closure reads as (ADR 0158). Needs `common/flow.rs` as the module
//! `support` of the test that includes it.

use codeskimr_domain::FlowItem;

use crate::support::{at, read_as};

/// The outer body of a sample whose second line starts a three-line closure that is followed by a
/// `return`: the closure is one step, and the `return` ends the function.
fn outer_items(first: u32) -> Vec<FlowItem> {
    vec![
        FlowItem::Step(at(first + 1, first + 3)),
        FlowItem::Return(at(first + 4, first + 4)),
    ]
}

/// The body of that closure, read on its own.
fn closure_items(first: u32) -> Vec<FlowItem> {
    vec![FlowItem::Return(at(first + 2, first + 2))]
}

/// Checks that `text` (a function whose second line starts a three-line closure that is followed
/// by a `return`) reads as one step plus the `return`, and that the closure reads on its own.
pub fn check_nested(file: &str, text: &str) {
    assert_eq!(read_as(file, text, 0, 5), Some(outer_items(0)));
    assert_eq!(read_as(file, text, 1, 3), Some(closure_items(0)));
}
