//! Choosing folders as sub projects (ADR 0256): the rule that a chosen folder blocks every folder
//! above it and every folder below it. The tree of the dialog and the core use this one rule, so
//! sub paths never overlap, also when a sub project is added later.

use codeskimr_domain::RelativePath;

/// How a folder stands to a folder that is taken already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    /// It is the taken folder itself.
    Same,
    /// It lies below the taken folder.
    Inside,
    /// It holds the taken folder.
    Contains,
}

/// Why a folder cannot be chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    /// How the folder stands to the taken one.
    pub reason: BlockReason,
    /// The taken folder that blocks it.
    pub by: RelativePath,
}

/// The first taken folder that blocks `path`, `None` if the folder is free. The root of the
/// source (an empty path) is no folder that can be taken and is never blocked here; callers keep
/// it out of the list of choices.
#[must_use]
pub fn blocked_by(path: &RelativePath, taken: &[RelativePath]) -> Option<Blocked> {
    let folded = fold(path);
    taken.iter().find_map(|other| {
        let other_folded = fold(other);
        let reason = if folded == other_folded {
            BlockReason::Same
        } else if folded.is_below(&other_folded) {
            BlockReason::Inside
        } else if other_folded.is_below(&folded) {
            BlockReason::Contains
        } else {
            return None;
        };
        Some(Blocked {
            reason,
            by: other.clone(),
        })
    })
}

/// The path without regard to letter case: Windows and macOS see folders that differ only in case
/// as one, so the rule does too.
fn fold(path: &RelativePath) -> RelativePath {
    RelativePath::new(path.as_str().to_lowercase()).unwrap_or_else(|_| path.clone())
}

/// The first pair of `paths` that overlap (equal, or one below the other); `None` if they are
/// disjoint. This is the check that the core repeats for a group of sub paths.
#[must_use]
pub fn first_overlap(paths: &[RelativePath]) -> Option<(&RelativePath, &RelativePath)> {
    paths.iter().enumerate().find_map(|(index, path)| {
        paths
            .iter()
            .skip(index + 1)
            .find(|other| blocked_by(path, std::slice::from_ref(other)).is_some())
            .map(|other| (path, other))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelativePath {
        RelativePath::new(text).unwrap()
    }

    #[test]
    fn a_taken_folder_blocks_itself_its_children_and_its_parents() {
        let taken = [path("src/backend")];
        let reason = |text: &str| blocked_by(&path(text), &taken).map(|blocked| blocked.reason);
        assert_eq!(reason("src/backend"), Some(BlockReason::Same));
        assert_eq!(reason("src/backend/api"), Some(BlockReason::Inside));
        assert_eq!(reason("src"), Some(BlockReason::Contains));
        assert_eq!(reason("src/web"), None);
        assert_eq!(reason("docs"), None);
    }

    #[test]
    fn folders_that_differ_only_in_case_block_each_other() {
        let taken = [path("Src/Web")];
        assert!(blocked_by(&path("src/web/api"), &taken).is_some());
        assert!(blocked_by(&path("SRC"), &taken).is_some());
    }

    #[test]
    fn a_name_that_only_starts_the_same_does_not_block() {
        let taken = [path("src/back")];
        assert!(blocked_by(&path("src/backend"), &taken).is_none());
        assert!(blocked_by(&path("src/ba"), &taken).is_none());
    }

    #[test]
    fn the_blocking_folder_is_named() {
        let taken = [path("web"), path("src/backend")];
        let blocked = blocked_by(&path("src/backend/api"), &taken).unwrap();
        assert_eq!(blocked.by, path("src/backend"));
    }

    #[test]
    fn disjoint_paths_have_no_overlap() {
        assert!(first_overlap(&[path("src/backend"), path("src/web"), path("tools")]).is_none());
        assert!(first_overlap(&[]).is_none());
    }

    #[test]
    fn an_overlap_is_found_whichever_folder_comes_first() {
        let first = [path("src"), path("src/web")];
        assert_eq!(first_overlap(&first), Some((&first[0], &first[1])));
        let last = [path("tools"), path("src/web"), path("src")];
        assert_eq!(first_overlap(&last), Some((&last[1], &last[2])));
        let twice = [path("web"), path("web")];
        assert!(first_overlap(&twice).is_some());
    }
}
