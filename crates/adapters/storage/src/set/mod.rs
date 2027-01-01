//! One database file per project and a small catalog (ADR 0095).
//!
//! [`SqliteStore`] is what the program opens. It keeps the catalog (`catalog.db`: the projects
//! and the identity of the installation) and opens the file of a project (`projects/<number>.db`,
//! a [`ProjectDb`]) when a call needs it. A call is routed by the project it names or by the
//! project that its snapshot, annotation or alert id carries. Removing a project removes its file.

mod consts;
mod editor_keys;
mod files;
mod groups;
mod instruction_state;
mod jobs;
mod mcp_log;
#[cfg(test)]
mod mcp_log_tests;
mod ports;
mod registry;
mod removal;
mod sweeps;
mod tool_switches;
mod work_plans;
mod work_signals;

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{DatabaseInfo, DatabaseState, ProjectOverview};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CredentialId, Project, ProjectId, ProjectName, ProjectSource};

use self::consts::{LOG_PROJECT_UNREADABLE, OPEN_FILES_MAX};
use self::registry::{Entry, Registry};
use self::sweeps::Sweeps;
pub use self::sweeps::{SweepEvent, SweepObserver};
use crate::error::{StorageError, StorageResult};
use crate::store::{ProjectDb, StoreOptions};

/// The database of the program: a catalog and one file for each project.
#[derive(Debug)]
pub struct SqliteStore {
    /// The folder of the catalog; `None` for a store in memory.
    folder: Option<PathBuf>,
    registry: Registry,
    /// The open project files, the one used last at the end.
    open: Mutex<Vec<(ProjectId, Arc<ProjectDb>)>>,
    retention: NonZeroU32,
    options: StoreOptions,
    /// The sweeps of hidden snapshots that run after a scan (ADR 0179).
    sweeps: Sweeps,
}

impl Drop for SqliteStore {
    fn drop(&mut self) {
        self.sweeps.halt();
    }
}

impl SqliteStore {
    /// Waits until the deletion of the snapshots that the last scans hid is done (ADR 0179). A
    /// program that ends right after a scan calls it; the server does not, a sweep it leaves is
    /// finished by the next scan.
    pub fn finish_sweeps(&self) {
        self.sweeps.finish();
    }

    /// Tells `observer` when the sweep of a project starts (`true`) and ends (`false`), so that a
    /// screen can show it as background work (ADR 0123). It runs on the thread of the sweep or of
    /// the scan that starts it, so it must not block.
    pub fn observe_sweeps(&self, observer: SweepObserver) {
        self.sweeps.observe(observer);
    }

    /// Opens the catalog at `catalog`, creating it and its folder if needed, finishes the
    /// removals that were interrupted and leaves the files of other installations alone.
    /// `retention` is the number of snapshots kept per project.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog or of a project file.
    pub fn open(catalog: &Path, retention: NonZeroU32) -> Result<Self, CodedError> {
        Self::open_with(catalog, retention, StoreOptions::default())
    }

    /// Like [`SqliteStore::open`], with other connection settings than the defaults.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog or of a project file.
    pub fn open_with(
        catalog: &Path,
        retention: NonZeroU32,
        options: StoreOptions,
    ) -> Result<Self, CodedError> {
        let store = Self {
            folder: catalog.parent().map(Path::to_path_buf),
            registry: Registry::open(catalog)?,
            open: Mutex::new(Vec::new()),
            retention,
            options,
            sweeps: Sweeps::default(),
        };
        Self::note_old_database(catalog);
        store.finish_removals();
        store.clean_orphans();
        Ok(store)
    }

    /// A store whose catalog and project files live in memory, for tests and short-lived tools.
    ///
    /// # Errors
    /// `STO-601` if the catalog cannot be created.
    pub fn open_in_memory(retention: NonZeroU32) -> Result<Self, CodedError> {
        Ok(Self {
            folder: None,
            registry: Registry::in_memory()?,
            open: Mutex::new(Vec::new()),
            retention,
            options: StoreOptions::default(),
            sweeps: Sweeps::default(),
        })
    }

