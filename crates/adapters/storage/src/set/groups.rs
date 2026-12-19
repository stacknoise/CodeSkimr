//! Main projects and their sub projects in the catalog (ADR 0256).
//!
//! The catalog holds the link: a sub project row has the number of its main project and its folder
//! below the main source. The core's rules (overlap, nesting, names) are checked here, inside the
//! transaction that writes the rows, so two programs that add sub projects at the same time never
//! both pass the check. The project files are created afterwards; if one cannot be created,
//! every row and file of the call is taken away again.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroup, ProjectGroups, SubProjectRequest};
use codeskimr_application::sub_projects::{check_requests, check_source};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Placement, Project, ProjectId, ProjectName, ProjectSource, RelativePath};
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use super::SqliteStore;
use super::consts::{
    ALL_CHILDREN_PATH, PROJECT_ALL_CHILDREN, PROJECT_CHILDREN, PROJECT_INSERT_SUB,
    PROJECT_PLACEMENT,
};
use super::registry::{Registry, source_in};
use crate::codec::{column_int, id_from};
use crate::error::{StorageError, StorageResult};
use crate::projects::SourceColumns;

use codeskimr_application::ids::is_project_number;

/// The rows that a call wrote in the catalog.
struct GroupRows {
    main: ProjectId,
    /// Whether the call registered the main project.
    main_new: bool,
    subs: Vec<ProjectId>,
}

/// The main project of a call: one that exists, or the source of one that is registered or created.
enum Main<'a> {
    Known(ProjectId),
    Source(&'a ProjectSource),
}

fn refused(code: ErrorCode) -> StorageError {
    StorageError::GroupRule(code)
}

impl Registry {
    /// Where a project lies below its main project; `None` if it is no sub project.
    pub(crate) fn placement(&self, project: ProjectId) -> StorageResult<Option<Placement>> {
        let conn = self.conn();
        placement_in(&conn, project)
    }

    /// The sub projects of `main` with their folders, in the order of registration.
    pub(crate) fn children(
        &self,
        main: ProjectId,
    ) -> StorageResult<Vec<(ProjectId, RelativePath)>> {
        let conn = self.conn();
        children_in(&conn, main)
    }

    /// Every main project with its sub projects, in the order of registration.
    pub(crate) fn all_children(&self) -> StorageResult<codeskimr_application::ports::GroupList> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(PROJECT_ALL_CHILDREN)?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(ALL_CHILDREN_PATH)?,
            ))
        })?;
        let mut groups = codeskimr_application::ports::GroupList::new();
        for row in rows {
            let (main, number, path) = row?;
            let main = ProjectId::new(id_from(main)?);
            let sub = (ProjectId::new(id_from(number)?), RelativePath::new(path)?);
            match groups.last_mut() {
                Some((last, subs)) if *last == main => subs.push(sub),
                _ => groups.push((main, vec![sub])),
            }
        }
        Ok(groups)
    }

    /// Registers the main project (if its source is new) and the sub projects in one transaction.
    /// The transaction takes the write lock first, so that the folders that it reads are the ones
    /// that it adds to.
    fn register_group(
        &self,
        main: &Main<'_>,
        subs: &[SubProjectRequest],
    ) -> StorageResult<GroupRows> {
        let conn = self.conn();
        let tx = Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        let (main_id, main_new) = main_of(&tx, main)?;
        if placement_in(&tx, main_id)?.is_some() {
            return Err(refused(ErrorCode::SubProjectNesting));
        }
        let taken: Vec<RelativePath> = children_in(&tx, main_id)?
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        let main_source = match main {
            Main::Known(id) => source_in(&tx, *id)?,
            Main::Source(source) => (*source).clone(),
        };
        for request in subs {
            check_source(&main_source, request)
                .map_err(|error| StorageError::GroupRule(code_of(&error)))?;
        }
        check_requests(&taken, &[], subs)
            .map_err(|error| StorageError::GroupRule(code_of(&error)))?;
        let mut numbers = Vec::new();
        for request in subs {
            numbers.push(insert_sub(&tx, main_id, request)?);
        }
        tx.commit()?;
        Ok(GroupRows {
            main: main_id,
            main_new,
            subs: numbers,
        })
    }
}

fn code_of(error: &CodedError) -> ErrorCode {
    codeskimr_codes::Coded::code(error)
}

