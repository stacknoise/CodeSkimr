//! Where a sub project lies below its main project (ADR 0256).

use crate::file::RelativePath;
use crate::project::ProjectId;

/// Where a sub project lies below its main project (ADR 0256). Only one level exists: the main
/// project has no placement itself, and a sub project is never the parent of another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The main project that holds the sub project together with the others.
    pub parent: ProjectId,
    /// The folder of the sub project below the source of the main project, in the form of every
    /// project path: forward slashes, no `./` in front, no separator at the end.
    pub path: RelativePath,
}

impl Placement {
    /// Whether two sub paths name the same folder or one lies inside the other. Sub paths of one
    /// main project never overlap: a chosen folder blocks every folder above and below it.
    #[must_use]
    pub fn overlaps(path: &RelativePath, other: &RelativePath) -> bool {
        // Windows and macOS see folders that differ only in case as one, so the rule does too.
        let fold = |text: &RelativePath| RelativePath::new(text.as_str().to_lowercase());
        match (fold(path), fold(other)) {
            (Ok(path), Ok(other)) => {
                path == other || path.is_below(&other) || other.is_below(&path)
            }
            _ => path == other,
        }
    }
}
