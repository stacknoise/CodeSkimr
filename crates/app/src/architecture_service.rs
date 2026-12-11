//! The one `ArchitectureEdits` of a store (ADR 0188): the limit of writes is counted in the
//! service, so the commands of the UI and the MCP tool of the same process must share it.

use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_storage::SqliteStore;

use crate::store_service::PerStore;
use crate::ui_commands::ProjectFiles;

/// The services built so far.
static SERVICES: PerStore<ArchitectureEdits> = PerStore::new();

/// The service of `store`; the same one for every call with the same store.
pub fn architecture_edits(store: &Arc<SqliteStore>) -> Arc<ArchitectureEdits> {
    SERVICES.of(store, || {
        ArchitectureEdits::new(store.clone(), Arc::new(ProjectFiles::new(store.clone())))
    })
}
