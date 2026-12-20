//! `editor.file_overview`: the symbols of one file with the numbers of the `CodeLens` and the hash of
//! the file as the scan read it (ADR 0261, decisions 2 and 6).

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use super::lens::{Lens, SymbolOut};
use super::{EditorQueryPorts, Header};
use crate::consts::{
    EDITOR_FILE_OVERVIEW, EDITOR_FILE_OVERVIEW_DESCRIPTION, EDITOR_FILE_OVERVIEW_TITLE,
    EDITOR_LENS_DEEP_MAX, EDITOR_QUERY_SCHEMA,
};

/// The input of `editor.file_overview` and `editor.file_findings`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileInput {
    /// Id of the project, from `editor.projects`.
    pub project: u64,
    /// The path of the file relative to the root of the working copy.
    pub path: String,
}

/// The answer of `editor.file_overview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverviewOut {
    /// `schema`, `stale` and `preliminary`.
    #[serde(flatten)]
    pub header: Header,
    /// Id of the project.
    pub project: u64,
    /// Id of the newest snapshot.
    pub snapshot: u64,
    /// The commit of the newest scan, if the source is a Git repository.
    pub commit: Option<String>,
    /// When the newest scan was taken, in seconds since 1970.
    pub scanned_at: i64,
    /// The path as the call named it.
    pub path: String,
    /// The BLAKE3 hash of the file as the scan read it.
    pub file_hash: String,
    /// The symbols of the file in the order of their start.
    pub symbols: Vec<SymbolOut>,
}

/// Lists the symbols of one file with the numbers of their `CodeLens`.
pub struct EditorFileOverview {
    /// What the command reads.
    pub ports: Arc<EditorQueryPorts>,
}

impl Command for EditorFileOverview {
    type Input = FileInput;
    type Output = OverviewOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EDITOR_FILE_OVERVIEW),
        title_key: EDITOR_FILE_OVERVIEW_TITLE,
        description_key: EDITOR_FILE_OVERVIEW_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };
    const EDITOR_KEY: bool = true;

    /// # Errors
    /// `EDT-101` for a path that is not plain, `EDT-203` if the newest scan holds no such file,
    /// `PRJ-201` for an unknown project, `MCP-203` before the first scan.
    fn execute(&self, request: Request<'_, Self>) -> Result<OverviewOut, CodedError> {
        let ports = &self.ports;
        let file = ports.scanned_file(request.input.project, &request.input.path)?;
        let rows = ports.file_rows(file.snapshot.id, &file.path)?;
        let lens = Lens::new(ports, file.project.clone(), file.snapshot.id)?;
        let symbols = rows
            .iter()
            .enumerate()
            .map(|(at, (symbol, fact))| {
                lens.symbol((symbol, fact.as_ref()), at < EDITOR_LENS_DEEP_MAX)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(OverviewOut {
            header: Header {
                schema: EDITOR_QUERY_SCHEMA,
                stale: ports.stale(file.project.id),
                preliminary: symbols.iter().any(|symbol| symbol.uses_presumed > 0),
            },
            project: file.project.id.get(),
            snapshot: file.snapshot.id.get(),
            commit: file.snapshot.commit.as_ref().map(ToString::to_string),
            scanned_at: file.snapshot.created.0,
            path: request.input.path.clone(),
            file_hash: file.hash,
            symbols,
        })
    }
}
