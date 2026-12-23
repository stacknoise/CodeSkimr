//! The one `InstructionService` of a store: the write rate (ADR 0153) is counted in the service,
//! so the commands of the UI and the MCP tools of the same process must share it.

use std::sync::Arc;

use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::TextRedactor;
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::redact::redact;
use crate::store_service::PerStore;

/// Masks secrets with the rules of the log (blueprint S-01).
pub struct AppRedactor;

impl TextRedactor for AppRedactor {
    fn redact(&self, text: &str) -> String {
        redact(text)
    }
}

/// The services built so far.
static SERVICES: PerStore<InstructionService> = PerStore::new();

/// The service of `store`; the same one for every call with the same store.
pub fn instruction_service(store: &Arc<SqliteStore>) -> Arc<InstructionService> {
    SERVICES.of(store, || {
        InstructionService::new(
            (store.clone(), store.clone()),
            Arc::new(AppRedactor),
            Arc::new(SystemClock),
        )
        .with_groups(store.clone())
    })
}
