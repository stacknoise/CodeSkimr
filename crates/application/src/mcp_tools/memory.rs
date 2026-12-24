//! The switches of the tools in memory, for the tests of the crates that use them
//! (`test-doubles`). The app and each project are kept apart.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::error::CodedError;
use crate::ports::{McpToolSettings, ToolSwitches};

#[derive(Default)]
struct State {
    app: ToolSwitches,
    projects: HashMap<ProjectId, ToolSwitches>,
    unreadable: bool,
}

/// The switches in memory.
#[derive(Default)]
pub struct MemoryToolSwitches {
    state: Mutex<State>,
}

impl MemoryToolSwitches {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes every read fail, as a catalog that cannot be read does.
    pub fn make_unreadable(&self) {
        self.state().unreadable = true;
    }

    fn readable(&self) -> Result<MutexGuard<'_, State>, CodedError> {
        let state = self.state();
        if state.unreadable {
            Err(CodedError::new(ErrorCode::DatabaseFailed))
        } else {
            Ok(state)
        }
    }
}

impl McpToolSettings for MemoryToolSwitches {
    fn app_switches(&self) -> Result<ToolSwitches, CodedError> {
        Ok(self.readable()?.app.clone())
    }

    fn set_app_switch(&self, tool: &str, on: bool) -> Result<(), CodedError> {
        self.state().app.insert(tool.to_owned(), on);
        Ok(())
    }

    fn project_switches(&self, project: ProjectId) -> Result<ToolSwitches, CodedError> {
        Ok(self
            .readable()?
            .projects
            .get(&project)
            .cloned()
            .unwrap_or_default())
    }

    fn set_project_switch(
        &self,
        project: ProjectId,
        tool: &str,
        on: bool,
    ) -> Result<(), CodedError> {
        self.state()
            .projects
            .entry(project)
            .or_default()
            .insert(tool.to_owned(), on);
        Ok(())
    }

    fn reset_project_switches(&self, project: ProjectId) -> Result<(), CodedError> {
        self.state().projects.remove(&project);
        Ok(())
    }
}
