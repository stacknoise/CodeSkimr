//! The folder of a project for the files of the instructions (ADR 0256, B2): the folder of a sub
//! project is looked at again at every use, so that a sub folder that was swapped for a link
//! after the project was added cannot lead out of the folder of its main project.

use std::fs;
use std::path::PathBuf;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectRepository};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, ProjectSource};
use codeskimr_source::sub_folder;

/// The folder of `id` as `own_folder` names it from its source, checked against the main project
/// if `id` is a sub project: the sub path below the folder of the main project must be a real
/// folder with no link on the way, and it must be the very folder of the sub project.
///
/// # Errors
/// `INS-104` if the folder is not allowed, otherwise the failure of the store.
///
/// A sub project gets the resolved folder, the one that was compared, not the path as it is
/// stored. That narrows the window between this check and the use (a link that appears on the
/// stored path afterwards is no longer followed), but does not close it: the folder itself could
/// still be replaced in between, and the readers check each file again.
pub(crate) fn instruction_folder(
    ports: (&dyn ProjectRepository, &dyn ProjectGroups),
    id: ProjectId,
    own_folder: fn(&ProjectSource) -> Result<PathBuf, CodedError>,
) -> Result<PathBuf, CodedError> {
    let (projects, groups) = ports;
    let own = own_folder(&projects.project(id)?.source)?;
    let Some(placement) = groups.placement(id)? else {
        return Ok(own);
    };
    let Some(main) = placement.parent else {
        return Ok(own);
    };
    let refused = || CodedError::new(ErrorCode::InstructionPathNotAllowed);
    let main_folder = own_folder(&projects.project(main)?.source)?;
    let expected = sub_folder(&main_folder, &placement.path).ok_or_else(refused)?;
    let real = fs::canonicalize(&own).map_err(|_| refused())?;
    if real == expected {
        Ok(real)
    } else {
        Err(refused())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::path::Path;
    use std::sync::Arc;

    use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
    use codeskimr_codes::Coded;
    use codeskimr_domain::{FolderPath, ProjectName, RelativePath};
    use codeskimr_storage::SqliteStore;

    use super::*;

    fn plain(source: &ProjectSource) -> Result<PathBuf, CodedError> {
        match source {
            ProjectSource::Folder(folder) => Ok(PathBuf::from(folder.as_str())),
            ProjectSource::Git { .. } => Err(CodedError::new(ErrorCode::InstructionPathNotAllowed)),
        }
    }

    fn folder(path: &Path) -> ProjectSource {
        ProjectSource::Folder(FolderPath::new(path.display().to_string()).unwrap())
    }

    /// A main project and one sub project, both folders that exist.
    fn group(root: &Path) -> (Arc<SqliteStore>, ProjectId, ProjectId) {
        std::fs::create_dir_all(root.join("services/pay")).unwrap();
        let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap());
        let sub = SubProjectRequest {
            name: ProjectName::new("pay").unwrap(),
            path: RelativePath::new("services/pay").unwrap(),
            source: folder(&root.join("services/pay")),
        };
        let added = store
            .add_group(ProjectName::new("shop").unwrap(), folder(root), &[sub])
            .unwrap();
        (store, added.main.id, added.subs[0].id)
    }

    fn checked(store: &Arc<SqliteStore>, id: ProjectId) -> Result<PathBuf, CodedError> {
        instruction_folder((&**store, &**store), id, plain)
    }

    #[test]
    fn the_folders_of_a_group_are_allowed_while_they_are_real_folders() {
        let root = tempfile::tempdir().unwrap();
        let (store, main, sub) = group(root.path());
        assert!(checked(&store, main).is_ok());
        assert!(checked(&store, sub).is_ok());
    }

    #[test]
    fn a_sub_project_gets_the_resolved_folder_that_was_checked() {
        let root = tempfile::tempdir().unwrap();
        let (store, _, sub) = group(root.path());
        let real = std::fs::canonicalize(root.path().join("services/pay")).unwrap();
        assert_eq!(checked(&store, sub).unwrap(), real);
    }

    #[cfg(unix)]
    #[test]
    fn a_sub_folder_that_became_a_link_is_refused_and_nothing_outside_is_reached() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let (store, main, sub) = group(root.path());
        std::fs::remove_dir_all(root.path().join("services/pay")).unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("services/pay")).unwrap();
        let error = checked(&store, sub).unwrap_err();
        assert_eq!(error.code(), ErrorCode::InstructionPathNotAllowed);
        assert!(
            checked(&store, main).is_ok(),
            "the main project is not affected"
        );
    }
}
