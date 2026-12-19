//! Main projects with sub projects (ADR 0256): `projects.groups` lists them, `projects.add_group`
//! creates a main project with its sub projects from the tree of the dialog, and
//! `projects.add_subs` adds sub projects to a main project that exists. A scan is not part of
//! these commands: the page queues one per new sub project with `projects.rescan`.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::sub_projects::checked_sub_path;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    FolderPath, Permission, Project, ProjectId, ProjectName, ProjectSource, RelativePath,
};
use serde::{Deserialize, Serialize};

use crate::browse::BrowseSource;
use crate::consts::{
    PATH_SEPARATOR, PROJECTS_ADD_GROUP, PROJECTS_ADD_GROUP_DESCRIPTION, PROJECTS_ADD_GROUP_TITLE,
    PROJECTS_ADD_SUBS, PROJECTS_ADD_SUBS_DESCRIPTION, PROJECTS_ADD_SUBS_TITLE, PROJECTS_GROUPS,
    PROJECTS_GROUPS_DESCRIPTION, PROJECTS_GROUPS_TITLE,
};

/// Tells the source of a main project, which its sub projects are composed from.
pub trait MainSources: Send + Sync {
    /// The source of the project.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist.
    fn source_of(&self, project: ProjectId) -> Result<ProjectSource, CodedError>;
}

/// One sub project of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubOut {
    /// Id of the sub project.
    pub project: u64,
    /// Its folder below the source of the main project.
    pub path: String,
}

/// One main project of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupOut {
    /// Id of the main project.
    pub main: u64,
    /// Its sub projects in the order of registration.
    pub subs: Vec<SubOut>,
}

/// Lists the main projects with their sub projects; a project without sub projects is not listed.
pub struct ProjectsGroups {
    pub(super) groups: Arc<dyn ProjectGroups>,
}

impl Command for ProjectsGroups {
    type Input = ();
    type Output = Vec<GroupOut>;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_GROUPS),
        title_key: PROJECTS_GROUPS_TITLE,
        description_key: PROJECTS_GROUPS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// A coded failure of the store.
    fn execute(&self, _request: Request<'_, Self>) -> Result<Vec<GroupOut>, CodedError> {
        Ok(self
            .groups
            .groups()?
            .into_iter()
            .map(|(main, subs)| GroupOut {
                main: main.get(),
                subs: subs.into_iter().map(sub_out).collect(),
            })
            .collect())
    }
}

fn sub_out((project, path): (ProjectId, RelativePath)) -> SubOut {
    SubOut {
        project: project.get(),
        path: path.to_string(),
    }
}

/// A sub project that the tree of the dialog chose.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubInput {
    /// Display name, unique among all projects.
    pub name: String,
    /// The folder below the main source, with forward slashes.
    pub path: String,
}

/// The input of `projects.add_group`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AddGroupInput {
    /// The folder or the Git address of the main project.
    pub source: String,
    /// The branch of a Git source.
    #[serde(default)]
    pub branch: Option<String>,
    /// Name of the stored credential a Git source logs in with.
    #[serde(default)]
    pub credential: Option<String>,
    /// Display name of the main project.
    pub name: String,
    /// The sub projects to create.
    pub subs: Vec<SubInput>,
}

/// A sub project that was created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreatedSub {
    /// Id of the new project.
    pub project: u64,
    /// Its display name.
    pub name: String,
    /// Its folder below the main source.
    pub path: String,
}

/// What `projects.add_group` and `projects.add_subs` report back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Created {
    /// Id of the main project.
    pub main: u64,
    /// The sub projects that were created, in the order of the request.
    pub subs: Vec<CreatedSub>,
}

/// Creates a main project together with its sub projects, all or none.
pub struct AddGroup {
    pub(super) groups: Arc<dyn ProjectGroups>,
    pub(super) source: Arc<dyn BrowseSource>,
}

