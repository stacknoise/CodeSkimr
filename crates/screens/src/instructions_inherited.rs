//! The command `instructions.inherited` (ADR 0269): what a project hands to its sub projects and
//! what a sub project inherits, for the page "Instructions". The list of the project itself is
//! `instructions.list`; this command adds the texts of the main project that the page shows
//! read-only, and says whether the project is a main project.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Instruction, Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    INSTRUCTIONS_INHERITED, INSTRUCTIONS_INHERITED_DESCRIPTION, INSTRUCTIONS_INHERITED_SCHEMA,
    INSTRUCTIONS_INHERITED_TITLE,
};

/// The input of `instructions.inherited`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InheritedInput {
    /// Id of the project.
    pub project: u64,
}

/// A text of the main project that the sub projects inherit. Title, author and approver are data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InheritedText {
    /// The id inside the main project.
    pub id: u64,
    /// The title.
    pub title: String,
    /// The text.
    pub text: String,
    /// The person who wrote or approved it.
    pub approved_by: Option<String>,
    /// When it was last changed, in milliseconds since the Unix epoch.
    pub updated: i64,
}

/// The main project that a sub project inherits from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InheritedFrom {
    /// Id of the main project.
    pub project: u64,
    /// Its name.
    pub name: String,
    /// The texts for all sub projects, the oldest first.
    pub texts: Vec<InheritedText>,
}

/// The answer of `instructions.inherited`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InheritedOut {
    /// The version of this answer.
    pub schema: u32,
    /// Whether the project is a main project: its texts for all sub projects reach them.
    pub main: bool,
    /// What the project inherits; left out for a project without a main project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inherited: Option<InheritedFrom>,
}

/// Shows what a project inherits and whether it is a main project.
pub struct InstructionsInherited {
    pub(super) service: Arc<InstructionService>,
    pub(super) projects: Arc<dyn ProjectRepository>,
}

fn text_of(found: &Instruction) -> InheritedText {
    InheritedText {
        id: found.id.get(),
        title: found.content.title.clone(),
        text: found.content.body.clone(),
        approved_by: found.approved_by.clone(),
        updated: found.updated.0,
    }
}

impl InstructionsInherited {
    fn main_texts(&self, project: ProjectId) -> Result<Option<InheritedFrom>, CodedError> {
        let Some((main, texts)) = self.service.inherited_for_person(project)? else {
            return Ok(None);
        };
        Ok(Some(InheritedFrom {
            project: main.get(),
            name: self.projects.project(main)?.name.as_str().to_owned(),
            texts: texts.iter().map(text_of).collect(),
        }))
    }
}

impl Command for InstructionsInherited {
    type Input = InheritedInput;
    type Output = InheritedOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(INSTRUCTIONS_INHERITED),
        title_key: INSTRUCTIONS_INHERITED_TITLE,
        description_key: INSTRUCTIONS_INHERITED_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `PRJ-201` for an unknown project, `AUTH-401`, or a coded failure of the store.
    fn execute(&self, request: Request<'_, Self>) -> Result<InheritedOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.projects.project(project)?;
        Ok(InheritedOut {
            schema: INSTRUCTIONS_INHERITED_SCHEMA,
            main: self.service.has_sub_projects(project)?,
            inherited: self.main_texts(project)?,
        })
    }
}