    /// The file of `project`: open already or opened now. A project that is being removed is no
    /// project for anyone but its removal.
    pub(crate) fn db(&self, project: ProjectId) -> StorageResult<Arc<ProjectDb>> {
        match self.registry.removing(project)? {
            Some(false) => self.file(project),
            _ => Err(StorageError::ProjectNotFound),
        }
    }

    /// Like [`Self::db`], also for a project whose removal has begun.
    pub(crate) fn db_any(&self, project: ProjectId) -> StorageResult<Arc<ProjectDb>> {
        match self.registry.removing(project)? {
            Some(_) => self.file(project),
            None => Err(StorageError::ProjectNotFound),
        }
    }

    /// The projects of the catalog, in the order of registration.
    pub(crate) fn entries(&self) -> StorageResult<Vec<Entry>> {
        self.registry.entries()
    }

    /// Registers a project under its id, or updates the name, source and layers of a known id.
    ///
    /// # Errors
    /// `PRJ-301` if another project has the same source, otherwise a coded `STO` failure.
    pub fn save_project(&self, project: &Project) -> Result<(), CodedError> {
        self.saved(project).map_err(CodedError::from)
    }

    fn saved(&self, project: &Project) -> StorageResult<()> {
        if self.registry.removing(project.id)?.is_none() {
            if self.registry.find(&project.source)?.is_some() {
                return Err(StorageError::ProjectExists);
            }
            self.registry.register_as(project.id, &project.source)?;
        }
        // The catalog first: its unique index refuses a source that another project has before
        // the file is touched, and a stop in between leaves the file with the old source, which
        // the next save repairs. The project file holds the copy that counts (ADR 0095).
        self.registry.set_source(project.id, &project.source)?;
        self.db(project.id)?.stored(project)
    }

    /// Gives the project a new display name; source, scans and layers stay as they are.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded `STO` failure.
    pub fn rename_project(&self, id: ProjectId, name: ProjectName) -> Result<Project, CodedError> {
        self.db(id)
            .map_err(CodedError::from)?
            .rename_project(id, name)
    }

    /// Names the credential that a Git project logs in with, or none (ADR 0267). The sub projects
    /// of a main project share its source and its credential, so they get the same one in the
    /// same call; a sub project alone cannot be changed.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `PRJ-101` for a folder project, `PRJ-110` for a
    /// sub project, otherwise a coded `STO` failure.
    pub fn set_credential(
        &self,
        id: ProjectId,
        credential: Option<&CredentialId>,
    ) -> Result<Project, CodedError> {
        let main = self.db(id).map_err(CodedError::from)?;
        if self
            .registry
            .placement(id)
            .map_err(CodedError::from)?
            .is_some()
        {
            return Err(CodedError::new(ErrorCode::SubProjectSourceUnsupported));
        }
        let changed = main.set_credential(id, credential.cloned())?;
        for (sub, _) in self.registry.children(id).map_err(CodedError::from)? {
            self.db(sub)
                .map_err(CodedError::from)?
                .set_credential(sub, credential.cloned())?;
        }
        Ok(changed)
    }

    /// The project registered for `source`, or a new one with a file of its own.
    ///
    /// # Errors
    /// `PRJ-301` is not raised here; a project that is being removed answers `PRJ-301` until it
    /// is gone. Otherwise a coded `STO` failure.
    pub fn register_project(
        &self,
        name: ProjectName,
        source: ProjectSource,
    ) -> Result<Project, CodedError> {
        self.registered(name, source).map_err(CodedError::from)
    }

    fn registered(&self, name: ProjectName, source: ProjectSource) -> StorageResult<Project> {
        if let Some(known) = self.registry.find(&source)? {
            if known.removing {
                return Err(StorageError::ProjectExists);
            }
            return self.file(known.project)?.load(known.project);
        }
        let number = self.registry.register(&source)?;
        let project = Project {
            id: number,
            name,
            source,
            layers: Vec::new(),
        };
        let created = self.file(number).and_then(|db| db.stored(&project));
        if let Err(cause) = created {
            // The project was never usable: take it out of the catalog again.
            self.forget_file(number);
            self.registry.delete(number)?;
            return Err(cause);
        }
        Ok(project)
    }

