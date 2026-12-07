//! The command behind the file level of the dependency matrix and of the bundled view (ADR 0193,
//! point 7): the files with the most references, each with its module and layer, and the
//! dependencies between them with the marks for the layering and for rings.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::file_report::{FileReport, FileScope, file_report};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use super::consts::{GRAPH_FILES, GRAPH_FILES_DESCRIPTION, GRAPH_FILES_TITLE};
use super::graph::{GraphPorts, newest};

/// The input of `graph.files`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FilesInput {
    /// Id of the project.
    pub project: u64,
    /// The depth the modules of the files are merged to; zero (or left out) keeps all.
    #[serde(default)]
    pub depth: u32,
}

/// The answer of `graph.files`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FilesOut {
    /// Id of the snapshot read, `None` before the first scan.
    pub snapshot: Option<u64>,
    /// The files, their dependencies and how many files were left out.
    #[serde(flatten)]
    pub report: FileReport,
}

/// Lists the files of a project with their dependencies.
pub struct GraphFiles {
    pub(super) ports: Arc<GraphPorts>,
}

impl Command for GraphFiles {
    type Input = FilesInput;
    type Output = FilesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(GRAPH_FILES),
        title_key: GRAPH_FILES_TITLE,
        description_key: GRAPH_FILES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<FilesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let Some((project, snapshot)) = newest(ports, request.input.project)? else {
            return Ok(FilesOut::default());
        };
        let scope = FileScope {
            layers: &project.layers,
            depth: usize::try_from(request.input.depth).unwrap_or_default(),
            max: usize::try_from(ports.look.max_files).unwrap_or(usize::MAX),
        };
        Ok(FilesOut {
            snapshot: Some(snapshot.id.get()),
            report: file_report(ports.references.as_ref(), snapshot.id, &scope)?,
        })
    }
}
