//! Removes the local project file folders that belong to no project (ADR 0255, ADR 0256). The
//! removal of a project deletes its row first and its folder after that; a crash in between leaves
//! a folder. Ids can be given out again, so a left-over folder could show its old project file and
//! baseline to a new project. The sweep runs at the start of the program.

use std::fs;

use codeskimr_application::ports::ProjectRepository;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ProjectId;

use crate::consts::{LOG_PROJECT_FILES_NOT_SWEPT, PROJECT_FILES_DIR};
use crate::locations::Locations;

/// Deletes the folders below the project files folder whose name is a project id that does not
/// exist. Only real folders go, a link is left alone; a folder whose name is no id stays, and so
/// does every folder when the store fails to answer (only `PRJ-201` counts as "no such project").
/// If no folder belongs to a project at all, the store may be empty or wrong: nothing is deleted
/// then, and the log tells how many folders stay. The sweep runs at the start, never beside the
/// creation of a project.
pub(crate) fn sweep_orphan_project_files(projects: &dyn ProjectRepository, locations: &Locations) {
    let Ok(entries) = fs::read_dir(locations.data_dir.join(PROJECT_FILES_DIR)) else {
        return;
    };
    let (mut alive, mut orphans) = (false, Vec::new());
    for entry in entries.flatten() {
        match state_of(projects, &entry) {
            State::Orphan => orphans.push(entry.path()),
            State::Alive => alive = true,
            State::Other => {}
        }
    }
    if !alive && !orphans.is_empty() {
        tracing::warn!(event = LOG_PROJECT_FILES_NOT_SWEPT, folders = orphans.len());
        return;
    }
    for path in orphans {
        let _ = fs::remove_dir_all(path);
    }
}

/// What an entry of the project files folder is.
enum State {
    /// A real folder named for a project that exists.
    Alive,
    /// A real folder named for a project that is gone.
    Orphan,
    /// Anything else: a file, a link, a folder with another name, or a store that failed.
    Other,
}

/// Tells what the entry is; the name must be exactly the text of an id.
fn state_of(projects: &dyn ProjectRepository, entry: &fs::DirEntry) -> State {
    let name = entry.file_name();
    let id = name
        .to_str()
        .and_then(|text| text.parse::<u64>().ok())
        .filter(|id| name.to_str() == Some(id.to_string().as_str()));
    let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
    let (true, Some(id)) = (is_folder, id) else {
        return State::Other;
    };
    match projects.project_for_removal(ProjectId::new(id)) {
        Ok(_) => State::Alive,
        Err(error) if error.code() == ErrorCode::ProjectNotFound => State::Orphan,
        Err(_) => State::Other,
    }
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

    #[test]
    fn nothing_is_deleted_when_no_folder_belongs_to_a_project() {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let (store, alive) = store_with_project(root.path());
        let files = places.data_dir.join(PROJECT_FILES_DIR);
        let gone = files.join((alive + 1000).to_string());
        fs::create_dir_all(&gone).unwrap();
        sweep_orphan_project_files(store.as_ref(), &places);
        assert!(gone.is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_a_folder_is_left_alone_and_leads_nowhere() {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let (store, alive) = store_with_project(root.path());
        let files = places.data_dir.join(PROJECT_FILES_DIR);
        fs::create_dir_all(files.join(alive.to_string())).unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("keep"), "x").unwrap();
        let link = files.join((alive + 1000).to_string());
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        sweep_orphan_project_files(store.as_ref(), &places);
        assert!(outside.join("keep").is_file());
        assert!(link.symlink_metadata().is_ok());
    }

    #[test]
    fn a_name_that_is_not_exactly_an_id_stays() {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let (store, alive) = store_with_project(root.path());
        let files = places.data_dir.join(PROJECT_FILES_DIR);
        fs::create_dir_all(files.join(alive.to_string())).unwrap();
        let odd = files.join("007");
        fs::create_dir_all(&odd).unwrap();
        sweep_orphan_project_files(store.as_ref(), &places);
        assert!(odd.is_dir());
    }
}
