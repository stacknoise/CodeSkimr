//! Reading the flow of a callable from its code (adapter: `codeskimr_parsing`, ADR 0158).

use std::ops::RangeInclusive;

use codeskimr_domain::{FlowItem, RelativePath};

/// Reads the statements of a callable and tells what kind each one is.
pub trait FlowReader: Send + Sync {
    /// The statements of the body of the callable that lies inside `lines` (zero-based, inclusive)
    /// of `text`, the text of a whole file whose name is `path`. `None` if the language has no
    /// `flow.scm`, the pack is broken, the text cannot be parsed or no body lies inside the lines;
    /// the screen then says that this language is not covered, never an error.
    fn read(
        &self,
        path: &RelativePath,
        text: &str,
        lines: RangeInclusive<u32>,
    ) -> Option<Vec<FlowItem>>;
}
