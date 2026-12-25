//! The wiring of the comparison of two scans (ADR 0097): the store is every port it reads.

use std::sync::Arc;

use codeskimr_application::bridge_uses::ProjectBridges;
use codeskimr_application::compare::{CompareLimits, ComparePorts, MetricRules, ScanComparer};
use codeskimr_application::config::Config;
use codeskimr_application::hotspot_rank::JudgedHotFiles;
use codeskimr_storage::SqliteStore;

use codeskimr_application::test_reach::TestReach;

use crate::bridge_links::StoredBridges;
use crate::project_roots::ProjectRoots;

/// The use case over `store`, with the limits of `compare.*` of the configuration.
pub(crate) fn comparer(
    store: &Arc<SqliteStore>,
    config: &Config,
    roots: ProjectRoots,
) -> ScanComparer {
    ScanComparer::new(
        ComparePorts {
            index: store.clone(),
            source: store.clone(),
            usages: store.clone(),
            annotations: store.clone(),
            bridges: Arc::new(ProjectBridges::new(
                store.clone(),
                Arc::new(StoredBridges::new(store.clone(), roots)),
            )),
            hot: Arc::new(JudgedHotFiles::new(
                store.clone(),
                config.metrics.cyclomatic_medium_max,
            )),
            reach: Arc::new(TestReach::new(store.clone(), config)),
            findings: store.clone(),
        },
        CompareLimits::from(&config.compare),
        MetricRules::from_config(config),
    )
}