impl Command for AddGroup {
    type Input = AddGroupInput;
    type Output = Created;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_ADD_GROUP),
        title_key: PROJECTS_ADD_GROUP_TITLE,
        description_key: PROJECTS_ADD_GROUP_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `PRJ-101` if the text is no source,
    /// `PRJ-106` for a name that is no name, and the codes of `ProjectGroups::add_group`.
    fn execute(&self, request: Request<'_, Self>) -> Result<Created, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        self.create(&request.input)
    }
}

impl AddGroup {
    /// Creates the main project and its sub projects of `input`.
    fn create(&self, input: &AddGroupInput) -> Result<Created, CodedError> {
        let source = self.source.source(
            input.source.trim(),
            input.branch.as_deref(),
            input.credential.as_deref(),
        )?;
        let subs = requests(&source, &input.subs)?;
        let group = self
            .groups
            .add_group(name_of(&input.name)?, source, &subs)?;
        Ok(created(group.main.id, &group.subs, &subs))
    }
}

/// The input of `projects.add_subs`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AddSubsInput {
    /// Id of the main project.
    pub main: u64,
    /// The sub projects to add.
    pub subs: Vec<SubInput>,
}

/// Adds sub projects to a main project that exists, all or none.
pub struct AddSubProjects {
    pub(super) groups: Arc<dyn ProjectGroups>,
    pub(super) sources: Arc<dyn MainSources>,
}

impl Command for AddSubProjects {
    type Input = AddSubsInput;
    type Output = Created;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_ADD_SUBS),
        title_key: PROJECTS_ADD_SUBS_TITLE,
        description_key: PROJECTS_ADD_SUBS_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `PRJ-201` for an unknown main project,
    /// and the codes of `ProjectGroups::add_sub_projects`.
    fn execute(&self, request: Request<'_, Self>) -> Result<Created, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        self.add(&request.input)
    }
}

impl AddSubProjects {
    /// Adds the sub projects of `input` to its main project.
    fn add(&self, input: &AddSubsInput) -> Result<Created, CodedError> {
        let main = ProjectId::new(input.main);
        let source = self.sources.source_of(main)?;
        let subs = requests(&source, &input.subs)?;
        let added = self.groups.add_sub_projects(main, &subs)?;
        Ok(created(main, &added, &subs))
    }
}

fn name_of(text: &str) -> Result<ProjectName, CodedError> {
    ProjectName::new(text.trim()).map_err(|_| CodedError::new(ErrorCode::ProjectNameInvalid))
}

/// The requests for the core: every sub project has the main source plus its folder.
fn requests(main: &ProjectSource, subs: &[SubInput]) -> Result<Vec<SubProjectRequest>, CodedError> {
    subs.iter()
        .map(|sub| {
            let path = checked_sub_path(&sub.path)?;
            Ok(SubProjectRequest {
                name: name_of(&sub.name)?,
                source: sub_source(main, &path)?,
                path,
            })
        })
        .collect()
}

/// The source of a sub project: the main folder plus the folder, or the very repository of the main
/// project (the folder then lies inside the shared clone).
fn sub_source(main: &ProjectSource, path: &RelativePath) -> Result<ProjectSource, CodedError> {
    match main {
        ProjectSource::Git { .. } => Ok(main.clone()),
        ProjectSource::Folder(root) => {
            let folder = Path::new(root.as_str()).join(
                path.as_str()
                    .split(PATH_SEPARATOR)
                    .collect::<std::path::PathBuf>(),
            );
            FolderPath::new(folder.to_string_lossy().into_owned())
                .map(ProjectSource::Folder)
                .map_err(|_| CodedError::new(ErrorCode::SubPathInvalid))
        }
    }
}

fn created(main: ProjectId, projects: &[Project], asked: &[SubProjectRequest]) -> Created {
    Created {
        main: main.get(),
        subs: projects
            .iter()
            .zip(asked)
            .map(|(project, request)| CreatedSub {
                project: project.id.get(),
                name: project.name.to_string(),
                path: request.path.to_string(),
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "groups_tests.rs"]
mod tests;
