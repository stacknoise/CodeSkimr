//! One service per store: a service that counts something (a rate of writes) must be shared by
//! the commands of the UI and the MCP tools of the same process.

use std::sync::{Arc, Mutex, OnceLock, Weak};

use codeskimr_storage::SqliteStore;

/// A store and the service built over it.
type Entry<T> = (Weak<SqliteStore>, Arc<T>);

/// The services of one kind built so far. A store that is gone takes its entry away at the next
/// call.
pub struct PerStore<T>(OnceLock<Mutex<Vec<Entry<T>>>>);

impl<T> PerStore<T> {
    /// An empty list, for a `static`.
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }

    /// The service of `store`: the same one for every call with the same store; `build` makes it
    /// the first time.
    pub fn of(&self, store: &Arc<SqliteStore>, build: impl FnOnce() -> T) -> Arc<T> {
        let list = self.0.get_or_init(|| Mutex::new(Vec::new()));
        let mut entries = list
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        entries.retain(|(owner, _)| owner.strong_count() > 0);
        let wanted = Arc::downgrade(store);
        if let Some((_, found)) = entries.iter().find(|(owner, _)| owner.ptr_eq(&wanted)) {
            return Arc::clone(found);
        }
        let service = Arc::new(build());
        entries.push((wanted, Arc::clone(&service)));
        service
    }
}
