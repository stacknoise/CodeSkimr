//! Where a sub project lies below its main project (ADR 0256).

use crate::file::RelativePath;
use crate::project::ProjectId;

/// Where a sub project lies below its main project (ADR 0256). Only one level exists: the main
/// project has no placement itself, and a sub project is never the parent of another. A Git sub
/// project that was kept when its main project was removed still lies in its folder of the clone,
/// and has no main project then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The main project that holds the sub project together with the others; `None` for a Git sub
    /// project that stands alone.
    pub parent: Option<ProjectId>,
    /// The folder of the sub project below the source of the main project, in the form of every
    /// project path: forward slashes, no `./` in front, no separator at the end.
    pub path: RelativePath,
}
