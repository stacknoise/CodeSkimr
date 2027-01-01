//! The desk of the plans of agents (ADR 0317), built the same way for the commands of the
//! interface and for the MCP tools.

use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::review::ReviewReaders;
use codeskimr_application::work_plan::{PlanLimits, WorkPlanDesk};
use codeskimr_parsing::Blake3Digest;
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::screens_wiring::copy_limits;

/// A count from a setting as a size; a count that does not fit is as large as can be.
fn size(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// The desk over the store, with the limits of the settings `work.plan_*` and `work.copy_*`.
#[must_use]
pub fn plan_desk(store: &Arc<SqliteStore>, config: &Config) -> Arc<WorkPlanDesk> {
    let work = &config.work;
    Arc::new(WorkPlanDesk {
        works: store.clone(),
        signals: store.clone(),
        plans: store.clone(),
        clock: Arc::new(SystemClock),
        reviews: ReviewReaders::over(store, Arc::new(Blake3Digest)),
        objections: store.clone(),
        limits: PlanLimits {
            chars: size(work.plan_chars),
            writes_per_hour: work.plan_writes_per_hour,
        },
        copy: copy_limits(work),
    })
}
