//! The listing of all indexers for the settings: no project, only this machine.

use std::sync::Arc;

use codeskimr_domain::ToolReport;

use super::judge::{findings_of, status_once};
use super::view::ToolsView;
use crate::ports::{Clock, IndexRunner, IndexerSpec, IndexerStatus, ToolCatalog};

/// Checks the indexers of all language packs on this machine, without a project: what the
/// settings screen shows.
pub trait IndexerCheck: Send + Sync {
    /// Asks for the version of every indexer and of the toolchain it needs, where each was found
    /// and why one does not work. Starts version queries only, never project code (ADR 0033). A
    /// missing tool is a finding, never an error.
    fn check(&self) -> ToolsView;
}

/// The service behind [`IndexerCheck`].
pub struct IndexerOverview {
    catalog: Arc<dyn ToolCatalog>,
    runner: Arc<dyn IndexRunner>,
    clock: Arc<dyn Clock>,
}

impl IndexerOverview {
    /// Creates the service from the plans of the packs, the runner and the clock.
    #[must_use]
    pub fn new(
        catalog: Arc<dyn ToolCatalog>,
        runner: Arc<dyn IndexRunner>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            catalog,
            runner,
            clock,
        }
    }
}

impl IndexerOverview {
    /// Where the tool called `name` is found: the first indexer that names it knows how it is
    /// looked up (on the `PATH`, or as an npm package).
    fn locate(&self, specs: &[IndexerSpec], name: &str) -> Option<String> {
        specs.iter().find_map(|spec| {
            std::iter::once(&spec.indexer)
                .chain(&spec.toolchain)
                .find(|tool| tool.program == name)
                .and_then(|tool| self.runner.locate_tool(spec, tool))
        })
    }
}

impl IndexerCheck for IndexerOverview {
    fn check(&self) -> ToolsView {
        // Languages with the same indexer (TypeScript, JavaScript, TSX) share it: ask once.
        let mut asked: Vec<(IndexerSpec, IndexerStatus)> = Vec::new();
        let mut findings = Vec::new();
        let mut specs = Vec::new();
        for (language, plan) in self.catalog.plans() {
            let spec = plan.indexer;
            specs.push(spec.clone());
            let status = status_once(self.runner.as_ref(), &mut asked, &spec);
            findings.extend(findings_of(&language, &spec, &status, &[]));
        }
        let report = ToolReport {
            checked_at: self.clock.now(),
            findings,
        };
        let mut view = ToolsView::of(&report);
        for tool in &mut view.tools {
            tool.path = self.locate(&specs, &tool.tool);
        }
        view
    }
}
