//! `codeskimr agent-setup` (ADR 0248): the command `agent_setup.get` of the registry runs as the
//! local owner, and its answer is printed as text or, with `--json`, as the JSON the REST route
//! returns. Nothing is written: the person copies the texts.

use std::path::Path;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_cli::AgentSetupArgs;
use codeskimr_codes::ErrorCode;
use codeskimr_codes::i18n::{CLI_AGENT_SETUP_NOTE, CLI_AGENT_SETUP_PART};
use codeskimr_i18n::FluentArgs;
use codeskimr_screens::agent_setup::{AgentSetupGet, AgentSetupInput, AgentSetupOut};

use crate::annotations_cli::{Surroundings, say};
use crate::consts::{CLI_BLANK_LINE, CLI_LINE_BREAK, agent_setup_arg};
use crate::principal;

fn text_of(answer: &AgentSetupOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let mut blocks = Vec::new();
    for part in &answer.parts {
        let mut args = FluentArgs::new();
        args.set(agent_setup_arg::FILE, part.file);
        let head = say(around, CLI_AGENT_SETUP_PART, &args)?;
        blocks.push([head, part.content.clone()].join(CLI_LINE_BREAK));
    }
    blocks.push(say(around, CLI_AGENT_SETUP_NOTE, &FluentArgs::new())?);
    Ok(blocks.join(CLI_BLANK_LINE))
}

/// Prints the texts that set an agent up for the project in `--project` (default: the current
/// folder).
///
/// # Errors
/// `I18N-201` for a missing text, `APP-901` if the answer cannot be written as JSON.
pub fn run_agent_setup(
    args: &AgentSetupArgs,
    around: &Surroundings<'_>,
    current_dir: &Path,
) -> Result<String, CodedError> {
    let folder = args.project.as_deref().unwrap_or(current_dir);
    let mut registry = Registry::new();
    codeskimr_screens::register_agent_setup(&mut registry)?;
    let input = AgentSetupInput {
        folder: folder.to_string_lossy().into_owned(),
        core_tools: args.core_tools,
    };
    let answer = registry.execute::<AgentSetupGet>(&principal::resolve(), input)?;
    if args.json {
        return serde_json::to_string_pretty(&answer)
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError));
    }
    text_of(&answer, around)
}
