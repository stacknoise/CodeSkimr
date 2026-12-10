//! Where the runner gets its engine from. The engine program is looked for once per check or run,
//! with the folder that no program may come from (ADR 0138): the project of the run, which can
//! hold anything, or the data folder for a check that has no project.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::ports::{ContainerEngine, EngineFailure, EngineKind};

/// Makes the engine for one check or run.
pub trait EngineProvider: Send + Sync {
    /// The engine of `kind`, which never uses a program that lies inside `avoid`.
    ///
    /// # Errors
    /// [`EngineFailure::Unavailable`] if the engine program cannot be found or started.
    fn engine(
        &self,
        kind: EngineKind,
        avoid: &Path,
    ) -> Result<Arc<dyn ContainerEngine>, EngineFailure>;
}

/// A provider that always gives the same engine; for tests and for engines that need no search.
pub struct FixedEngine(pub Arc<dyn ContainerEngine>);

impl EngineProvider for FixedEngine {
    fn engine(
        &self,
        _kind: EngineKind,
        _avoid: &Path,
    ) -> Result<Arc<dyn ContainerEngine>, EngineFailure> {
        Ok(Arc::clone(&self.0))
    }
}
