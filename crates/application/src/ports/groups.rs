//! A main project and its sub projects (ADR 0256; adapter: `codeskimr_storage`).

use codeskimr_domain::{Placement, Project, ProjectId, ProjectName, ProjectSource, RelativePath};

use crate::error::CodedError;

/// A sub project to create: its name, its folder below the main source and its own source (the
/// main source plus the folder, which the caller composed because it knows the file system).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubProjectRequest {
    /// Display name, unique among all projects.
    pub name: ProjectName,
    /// The folder below the source of the main project.
    pub path: RelativePath,
    /// The source of the sub project.
    pub source: ProjectSource,
}

/// The sub projects of a main project with their folders.
pub type SubFolders = Vec<(ProjectId, RelativePath)>;

/// The main projects with their sub projects.
pub type GroupList = Vec<(ProjectId, SubFolders)>;

/// A main project with the sub projects that were created for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectGroup {
    /// The main project.
    pub main: Project,
    /// Its sub projects, in the order of the request.
    pub subs: Vec<Project>,
}

/// Reads and creates main projects and sub projects. Every call that writes is all or none: if a
/// part fails, nothing of the call stays registered.
pub trait ProjectGroups: Send + Sync {
    /// Where the project lies below its main project; `None` for a project that is no sub project.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn placement(&self, id: ProjectId) -> Result<Option<Placement>, CodedError>;

    /// The sub projects of a main project with their folders, in the order of registration; empty
    /// for a project without sub projects.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn sub_projects(&self, main: ProjectId) -> Result<SubFolders, CodedError>;

    /// The folders of all sub projects that use the clone of a Git source and are not being
    /// removed, with and without a main project: the sparse set of that clone (ADR 0258).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn clone_paths(&self, source: &ProjectSource) -> Result<Vec<RelativePath>, CodedError>;

    /// Every main project with its sub projects and their folders, in the order of registration;
    /// projects without sub projects are not listed.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn groups(&self) -> Result<GroupList, CodedError>;

    /// Creates a main project, or takes the registered project of this source, together with its
    /// sub projects in one step. A registered project of that source becomes the main project with
    /// the data it has; it is never scanned itself from then on (a later package enforces that).
    ///
    /// # Errors
    /// `PRJ-107` for a sub path that is no folder path, `PRJ-108` if sub paths overlap, `PRJ-109` if
    /// the main project is a sub project, `PRJ-110` for a Git source, `PRJ-111` for a name that is
    /// taken, `PRJ-301` for a sub project whose source is registered already, otherwise a coded
    /// failure of the `STO` group.
    fn add_group(
        &self,
        name: ProjectName,
        source: ProjectSource,
        subs: &[SubProjectRequest],
    ) -> Result<ProjectGroup, CodedError>;

    /// Adds sub projects to a main project that exists. The folders of its sub projects, and every
    /// folder above or below them, are blocked.
    ///
    /// # Errors
    /// The codes of [`ProjectGroups::add_group`], and `PRJ-201` for an unknown main project.
    fn add_sub_projects(
        &self,
        main: ProjectId,
        subs: &[SubProjectRequest],
    ) -> Result<Vec<Project>, CodedError>;
}
