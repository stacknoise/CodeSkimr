//! Helpers shared by the golden tests of the `flow.scm` files (ADR 0158).

use std::path::Path;

use codeskimr_application::ports::FlowReader;
use codeskimr_domain::{FlowItem, LineRange, RelativePath};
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
