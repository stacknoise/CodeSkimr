//! The expected `switch` that the samples of Rust and Python share (ADR 0158). Needs
//! `common/flow.rs` as the module `support` of the test that includes it.

use codeskimr_domain::{FlowCase, FlowItem};

use crate::support::{at, step};

/// A `switch` on row 2 with three cases (a step and a continue, a break, a return on row
/// `return_row`), the last one the default case, as the samples of Rust and Python read.
pub fn default_switch(return_row: u32, last_row: u32) -> FlowItem {
    FlowItem::Switch {
        head: at(2, 2),
        span: at(2, last_row),
        cases: vec![
            FlowCase {
                items: vec![step(4), FlowItem::Continue],
            },
            FlowCase {
                items: vec![FlowItem::Break],
            },
            FlowCase {
                items: vec![FlowItem::Return(at(return_row, return_row))],
            },
        ],
        has_default: true,
    }
}
