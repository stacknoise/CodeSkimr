//! Where the Git history of a base scan lies and which folder of its tree is the project.
//!
//! A Git project lies in its clone, and a sub project of it in the sub path of the placement. The
//! source of a sub project of a folder project is its own folder, which holds no `.git`: the history
//! is the one of the closest folder above that has one, and the project is the folder below it. The
//! sub path is used once, either from the placement (Git) or from the position in the repository
//! (folder), never both (issue #2512).

use std::fs;
use std::path::{Path, PathBuf};

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Placement, ProjectSource, RelativePath};

use crate::consts::{BASE_GIT_DIR, BASE_PATH_JOINER};

/// The folder that holds the history and the folder of the project in its tree.
pub(crate) struct BasePlace {
    /// The folder with the `.git`.
    pub clone: PathBuf,
    /// The folder of the project below it; `None` if the project is the whole tree.
    pub sub: Option<RelativePath>,
}

/// The place of the project with `source` and `folder`; `placement` is that of a sub project.
///
/// # Errors
/// `CMP-405` if the sub path of a sub project in a folder cannot be named.
pub(crate) fn base_place(
    source: &ProjectSource,
    folder: PathBuf,
    placement: Option<&Placement>,
) -> Result<BasePlace, CodedError> {
    match (source, placement) {
        (ProjectSource::Folder(_), Some(place)) => folder_place(folder, place),
        (_, placement) => Ok(BasePlace {
            clone: folder,
            sub: placement.map(|place| place.path.clone()),
        }),
    }
}

/// The closest folder at or above `folder` with a `.git` that is a folder (a link is no history),
/// and `folder` below it. The search ends at the folder of the main project, which lies as many
/// levels above as the placement has: a repository further up is none of this project's. Without
/// any, the folder stays as it is and the base scan fails there.
fn folder_place(folder: PathBuf, placement: &Placement) -> Result<BasePlace, CodedError> {
    let levels = placement.path.as_str().split(BASE_PATH_JOINER).count();
    let Some(root) = folder
        .ancestors()
        .take(levels + 1)
        .find(|dir| is_repository(dir))
    else {
        return Ok(BasePlace {
            clone: folder,
            sub: None,
        });
    };
    if root == folder {
        return Ok(BasePlace {
            clone: folder,
            sub: None,
        });
    }
    let sub = folder
        .strip_prefix(root)
        .ok()
        .and_then(|below| below.to_str())
        .map(|text| text.replace(std::path::MAIN_SEPARATOR, BASE_PATH_JOINER))
        .and_then(|text| RelativePath::new(text).ok())
        .ok_or_else(|| CodedError::new(ErrorCode::BaseWorkFailed))?;
    Ok(BasePlace {
        clone: root.to_path_buf(),
        sub: Some(sub),
    })
}

fn is_repository(dir: &Path) -> bool {
    fs::symlink_metadata(dir.join(BASE_GIT_DIR)).is_ok_and(|meta| meta.is_dir())
}

#[cfg(test)]
#[path = "base_place_tests.rs"]
mod tests;