fn placement_in(
    conn: &rusqlite::Connection,
    project: ProjectId,
) -> StorageResult<Option<Placement>> {
    let row: Option<(Option<i64>, String)> = conn
        .query_row(
            PROJECT_PLACEMENT,
            params![column_int(project.get())?],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((parent, path)) = row else {
        return Err(StorageError::ProjectNotFound);
    };
    if parent.is_none() && path.is_empty() {
        return Ok(None);
    }
    let parent = parent
        .map(|parent| id_from(parent).map(ProjectId::new))
        .transpose()?;
    Ok(Some(Placement {
        parent,
        path: RelativePath::new(path)?,
    }))
}

fn children_in(
    conn: &rusqlite::Connection,
    main: ProjectId,
) -> StorageResult<Vec<(ProjectId, RelativePath)>> {
    let mut statement = conn.prepare_cached(PROJECT_CHILDREN)?;
    let rows = statement.query_map(params![column_int(main.get())?], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut all = Vec::new();
    for row in rows {
        let (number, path) = row?;
        all.push((ProjectId::new(id_from(number)?), RelativePath::new(path)?));
    }
    Ok(all)
}

/// The number of the main project, and whether this call registered it.
fn main_of(tx: &Transaction<'_>, main: &Main<'_>) -> StorageResult<(ProjectId, bool)> {
    match main {
        Main::Known(id) => {
            let removing: Option<i64> = tx
                .query_row(
                    super::consts::PROJECT_REMOVING,
                    params![column_int(id.get())?],
                    |row| row.get(0),
                )
                .optional()?;
            match removing {
                Some(0) => Ok((*id, false)),
                _ => Err(StorageError::ProjectNotFound),
            }
        }
        Main::Source(source) => {
            let columns = SourceColumns::of(source);
            let found: Option<(i64, i64)> = tx
                .query_row(
                    super::consts::PROJECT_BY_SOURCE,
                    params![columns.kind, columns.location, columns.branch],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            if let Some((number, removing)) = found {
                if removing != 0 {
                    return Err(StorageError::ProjectExists);
                }
                return Ok((ProjectId::new(id_from(number)?), false));
            }
            tx.execute(
                super::consts::PROJECT_INSERT,
                params![columns.kind, columns.location, columns.branch],
            )?;
            Ok((number_of(tx.last_insert_rowid())?, true))
        }
    }
}

fn number_of(raw: i64) -> StorageResult<ProjectId> {
    let project = ProjectId::new(id_from(raw)?);
    if is_project_number(project) {
        Ok(project)
    } else {
        Err(StorageError::OutOfRange)
    }
}

/// Registers one sub project; a source that another project has is refused (`PRJ-301`).
fn insert_sub(
    tx: &Transaction<'_>,
    main: ProjectId,
    request: &SubProjectRequest,
) -> StorageResult<ProjectId> {
    let columns = SourceColumns::of_sub(&request.source, &request.path);
    let inserted = tx.execute(
        PROJECT_INSERT_SUB,
        params![
            columns.kind,
            columns.location,
            columns.branch,
            column_int(main.get())?,
            request.path.as_str()
        ],
    );
    match inserted {
        Ok(_) => number_of(tx.last_insert_rowid()),
        Err(error) if is_unique_violation(&error) => Err(StorageError::ProjectExists),
        Err(error) => Err(error.into()),
    }
}

fn is_unique_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::ConstraintViolation)
    )
}

impl SqliteStore {
    /// The display names of all projects whose removal has not begun; a file that cannot be opened
    /// has no name to give.
    fn taken_names(&self) -> StorageResult<Vec<ProjectName>> {
        let mut names = Vec::new();
        for entry in self.entries()?.into_iter().filter(|entry| !entry.removing) {
            if let Ok(project) = self
                .file(entry.project)
                .and_then(|db| db.load(entry.project))
            {
                names.push(project.name);
            }
        }
        Ok(names)
    }

