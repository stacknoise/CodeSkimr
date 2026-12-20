//! The four read commands of the editor extension (ADR 0261, decision 2): `editor.projects`,
//! `editor.file_overview`, `editor.symbol_at` and `editor.file_findings`.
//!
//! They only read, need the right `read` and carry `EDITOR_KEY`, so a paired editor may call them
//! with its key. They answer from the stored scan and show no source. A line or column is zero-based,
//! like the position of both editors. Every answer carries `schema`, `stale` (whether the folder
//! changed since the scan, `null` if that cannot be told) and `preliminary` (whether a number rests
//! on a use that no level 2 check confirmed).

pub mod findings;
pub mod lens;
pub mod overview;
pub mod path;
pub mod projects;
pub mod symbol_at;

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AnnotationStore, CodeIndex, CodeStatistics, ProjectCatalog, ProjectFreshness, ProjectGroups,
    ProjectRepository, UsageIndex,
};
use codeskimr_application::test_reach::TestReach;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Project, ProjectId, RelativePath, Snapshot};
use serde::Serialize;

use self::findings::FileChecks;
use self::path::{editor_path, project_path};

/// What the four commands read.
pub struct EditorQueryPorts {
    /// The projects with their newest scan.
    pub catalog: Arc<dyn ProjectCatalog>,
    /// One project by its id.
    pub projects: Arc<dyn ProjectRepository>,
    /// Where a sub project lies below its main project.
    pub groups: Arc<dyn ProjectGroups>,
    /// The snapshots, files and symbols.
    pub index: Arc<dyn CodeIndex>,
    /// The usages and tests counted per symbol.
    pub statistics: Arc<dyn CodeStatistics>,
    /// The references, for the layers that use a symbol.
    pub usages: Arc<dyn UsageIndex>,
    /// The tests that reach a symbol.
    pub reach: Arc<TestReach>,
    /// The critical marks.
    pub annotations: Arc<dyn AnnotationStore>,
    /// Whether the folder of a project changed since the scan.
    pub freshness: Arc<dyn ProjectFreshness>,
    /// The check of one file against the conventions and the architecture rules.
    pub checks: Arc<dyn FileChecks>,
    /// `conventions.test_folders`, which the counted numbers depend on.
    pub test_names: Vec<String>,
    /// `ui.approximate_languages`.
    pub approximate: Vec<String>,
}

/// The three members that every answer starts with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Header {
    /// The version of the answer.
    pub schema: u32,
    /// Whether the folder changed since the scan; `null` if that cannot be told (a Git project).
    pub stale: Option<bool>,
    /// Whether a number rests on a use that is not checked.
    pub preliminary: bool,
}

/// A file of the newest scan that a call names.
pub(crate) struct ScannedFile {
    /// The project.
    pub project: Project,
    /// Its newest snapshot.
    pub snapshot: Snapshot,
    /// The path inside the project, which the snapshot knows the file by.
    pub path: RelativePath,
    /// The hash of the content as scanned.
    pub hash: String,
}

impl EditorQueryPorts {
    /// The project and its newest snapshot.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `MCP-203` before the first scan (and for a main project,
    /// which has no scan).
    pub(crate) fn newest(&self, project: u64) -> Result<(Project, Snapshot), CodedError> {
        let project = self.projects.project(ProjectId::new(project))?;
        let snapshot = self
            .index
            .latest_snapshot(project.id)?
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?;
        Ok((project, snapshot))
    }

    /// The file `path` (from the root of the working copy) in the newest scan of `project`.
    ///
    /// # Errors
    /// `EDT-101` for a path that is not plain, `EDT-203` if the scan holds no such file, and the
    /// errors of [`Self::newest`].
    pub(crate) fn scanned_file(&self, project: u64, path: &str) -> Result<ScannedFile, CodedError> {
        let wanted = editor_path(path)?;
        let (project, snapshot) = self.newest(project)?;
        let placement = self.groups.placement(project.id)?;
        let path = project_path(placement.as_ref(), &wanted)?;
        let hash = self
            .index
            .file_hash(snapshot.id, &path)?
            .ok_or_else(|| CodedError::new(ErrorCode::EditorFileNotFound))?;
        Ok(ScannedFile {
            project,
            snapshot,
            path,
            hash: hash.to_string(),
        })
    }

    /// Whether the folder of the project changed since its scan.
    pub(crate) fn stale(&self, project: ProjectId) -> Option<bool> {
        self.freshness.freshness(project, 0, true).stale
    }
}