    /// The project registered for `source`, if there is one.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn project_by_source(&self, source: &ProjectSource) -> Result<Option<Project>, CodedError> {
        let found = self.registry.find(source).map_err(CodedError::from)?;
        match found {
            Some(entry) if !entry.removing => self
                .file(entry.project)
                .and_then(|db| db.load(entry.project))
                .map(Some)
                .map_err(CodedError::from),
            _ => Ok(None),
        }
    }

    /// Where the file of `project` lies and how large it is.
    pub(crate) fn database_info(&self, project: ProjectId, removing: bool) -> Option<DatabaseInfo> {
        let path = self.path_of(project)?;
        let size = files::size_with_log(&path);
        let state = if removing {
            DatabaseState::Removing
        } else if size.is_some() {
            DatabaseState::Ok
        } else {
            DatabaseState::Missing
        };
        Some(DatabaseInfo {
            path: path.to_string_lossy().into_owned(),
            size_bytes: size.unwrap_or_default(),
            state,
        })
    }

    /// The entry of a project whose file cannot be opened: what the catalog knows (its number and
    /// source), no data, and the state of the file, so that the project stays visible and can be
    /// removed instead of vanishing from the list.
    pub(crate) fn unreadable_overview(&self, project: ProjectId) -> StorageResult<ProjectOverview> {
        tracing::warn!(event = LOG_PROJECT_UNREADABLE, project = project.get());
        let mut info = self.database_info(project, false);
        if let Some(info) = info.as_mut().filter(|info| info.state == DatabaseState::Ok) {
            info.state = DatabaseState::Unreadable;
        }
        Ok(ProjectOverview {
            project: Project {
                id: project,
                name: ProjectName::new(project.get().to_string())?,
                source: self.registry.source_of(project)?,
                layers: Vec::new(),
            },
            latest: None,
            types: u32::default(),
            languages: Vec::new(),
            warnings: Vec::new(),
            left_out: Vec::new(),
            removing: false,
            database: info,
        })
    }

    /// Closes the oldest open file that no call uses, when more than the limit are open. A store
    /// in memory keeps all of them, there is nothing to open again.
    fn trim(&self, open: &mut Vec<(ProjectId, Arc<ProjectDb>)>) {
        if self.folder.is_none() {
            return;
        }
        while open.len() > OPEN_FILES_MAX {
            match open.iter().position(|(_, db)| Arc::strong_count(db) == 1) {
                Some(index) => {
                    open.remove(index);
                }
                None => break,
            }
        }
    }

    /// The opened file of `project`, moved to the end of the list of the used ones.
    fn kept(&self, project: ProjectId) -> Option<Arc<ProjectDb>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let index = open.iter().position(|(id, _)| *id == project)?;
        let used = open.remove(index);
        let db = Arc::clone(&used.1);
        open.push(used);
        Some(db)
    }

    /// Opens the file of `project`, or creates it.
    fn file(&self, project: ProjectId) -> StorageResult<Arc<ProjectDb>> {
        if let Some(db) = self.kept(project) {
            return Ok(db);
        }
        let db = Arc::new(self.open_file(project)?);
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        // Another call may have opened it meanwhile; both share one connection then.
        if let Some((_, known)) = open.iter().find(|(id, _)| *id == project) {
            return Ok(Arc::clone(known));
        }
        open.push((project, Arc::clone(&db)));
        self.trim(&mut open);
        Ok(db)
    }

    /// Drops the open file of `project` from the list; the calls that still hold it finish.
    fn forget_file(&self, project: ProjectId) -> Option<Arc<ProjectDb>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let index = open.iter().position(|(id, _)| *id == project)?;
        Some(open.remove(index).1)
    }
}
