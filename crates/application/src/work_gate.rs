//! Who may poll now (ADR 0315): a project is polled by one call at a time, and a machine runs
//! only `work.machine_polls_parallel` polls at once.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use codeskimr_domain::ProjectId;

/// The gate in front of the polls of a machine. Clones share the same state.
#[derive(Debug, Clone)]
pub struct PollGate {
    busy: Arc<Mutex<HashSet<ProjectId>>>,
    parallel: usize,
}

/// The right to poll one project; the project is free again when the pass is dropped.
#[derive(Debug)]
pub struct GatePass {
    busy: Arc<Mutex<HashSet<ProjectId>>>,
    project: ProjectId,
}

impl PollGate {
    /// A gate that lets `parallel` projects be polled at the same time.
    #[must_use]
    pub fn new(parallel: u32) -> Self {
        Self {
            busy: Arc::default(),
            parallel: usize::try_from(parallel).unwrap_or(usize::MAX),
        }
    }

    /// The pass for `project`, or nothing if it is polled right now or the machine is at its
    /// limit. A gate that cannot be read lets nobody in.
    #[must_use]
    pub fn enter(&self, project: ProjectId) -> Option<GatePass> {
        let mut busy = self.busy.lock().ok()?;
        if busy.len() >= self.parallel || !busy.insert(project) {
            return None;
        }
        Some(GatePass {
            busy: Arc::clone(&self.busy),
            project,
        })
    }
}

impl Drop for GatePass {
    fn drop(&mut self) {
        if let Ok(mut busy) = self.busy.lock() {
            busy.remove(&self.project);
        }
    }
}

#[cfg(test)]
#[path = "work_gate_tests.rs"]
mod tests;
