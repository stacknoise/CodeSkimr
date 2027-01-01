//! The jobs that run in the background of the app and appear in the list of background processes
//! (ADR 0123): the deletion of old snapshots after a scan (ADR 0179) and the reading of the Git
//! history of a project (ADR 0263). One place that sets them up keeps the composition root of
//! the UI commands (ADR 0213) from growing.

use std::sync::Arc;

use codeskimr_application::activity::Activity;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_screens::git_history_blame::{BlameState, GitBlamePorts};
use codeskimr_screens::git_history_import::GitImportPorts;
use codeskimr_screens::git_history_knowledge::GitKnowledgePorts;
use codeskimr_screens::graph_possible_cycles::PossibleCyclesPorts;
use codeskimr_screens::rules_possible::RulesPossiblePorts;
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::git_history_reader::FolderHistory;
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::rules_check::StoredRules;

/// Lets the store show its sweeps in `activity` and registers the commands of the Git history
/// that read the repository, and the list of possible violations of the rules (issue 1889),
/// which stands here so that the composition root of the UI commands does not grow.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub(crate) fn register(
    registry: &mut Registry,
    (store, locations): (&Arc<SqliteStore>, &Locations),
    activity: &Activity,
) -> Result<(), CodedError> {
    crate::sweep_jobs::show_sweeps(store, activity.clone());
    crate::project_files_sweep::sweep_orphan_project_files(store.as_ref(), locations);
    let reader = Arc::new(FolderHistory::new(
        store.clone(),
        ProjectRoots::new(locations).with_groups(store.clone()),
    ));
    register_possible(registry, (store, locations))?;
    let state = Arc::new(BlameState::default());
    codeskimr_screens::register_git_blame(
        registry,
        Arc::new(GitBlamePorts {
            projects: store.clone(),
            store: store.clone(),
            reader: reader.clone(),
            clock: Arc::new(SystemClock),
            state: Arc::clone(&state),
        }),
    )?;
    register_reading(registry, (store, activity), (reader, state))
}

/// Registers the two lists of what is only possible: the violations of the rules (issue 1889)
/// and the cycles among the modules (issue 1856).
fn register_possible(
    registry: &mut Registry,
    (store, locations): (&Arc<SqliteStore>, &Locations),
) -> Result<(), CodedError> {
    codeskimr_screens::register_graph_possible_cycles(
        registry,
        Arc::new(PossibleCyclesPorts {
            projects: store.clone(),
            index: store.clone(),
        }),
    )?;
    codeskimr_screens::register_rules_possible(
        registry,
        Arc::new(RulesPossiblePorts {
            projects: store.clone(),
            index: store.clone(),
            checks: Arc::new(StoredRules::new(
                store.clone(),
                ProjectRoots::new(locations).with_groups(store.clone()),
            )),
        }),
    )
}

/// Registers the two commands that read the history into the database and the blame sums.
fn register_reading(
    registry: &mut Registry,
    (store, activity): (&Arc<SqliteStore>, &Activity),
    (reader, state): (Arc<FolderHistory>, Arc<BlameState>),
) -> Result<(), CodedError> {
    codeskimr_screens::register_git_import(
        registry,
        Arc::new(GitImportPorts {
            projects: store.clone(),
            store: store.clone(),
            reader: reader.clone(),
            activity: activity.clone(),
            clock: Arc::new(SystemClock),
            running: Arc::default(),
        }),
    )?;
    codeskimr_screens::register_git_knowledge(
        registry,
        Arc::new(GitKnowledgePorts {
            projects: store.clone(),
            store: store.clone(),
            reader,
            index: store.clone(),
            activity: activity.clone(),
            clock: Arc::new(SystemClock),
            running: Arc::default(),
            state,
        }),
    )
}
