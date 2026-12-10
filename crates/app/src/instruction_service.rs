//! The one `InstructionService` of a store: the write rate (ADR 0153) is counted in the service,
//! so the commands of the UI and the MCP tools of the same process must share it.

use std::sync::{Arc, Mutex, OnceLock, Weak};

use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::TextRedactor;
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::redact::redact;

/// Masks secrets with the rules of the log (blueprint S-01).
pub struct AppRedactor;

impl TextRedactor for AppRedactor {
    fn redact(&self, text: &str) -> String {
        redact(text)
    }
}

/// A store and the service built over it.
type Entry = (Weak<SqliteStore>, Arc<InstructionService>);

/// The services built so far; a store that is gone takes its entry away at the next call.
fn services() -> &'static Mutex<Vec<Entry>> {
    static SERVICES: OnceLock<Mutex<Vec<Entry>>> = OnceLock::new();
    SERVICES.get_or_init(|| Mutex::new(Vec::new()))
}

/// The service of `store`; the same one for every call with the same store.
pub fn instruction_service(store: &Arc<SqliteStore>) -> Arc<InstructionService> {
    let mut entries = services()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    entries.retain(|(owner, _)| owner.strong_count() > 0);
    let wanted = Arc::downgrade(store);
    if let Some((_, found)) = entries.iter().find(|(owner, _)| owner.ptr_eq(&wanted)) {
        return Arc::clone(found);
    }
    let service = Arc::new(InstructionService::new(
        (store.clone(), store.clone()),
        Arc::new(AppRedactor),
        Arc::new(SystemClock),
    ));
    entries.push((wanted, Arc::clone(&service)));
    service
}