    /// Creates the project files of the rows and returns the projects. If a file fails, every
    /// row and file that the call made is removed again.
    fn create_group_files(
        &self,
        rows: &GroupRows,
        main: Option<Project>,
        subs: &[SubProjectRequest],
    ) -> StorageResult<Vec<Project>> {
        let mut made: Vec<Project> = main.into_iter().collect();
        made.extend(rows.subs.iter().zip(subs).map(|(id, request)| Project {
            id: *id,
            name: request.name.clone(),
            source: request.source.clone(),
            layers: Vec::new(),
        }));
        for project in &made {
            let created = self.file(project.id).and_then(|db| db.stored(project));
            if let Err(cause) = created {
                self.undo(&made);
                return Err(cause);
            }
        }
        Ok(made)
    }

    /// Takes the given projects out of the catalog and deletes their files, the last first.
    fn undo(&self, projects: &[Project]) {
        for project in projects.iter().rev() {
            self.forget_file(project.id);
            // A file that cannot be deleted now stays marked and is removed at the next start.
            let _ = self.registry.mark_removing(project.id);
            let _ = self.remove_marked(project.id);
        }
    }

    fn group_added(
        &self,
        name: ProjectName,
        source: ProjectSource,
        subs: &[SubProjectRequest],
    ) -> StorageResult<ProjectGroup> {
        self.check_new_subs(Some(&name), subs)?;
        let rows = self.registry.register_group(&Main::Source(&source), subs)?;
        let main = if rows.main_new {
            Some(Project {
                id: rows.main,
                name,
                source,
                layers: Vec::new(),
            })
        } else {
            None
        };
        let made = self.create_group_files(&rows, main, subs)?;
        let main = match made.first() {
            Some(first) if rows.main_new => first.clone(),
            _ => self.file(rows.main)?.load(rows.main)?,
        };
        let skip = usize::from(rows.main_new);
        Ok(ProjectGroup {
            main,
            subs: made.into_iter().skip(skip).collect(),
        })
    }

    fn subs_added(
        &self,
        main: ProjectId,
        subs: &[SubProjectRequest],
    ) -> StorageResult<Vec<Project>> {
        self.registry
            .removing(main)?
            .filter(|removing| !removing)
            .ok_or(StorageError::ProjectNotFound)?;
        self.check_new_subs(None, subs)?;
        let rows = self.registry.register_group(&Main::Known(main), subs)?;
        self.create_group_files(&rows, None, subs)
    }

    /// The checks that need no lock: sources are folders, names are free. The folders are checked
    /// again inside the transaction that writes them. The names are not: two programs that add the
    /// same name at the same moment may both pass, which is a known limit (the ambiguity is then
    /// reported by `PRJ-106` when a command names the project).
    fn check_new_subs(
        &self,
        main_name: Option<&ProjectName>,
        subs: &[SubProjectRequest],
    ) -> StorageResult<()> {
        let mut taken = self.taken_names()?;
        taken.extend(main_name.cloned());
        check_requests(&[], &taken, subs).map_err(|error| StorageError::GroupRule(code_of(&error)))
    }
}

impl ProjectGroups for SqliteStore {
    fn placement(&self, id: ProjectId) -> Result<Option<Placement>, CodedError> {
        self.registry.placement(id).map_err(CodedError::from)
    }

    fn sub_projects(&self, main: ProjectId) -> Result<Vec<(ProjectId, RelativePath)>, CodedError> {
        self.registry
            .removing(main)
            .map_err(CodedError::from)?
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotFound))?;
        self.registry.children(main).map_err(CodedError::from)
    }

    fn clone_paths(&self, source: &ProjectSource) -> Result<Vec<RelativePath>, CodedError> {
        self.registry
            .clone_paths(source)
            .map_err(CodedError::from)?
            .into_iter()
            .map(|path| {
                RelativePath::new(path).map_err(|_| CodedError::new(ErrorCode::SubPathInvalid))
            })
            .collect()
    }

    fn groups(&self) -> Result<codeskimr_application::ports::GroupList, CodedError> {
        self.registry.all_children().map_err(CodedError::from)
    }

    fn add_group(
        &self,
        name: ProjectName,
        source: ProjectSource,
        subs: &[SubProjectRequest],
    ) -> Result<ProjectGroup, CodedError> {
        self.group_added(name, source, subs)
            .map_err(CodedError::from)
    }

    fn add_sub_projects(
        &self,
        main: ProjectId,
        subs: &[SubProjectRequest],
    ) -> Result<Vec<Project>, CodedError> {
        self.subs_added(main, subs).map_err(CodedError::from)
    }
}
