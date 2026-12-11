//! The one `ArchitectureEdits` of a store (ADR 0188): the limit of writes is counted in the
//! service, so the commands of the UI and the MCP tool of the same process must share it.

use std::sync::{Arc, Mutex, OnceLock, Weak};

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_storage::SqliteStore;

use crate::ui_commands::ProjectFiles;

/// A store and the service built over it.
type Entry = (Weak<SqliteStore>, Arc<ArchitectureEdits>);

/// The services built so far; a store that is gone takes its entry away at the next call.
fn services() -> &'static Mutex<Vec<Entry>> {
    static SERVICES: OnceLock<Mutex<Vec<Entry>>> = OnceLock::new();
    SERVICES.get_or_init(|| Mutex::new(Vec::new()))
}

/// The service of `store`; the same one for every call with the same store.
pub fn architecture_edits(store: &Arc<SqliteStore>) -> Arc<ArchitectureEdits> {
    let mut entries = services()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    entries.retain(|(owner, _)| owner.strong_count() > 0);
    let wanted = Arc::downgrade(store);
    if let Some((_, found)) = entries.iter().find(|(owner, _)| owner.ptr_eq(&wanted)) {
        return Arc::clone(found);
    }
    let service = Arc::new(ArchitectureEdits::new(
        store.clone(),
        Arc::new(ProjectFiles::new(store.clone())),
    ));
    entries.push((wanted, Arc::clone(&service)));
    service
}
