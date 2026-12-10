//! `codeskimr instructions list|get` (ADR 0153): the two read commands of the registry run as the
//! local owner. Writing, approving and the setting belong to the UI, so the console has no
//! command for them (ADR 0092, exception of ADR 0153).

use codeskimr_application::error::CodedError;
use codeskimr_cli::{ById, InstructionsAction, ListInstructions};
use codeskimr_codes::i18n::{CLI_INSTRUCTION_LINE, CLI_INSTRUCTION_NONE, CLI_INSTRUCTION_PROPOSAL};
use codeskimr_i18n::{FluentArgs, FluentValue};

use crate::annotations_cli::{Session, Surroundings, printable, printed, say};
use crate::consts::{CLI_LINE_BREAK, CLI_SCOPE_SEPARATOR, instruction_arg};
use crate::ui_commands::{
    GetInput, GetOut, InstructionListInput, InstructionListOut, InstructionOut, InstructionsGet,
    InstructionsList, instruction_ports, register_instructions,
};

/// Opens the session for `project` with the commands of the instructions.
fn session(project: &str, around: &Surroundings<'_>) -> Result<Session, CodedError> {
    Session::open_with(project, around, |registry, store, _config| {
        register_instructions(registry, &instruction_ports(store))
    })
}

/// The scope as one text: its kind, and its name unless it is the project.
fn scope_text(instruction: &InstructionOut) -> String {
    let scope = &instruction.scope;
    if scope.name.is_empty() {
        scope.kind.to_owned()
    } else {
        [scope.kind, scope.name.as_str()].join(CLI_SCOPE_SEPARATOR)
    }
}

fn instruction_line(
    around: &Surroundings<'_>,
    instruction: &InstructionOut,
) -> Result<String, CodedError> {
    let mut args = FluentArgs::new();
    args.set(instruction_arg::ID, FluentValue::from(instruction.id));
    args.set(instruction_arg::STATUS, instruction.status);
    args.set(instruction_arg::ORIGIN, instruction.origin);
    args.set(instruction_arg::VISIBILITY, instruction.visibility);
    args.set(instruction_arg::TITLE, instruction.title.clone());
    args.set(instruction_arg::SCOPE, scope_text(instruction));
    say(around, CLI_INSTRUCTION_LINE, &args)
}

fn list_text(listed: &InstructionListOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    if listed.instructions.is_empty() {
        return say(around, CLI_INSTRUCTION_NONE, &FluentArgs::new());
    }
    let lines = listed
        .instructions
        .iter()
        .map(|instruction| instruction_line(around, instruction))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(lines.join(CLI_LINE_BREAK))
}

fn proposal_lines(shown: &GetOut, around: &Surroundings<'_>) -> Result<Vec<String>, CodedError> {
    let mut lines = Vec::new();
    for proposal in &shown.proposals {
        let mut args = FluentArgs::new();
        args.set(instruction_arg::ID, FluentValue::from(proposal.id));
        args.set(instruction_arg::AUTHOR, proposal.author_name.clone());
        args.set(instruction_arg::TITLE, proposal.title.clone());
        lines.push(say(around, CLI_INSTRUCTION_PROPOSAL, &args)?);
        lines.push(printable(&proposal.text));
    }
    Ok(lines)
}

fn get_text(shown: &GetOut, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let mut lines = vec![instruction_line(around, &shown.instruction)?];
    lines.extend(shown.instruction.text.iter().map(|text| printable(text)));
    lines.extend(proposal_lines(shown, around)?);
    Ok(lines.join(CLI_LINE_BREAK))
}

fn list_instructions(
    list: &ListInstructions,
    around: &Surroundings<'_>,
) -> Result<String, CodedError> {
    let session = session(&list.project, around)?;
    let listed = session.run::<InstructionsList>(InstructionListInput {
        project: session.project,
        status: None,
        origin: None,
        scope: None,
    })?;
    printed(&listed, list.json, || list_text(&listed, around))
}

fn get_instruction(get: &ById, around: &Surroundings<'_>) -> Result<String, CodedError> {
    let session = session(&get.project, around)?;
    let shown = session.run::<InstructionsGet>(GetInput {
        project: session.project,
        id: get.id,
    })?;
    printed(&shown, get.json, || get_text(&shown, around))
}

/// Runs `codeskimr instructions ...` and returns what to print.
///
/// # Errors
/// The code of the command that failed, `PRJ-201` for an unknown project, `INS-201` for an
/// unknown instruction, `I18N-201` for a missing text.
pub fn run_instructions(
    action: &InstructionsAction,
    around: &Surroundings<'_>,
) -> Result<String, CodedError> {
    match action {
        InstructionsAction::List(list) => list_instructions(list, around),
        InstructionsAction::Get(get) => get_instruction(get, around),
    }
}
