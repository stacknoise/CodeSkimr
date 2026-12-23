//! `editor.projects`: the projects, so that an editor finds the one of its working copy (ADR 0261,
//! decisions 2 and 5). It names no path of the data folder and none of the clone.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ProjectOverview;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::Serialize;

use super::{EditorQueryPorts, Header};
use crate::consts::{
    EDITOR_PROJECTS, EDITOR_PROJECTS_DESCRIPTION, EDITOR_PROJECTS_TITLE, EDITOR_QUERY_SCHEMA,
    SOURCE_KIND_FOLDER,
};
use crate::project_source::source_parts;

/// One project as the editor needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditorProject {
    /// Id of the project.
    pub id: u64,
    /// Display name.
    pub name: String,
    /// `folder` or `git`.
    pub kind: &'static str,
    /// The normalised remote address of a Git project: no scheme, credentials, port or `.git`,
    /// lower case. `null` for a folder project.
    pub remote: Option<String>,
    /// The branch a Git project scans.
    pub branch: Option<String>,
    /// The folder of a folder project, the same value as `projects.list` gives.
    pub folder: Option<String>,
    /// The folder of a sub project below the root of its working copy.
    pub sub_path: Option<String>,
    /// The commit of the newest scan, if the source is a Git repository.
    pub commit: Option<String>,
    /// When the newest scan was taken, in seconds since 1970; `null` before the first scan.
    pub scanned_at: Option<i64>,
    /// Whether the folder changed since the scan; `null` if that cannot be told.
    pub stale: Option<bool>,
}

/// The answer of `editor.projects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectsOut {
    /// `schema`, `stale` (whether any project is stale) and `preliminary`.
    #[serde(flatten)]
    pub header: Header,
    /// The projects that hold code: a main project is only a bracket and is left out.
    pub projects: Vec<EditorProject>,
}

/// Lists the projects for an editor.
pub struct EditorProjects {
    /// What the command reads.
    pub ports: Arc<EditorQueryPorts>,
}

impl EditorQueryPorts {
    /// One project of the list, `None` for a main project and a project that is being removed.
    fn editor_project(
        &self,
        overview: &ProjectOverview,
    ) -> Result<Option<EditorProject>, CodedError> {
        let project = &overview.project;
        if overview.removing || !self.groups.sub_projects(project.id)?.is_empty() {
            return Ok(None);
        }
        let parts = source_parts(&project.source);
        let scanned = overview.latest.as_ref();
        let folder = (parts.kind == SOURCE_KIND_FOLDER).then_some(parts.location);
        let stale = scanned
            .filter(|_| folder.is_some())
            .and_then(|_| self.stale(project.id));
        Ok(Some(EditorProject {
            id: project.id.get(),
            name: project.name.to_string(),
            kind: parts.kind,
            remote: parts.remote,
            branch: parts.branch,
            folder,
            sub_path: self
                .groups
                .placement(project.id)?
                .map(|placement| placement.path.to_string()),
            commit: scanned
                .and_then(|snapshot| snapshot.commit.as_ref())
                .map(ToString::to_string),
            scanned_at: scanned.map(|snapshot| snapshot.created.0),
            stale,
        }))
    }
}

/// Whether any project is stale: `true` if one is, `false` if all that can be told are current,
/// `null` if none can be told.
fn any_stale(projects: &[EditorProject]) -> Option<bool> {
    projects.iter().filter_map(|project| project.stale).max()
}

impl Command for EditorProjects {
    type Input = ();
    type Output = ProjectsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EDITOR_PROJECTS),
        title_key: EDITOR_PROJECTS_TITLE,
        description_key: EDITOR_PROJECTS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };
    const EDITOR_KEY: bool = true;

    /// # Errors
    /// A failure of the storage.
    fn execute(&self, _request: Request<'_, Self>) -> Result<ProjectsOut, CodedError> {
        let mut projects = Vec::new();
        for overview in self.ports.catalog.overviews()? {
            projects.extend(self.ports.editor_project(&overview)?);
        }
        Ok(ProjectsOut {
            header: Header {
                schema: EDITOR_QUERY_SCHEMA,
                stale: any_stale(&projects),
                preliminary: false,
            },
            projects,
        })
    }
}
