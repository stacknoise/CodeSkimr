//! Which tools are off for a project (ADR 0295): the switches of the app and of the project, and
//! for the list also the older switches of the writing tools.

use std::collections::BTreeSet;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::mcp_tools::{ToolSwitchInputs, tools_off};
use codeskimr_application::ports::{AgentExplanationSettings, ToolSwitches};
use codeskimr_domain::{AgentWrite, ArchitectureWrite, ExplainAgentWrite, ProjectId};

use super::Tools;
use crate::consts::{
    TOOL_EDIT_ARCHITECTURE, TOOL_GET_INSTRUCTIONS, TOOL_SYNC_EXPLANATIONS, TOOL_WRITE_INSTRUCTION,
};
use crate::tool_groups::GROUPED_TOOLS;

/// What is off when the switches cannot be read: everything but the rules of the project, which an
/// agent needs.
pub(crate) fn nothing_but_the_rules() -> BTreeSet<&'static str> {
    GROUPED_TOOLS
        .iter()
        .map(|tool| tool.name)
        .filter(|name| *name != TOOL_GET_INSTRUCTIONS)
        .collect()
}

impl Tools {
    /// The tools that are off for the project a call names, or for the project of the server or of
    /// the address (`bound`) if it names none. A server without an own project and without an
    /// address that names one never offers a writing tool: the freedom
    /// to write belongs to one project (ADR 0295). A switch that cannot be read counts as off.
    /// With `with_older` the older switches of the writing tools hold their tools off too (for the
    /// list); a call still answers with the code of such a switch.
    pub(crate) fn tools_off_for(
        &self,
        (named, bound): (Option<u64>, Option<u64>),
        with_older: bool,
    ) -> BTreeSet<&'static str> {
        let project = named.or(bound).map(ProjectId::new).or(self.default_project);
        let owned = self.default_project.is_some() || bound.is_some();
        self.try_tools_off((project, owned), with_older)
            .unwrap_or_else(nothing_but_the_rules)
    }

    fn try_tools_off(
        &self,
        (project, owned): (Option<ProjectId>, bool),
        with_older: bool,
    ) -> Option<BTreeSet<&'static str>> {
        let app = self.tool_switches.app_switches().ok()?;
        let mut own = match project {
            Some(project) => self.tool_switches.project_switches(project).ok()?,
            None => ToolSwitches::new(),
        };
        let mut held_off = Vec::new();
        if let Some(project) = project {
            let older = self.older_switches(project)?;
            for (tool, on) in older {
                if on {
                    // A person switched the older setting on: that is the project's own "on".
                    own.entry(tool.to_owned()).or_insert(true);
                } else if with_older {
                    held_off.push(tool);
                }
            }
        }
        let inputs = ToolSwitchInputs {
            app: &app,
            project: &own,
            held_off: &held_off,
        };
        let mut off = tools_off(GROUPED_TOOLS, &inputs);
        if !owned {
            off.extend(
                GROUPED_TOOLS
                    .iter()
                    .filter(|tool| tool.group.writes())
                    .map(|tool| tool.name),
            );
        }
        off.remove(TOOL_GET_INSTRUCTIONS);
        Some(off)
    }

    /// Each writing tool with the state of its own setting (ADR 0188, 0153, 0292): `true` if a
    /// person switched it on. `None` if one cannot be read.
    fn older_switches(&self, project: ProjectId) -> Option<Vec<(&'static str, bool)>> {
        older_switch_states(
            (self.architecture_edits(), self.instructions()),
            self.explain_settings(),
            project,
        )
        .ok()
    }
}

/// Each writing tool with the state of its older setting: `true` if a person switched it on.
///
/// # Errors
/// A coded failure if one of the settings cannot be read.
pub fn older_switch_states(
    (architecture, instructions): (&ArchitectureEdits, &InstructionService),
    explaining: &dyn AgentExplanationSettings,
    project: ProjectId,
) -> Result<Vec<(&'static str, bool)>, CodedError> {
    Ok(vec![
        (
            TOOL_EDIT_ARCHITECTURE,
            architecture.mode(project)? != ArchitectureWrite::Off,
        ),
        (
            TOOL_WRITE_INSTRUCTION,
            instructions.agent_write(project)? != AgentWrite::Off,
        ),
        (
            TOOL_SYNC_EXPLANATIONS,
            explaining.explain_agent_write(project)? != ExplainAgentWrite::Off,
        ),
    ])
}
