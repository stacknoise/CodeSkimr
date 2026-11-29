//! The bridges of a project for the doors that are not the screen: the project file says which
//! rules there are, the store says which symbols they link (ADR 0126).

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::bridges::{BridgeIndex, BridgeLinks, BridgeView};
use codeskimr_application::config::{Bridges, PROJECT_CONFIG_FILE};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::BridgeSymbols;
use codeskimr_domain::{Project, ProjectSource, SnapshotId};

use crate::project_file::read_project_file;
use crate::rules_check::config_of;

/// Reads the rules of the project file and keeps the links of the newest snapshots in memory.
pub(crate) struct StoredBridges {
    index: BridgeIndex,
}

impl StoredBridges {
    /// Links over the symbols that `symbols` reads.
    pub(crate) fn new(symbols: Arc<dyn BridgeSymbols>) -> Self {
        Self {
            index: BridgeIndex::new(symbols),
        }
    }
}

impl BridgeLinks for StoredBridges {
    fn rules(&self, project: &Project) -> Result<Bridges, CodedError> {
        // A Git project has no project folder and so no rules: the defaults say none.
        let text = match &project.source {
            ProjectSource::Folder(folder) => {
                read_project_file(&Path::new(folder.as_str()).join(PROJECT_CONFIG_FILE))?
            }
            ProjectSource::Git { .. } => String::new(),
        };
        Ok(config_of(&text)?.bridges)
    }

    fn view(&self, project: &Project, snapshot: SnapshotId) -> Result<BridgeView, CodedError> {
        self.judged(&self.rules(project)?, snapshot)
    }

    fn judged(&self, bridges: &Bridges, snapshot: SnapshotId) -> Result<BridgeView, CodedError> {
        let outcomes = self.index.outcomes(snapshot, bridges)?;
        Ok(BridgeView {
            bridges: bridges.clone(),
            outcomes,
        })
    }
}
