//! The world of the timer of the work of agents in the running program (ADR 0315): the projects of
//! the catalog and the Git remotes behind their sources.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectCatalog, WorkRemote, WorkSignals};
use codeskimr_domain::{ProjectId, ProjectSource};
use codeskimr_source::{GitWorkRemote, SourceFetcher};
use codeskimr_storage::SqliteStore;

use crate::locations::Locations;
use crate::wiring::{ForRemotes, Secrets, base_fetcher};
use crate::work_timer::WorkWorld;

/// The catalog and the fetcher of the Git sources, with the credential of each project only.
pub(crate) struct AppWorld {
    catalog: Arc<SqliteStore>,
    fetcher: SourceFetcher<ForRemotes>,
}

impl AppWorld {
    /// The world over `catalog`; the clones live below the Git cache of `locations`.
    pub(crate) fn new(
        catalog: &Arc<SqliteStore>,
        (locations, secrets): (&Locations, &Arc<Secrets>),
    ) -> Self {
        Self {
            catalog: Arc::clone(catalog),
            fetcher: base_fetcher(locations, secrets),
        }
    }
}

impl WorkWorld for AppWorld {
    fn projects(&self) -> Result<Vec<(ProjectId, ProjectSource)>, CodedError> {
        Ok(self
            .catalog
            .overviews()?
            .into_iter()
            .filter(|overview| matches!(overview.project.source, ProjectSource::Git { .. }))
            // A switch that cannot be read counts as off (ADR 0316).
            .filter(|overview| follows(&*self.catalog, overview.project.id))
            .map(|overview| (overview.project.id, overview.project.source))
            .collect())
    }

    fn has_clone(&self, source: &ProjectSource) -> bool {
        self.fetcher.has_clone(source)
    }

    fn remote<'a>(&'a self, source: &'a ProjectSource) -> Box<dyn WorkRemote + 'a> {
        Box::new(GitWorkRemote::new(&self.fetcher, source))
    }
}

/// Whether the project switched the following of its branches on (ADR 0316). A switch that cannot
/// be read counts as off, so the remote is not asked.
fn follows(signals: &dyn WorkSignals, project: ProjectId) -> bool {
    signals.is_followed(project).unwrap_or(false)
}

#[cfg(test)]
#[path = "work_world_tests.rs"]
mod tests;
