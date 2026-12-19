//! Removing a project: closing its file and deleting it (ADR 0095).

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ProjectRemoval;
use codeskimr_domain::{ProjectId, ProjectSource};

use super::SqliteStore;
use super::consts::{REMOVAL_PAUSE_MS, REMOVAL_STILL_USED, REMOVAL_WAIT_MS};
use super::files::delete_with_log;
use crate::error::{StorageError, StorageResult};
use crate::store::ProjectDb;

impl ProjectRemoval for SqliteStore {
    fn remove_project(&self, id: ProjectId) -> Result<(), CodedError> {
        self.removed(id).map_err(CodedError::from)
    }

    fn clone_users(&self, source: &ProjectSource) -> Result<usize, CodedError> {
        self.registry.clone_users(source).map_err(CodedError::from)
    }
}

impl SqliteStore {
    fn removed(&self, id: ProjectId) -> StorageResult<()> {
        if self.registry.removing(id)?.is_none() {
            return Err(StorageError::ProjectNotFound);
        }
        // From here on the project is no project for anyone else; a removal that stops is
        // finished by the same call, or at the next start.
        self.registry.mark_removing(id)?;
        // A sweep of hidden snapshots holds the file: it ends after its write (ADR 0179).
        self.sweeps.stop_project(id);
        if let Ok(db) = self.db_any(id) {
            db.mark_removing(id)?;
        }
        self.remove_marked(id)
    }

    /// Closes the file of a marked project once no call uses it, deletes it and then the row of
    /// the catalog. A file that the system still holds stays marked and is removed at the next
    /// start.
    pub(super) fn remove_marked(&self, id: ProjectId) -> StorageResult<()> {
        self.remove_marked_within(id, Duration::from_millis(REMOVAL_WAIT_MS))
    }

    /// [`Self::remove_marked`] with its own limit on the wait.
    fn remove_marked_within(&self, id: ProjectId, wait: Duration) -> StorageResult<()> {
        let held = self.forget_file(id);
        let deadline = Instant::now() + wait;
        if let Some(db) = held {
            wait_until_alone(db, deadline)?;
        }
        if let Some(path) = self.path_of(id) {
            retry_until(deadline, || delete_with_log(&path))?;
        }
        self.registry.delete(id)
    }
}

/// Waits until `db` is used by no one else, then closes it (a closed `SQLite` file can be deleted
/// on Windows).
fn wait_until_alone(mut db: Arc<ProjectDb>, deadline: Instant) -> StorageResult<()> {
    loop {
        match Arc::try_unwrap(db) {
            Ok(alone) => {
                drop(alone);
                return Ok(());
            }
            Err(shared) => db = shared,
        }
        if Instant::now() >= deadline {
            return Err(StorageError::Io(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                REMOVAL_STILL_USED,
            )));
        }
        thread::sleep(Duration::from_millis(REMOVAL_PAUSE_MS));
    }
}

/// Runs `attempt` until it succeeds or the deadline passes; the last failure is returned.
fn retry_until(
    deadline: Instant,
    mut attempt: impl FnMut() -> std::io::Result<()>,
) -> StorageResult<()> {
    loop {
        match attempt() {
            Ok(()) => return Ok(()),
            Err(error) if Instant::now() >= deadline => return Err(StorageError::Io(error)),
            Err(_) => thread::sleep(Duration::from_millis(REMOVAL_PAUSE_MS)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::Duration;

    use codeskimr_domain::{FolderPath, ProjectName, ProjectSource};

    use super::SqliteStore;
    use crate::error::StorageError;
    use codeskimr_application::ports::ProjectRemoval;

    #[test]
    fn a_file_that_a_call_still_holds_keeps_its_mark_and_goes_when_the_call_ends() {
        let folder = std::env::temp_dir().join(format!(
            "codeskimr-removal-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let catalog = folder.join("catalog.db");
        let store = SqliteStore::open(&catalog, NonZeroU32::new(3).unwrap()).unwrap();
        let name = ProjectName::new("held").unwrap();
        let source = ProjectSource::Folder(FolderPath::new("/work/held").unwrap());
        let id = store.register_project(name, source).unwrap().id;
        let path = store.path_of(id).unwrap();
        let held = store.db(id).unwrap();
        store.registry.mark_removing(id).unwrap();

        let refused = store.remove_marked_within(id, Duration::from_millis(100));

        assert!(matches!(refused, Err(StorageError::Io(_))));
        assert!(path.exists(), "a file in use is not deleted");
        assert_eq!(store.registry.removing(id).unwrap(), Some(true));

        drop(held);
        store
            .remove_marked_within(id, Duration::from_secs(1))
            .unwrap();

        assert!(!path.exists());
        assert_eq!(store.registry.removing(id).unwrap(), None);
        drop(store);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_sweep_that_holds_the_file_ends_when_the_project_is_removed() {
        let folder = std::env::temp_dir().join(format!(
            "codeskimr-removal-sweep-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let store =
            SqliteStore::open(&folder.join("catalog.db"), NonZeroU32::new(3).unwrap()).unwrap();
        let name = ProjectName::new("swept").unwrap();
        let source = ProjectSource::Folder(FolderPath::new("/work/swept").unwrap());
        let id = store.register_project(name, source).unwrap().id;
        let path = store.path_of(id).unwrap();
        let db = store.db(id).unwrap();
        store.sweeps.start_hanging(id, db);

        store.remove_project(id).unwrap();

        assert!(!path.exists(), "the sweep let go of the file");
        drop(store);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
