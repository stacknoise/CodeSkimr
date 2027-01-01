//! Removes the local project file folders that belong to no project (ADR 0255, ADR 0256). The
//! removal of a project deletes its row first and its folder after that; a crash in between leaves
//! a folder. Ids can be given out again, so a left-over folder could show its old project file and
//! baseline to a new project. The sweep runs at the start of the program.

use std::fs;

use codeskimr_application::ports::ProjectRepository;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ProjectId;

use crate::consts::PROJECT_FILES_DIR;
use crate::locations::Locations;

/// Deletes the folders below the project files folder whose name is a project id that does not
/// exist. Only real folders go, a link is left alone; a folder whose name is no id stays, and so
/// does every folder when the store fails to answer (only `PRJ-201` counts as "no such project").
pub(crate) fn sweep_orphan_project_files(projects: &dyn ProjectRepository, locations: &Locations) {
    let Ok(entries) = fs::read_dir(locations.data_dir.join(PROJECT_FILES_DIR)) else {
        return;
    };
    for entry in entries.flatten() {
        if is_orphan(projects, &entry) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Whether the entry is a real folder that is named for a project that is gone.
fn is_orphan(projects: &dyn ProjectRepository, entry: &fs::DirEntry) -> bool {
    let id = entry
        .file_name()
        .to_str()
        .and_then(|name| name.parse::<u64>().ok());
    let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
    let (true, Some(id)) = (is_folder, id) else {
        return false;
    };
    projects
        .project_for_removal(ProjectId::new(id))
        .is_err_and(|error| error.code() == ErrorCode::ProjectNotFound)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use codeskimr_application::ports::ProjectGroups;
    use codeskimr_domain::{FolderPath, ProjectName, ProjectSource};
    use codeskimr_storage::SqliteStore;

    use super::*;
    use crate::project_roots::tests::locations;

    fn store_with_project(folder: &std::path::Path) -> (Arc<SqliteStore>, u64) {
        let store =
            Arc::new(SqliteStore::open_in_memory(std::num::NonZeroU32::new(3).unwrap()).unwrap());
        let source =
            ProjectSource::Folder(FolderPath::new(folder.to_string_lossy().into_owned()).unwrap());
        let group = store
            .add_group(ProjectName::new("shop").unwrap(), source, &[])
            .unwrap();
        (store, group.main.id.get())
    }

    #[test]
    fn a_folder_of_a_project_that_is_gone_is_swept_and_everything_else_stays() {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let (store, alive) = store_with_project(root.path());
        let files = places.data_dir.join(PROJECT_FILES_DIR);
        let gone = alive + 1000;
        for name in [alive.to_string(), gone.to_string(), "notes".to_owned()] {
            fs::create_dir_all(files.join(name).join("deep")).unwrap();
        }
        fs::write(files.join("99999"), "a file, not a folder").unwrap();
        sweep_orphan_project_files(store.as_ref(), &places);
        assert!(files.join(alive.to_string()).is_dir());
        assert!(files.join("notes").is_dir());
        assert!(files.join("99999").is_file());
        assert!(!files.join(gone.to_string()).exists());
    }

    #[test]
    fn without_a_project_files_folder_there_is_nothing_to_do() {
        let root = tempfile::tempdir().unwrap();
        let (store, _) = store_with_project(root.path());
        sweep_orphan_project_files(store.as_ref(), &locations(root.path()));
    }
}
