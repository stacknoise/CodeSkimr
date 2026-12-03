//! `instructions.for_place` (ADR 0153, package 5): what applies to one place of the project, for
//! the panel of the explorer. The selection is the one of `get_instructions` for agents (the
//! scope covers the place, the most specific first); a person sees the approved text for all agents
//! and the own text of a person, and proposals are only counted.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{Permission, Place};
use serde::{Deserialize, Serialize};

use super::consts::{
    INSTRUCTIONS_FOR_PLACE, INSTRUCTIONS_FOR_PLACE_DESCRIPTION, INSTRUCTIONS_FOR_PLACE_TITLE,
    INSTRUCTIONS_SCHEMA,
};
use super::instructions::{InstructionPorts, descriptor};
use super::instructions_wire::InstructionOut;

/// The input of `instructions.for_place`: the parts of the place that are known.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceInput {
    /// Id of the project.
    pub project: u64,
    /// The qualified name of a symbol.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The name of a module.
    #[serde(default)]
    pub module: Option<String>,
    /// A path of the project, with `/`.
    #[serde(default)]
    pub path: Option<String>,
}

/// The answer of `instructions.for_place`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceOut {
    /// The version of this answer.
    pub schema: u32,
    /// What applies here, with the text, the most specific scope first.
    pub instructions: Vec<InstructionOut>,
    /// How many proposals wait that would apply here; a person decides on the page of the
    /// instructions.
    pub proposals: usize,
}

/// Shows the instructions that apply to one place.
pub struct InstructionsForPlace {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsForPlace {
    type Input = PlaceInput;
    type Output = PlaceOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        INSTRUCTIONS_FOR_PLACE,
        (
            INSTRUCTIONS_FOR_PLACE_TITLE,
            INSTRUCTIONS_FOR_PLACE_DESCRIPTION,
        ),
        Permission::Read,
    );
    const TOKEN_REQUIRED: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<PlaceOut, CodedError> {
        let input = &request.input;
        let project = self.ports.project(input.project)?;
        let place = Place {
            symbol: input.symbol.as_deref(),
            module: input.module.as_deref(),
            path: input.path.as_deref(),
        };
        let found = self.ports.service.for_place(project, &place)?;
        Ok(PlaceOut {
            schema: INSTRUCTIONS_SCHEMA,
            instructions: found
                .documents
                .iter()
                .map(|one| InstructionOut::of(one, true, 0))
                .collect(),
            proposals: found.proposals,
        })
    }
}
