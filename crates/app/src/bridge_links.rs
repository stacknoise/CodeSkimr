//! The bridges of a project for the doors that are not the screen: the project file says which
//! rules there are, the store says which symbols they link (ADR 0126).

use std::sync::Arc;

use codeskimr_application::bridges::{BridgeIndex, BridgeLinks, BridgeView};
use codeskimr_application::config::{Bridges, PROJECT_CONFIG_FILE};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::BridgeSymbols;
use codeskimr_domain::{Project, SnapshotId};

use crate::project_file::read_project_file;
use crate::project_roots::ProjectRoots;
use crate::rules_check::config_of;

/// Reads the rules of the project file and keeps the links of the newest snapshots in memory.
pub(crate) struct StoredBridges {
    index: BridgeIndex,
    roots: ProjectRoots,
}

impl StoredBridges {
    /// Links over the symbols that `symbols` reads, with the project files found by `roots`.
    pub(crate) fn new(symbols: Arc<dyn BridgeSymbols>, roots: ProjectRoots) -> Self {
        Self {
            index: BridgeIndex::new(symbols),
            roots,
        }
    }
}

impl BridgeLinks for StoredBridges {
    fn rules(&self, project: &Project) -> Result<Bridges, CodedError> {
        let text = read_project_file(&self.roots.file_dir(project).join(PROJECT_CONFIG_FILE))?;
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
