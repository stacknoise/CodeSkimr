//! The `level2` command: definition, translation of its arguments and the texts around the
//! confirmation (ADR 0033, decisions 9 and 10).

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_LEVEL2_ENGINE, CLI_ARG_LEVEL2_FROM_UI, CLI_ARG_LEVEL2_PROJECT, CLI_ARG_LEVEL2_WITHDRAW,
    CLI_CMD_LEVEL2, CLI_CMD_LEVEL2_CONFIRM, CLI_CMD_LEVEL2_CONTAINER,
    CLI_CMD_LEVEL2_CONTAINER_ROOT, CLI_CMD_LEVEL2_REVOKE, CLI_LEVEL2_CONFIRMED,
    CLI_LEVEL2_CONTAINER_CHOSEN, CLI_LEVEL2_CONTAINER_FORGOTTEN, CLI_LEVEL2_DECLINED,
    CLI_LEVEL2_FROM_UI_NOTICE, CLI_LEVEL2_FROM_UI_WAIT, CLI_LEVEL2_PROMPT, CLI_LEVEL2_REVOKED,
    CLI_LEVEL2_ROOT_DECLINED, CLI_LEVEL2_ROOT_PROMPT, CLI_LEVEL2_ROOT_RELEASED,
    CLI_LEVEL2_ROOT_WARNING, CLI_LEVEL2_ROOT_WITHDRAWN, CLI_LEVEL2_TARGET,
    CLI_LEVEL2_TARGET_BRANCH, CLI_LEVEL2_WARNING,
};
use codeskimr_i18n::{I18nError, Messages};

use crate::args::{ContainerEngineArg, Level2Action};
use crate::consts::{
    ARG_LEVEL2_ENGINE, ARG_LEVEL2_FROM_UI, ARG_LEVEL2_PROJECT, ARG_LEVEL2_WITHDRAW, COMMAND_LEVEL2,
    COMMAND_LEVEL2_CONFIRM, COMMAND_LEVEL2_CONTAINER, COMMAND_LEVEL2_CONTAINER_ROOT,
    COMMAND_LEVEL2_REVOKE, LEVEL2_ENGINE_DOCKER, LEVEL2_ENGINE_PODMAN, LEVEL2_ENGINE_VALUES,
    LINE_BREAK, VALUE_EXPORT_PROJECT, arg,
};
use crate::error::CliError;

fn project_arg(help: String) -> Arg {
    Arg::new(ARG_LEVEL2_PROJECT)
        .value_name(VALUE_EXPORT_PROJECT)
        .help(help)
        .required(true)
}

/// The `level2` command with its two sub-commands.
pub fn command(say: &impl Fn(&str) -> Result<String, CliError>) -> Result<Command, CliError> {
    let confirm = Command::new(COMMAND_LEVEL2_CONFIRM)
        .about(say(CLI_CMD_LEVEL2_CONFIRM)?)
        .arg(project_arg(say(CLI_ARG_LEVEL2_PROJECT)?))
        .arg(
            Arg::new(ARG_LEVEL2_FROM_UI)
                .long(ARG_LEVEL2_FROM_UI)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_LEVEL2_FROM_UI)?),
        );
    let revoke = Command::new(COMMAND_LEVEL2_REVOKE)
        .about(say(CLI_CMD_LEVEL2_REVOKE)?)
        .arg(project_arg(say(CLI_ARG_LEVEL2_PROJECT)?));
    Ok(Command::new(COMMAND_LEVEL2)
        .about(say(CLI_CMD_LEVEL2)?)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(confirm)
        .subcommand(revoke)
        .subcommand(container_command(say)?)
        .subcommand(container_root_command(say)?))
}

/// `level2 container <project> <engine>`.
fn container_command(say: &impl Fn(&str) -> Result<String, CliError>) -> Result<Command, CliError> {
    Ok(Command::new(COMMAND_LEVEL2_CONTAINER)
        .about(say(CLI_CMD_LEVEL2_CONTAINER)?)
        .arg(project_arg(say(CLI_ARG_LEVEL2_PROJECT)?))
        .arg(
            Arg::new(ARG_LEVEL2_ENGINE)
                .value_name(ARG_LEVEL2_ENGINE)
                .help(say(CLI_ARG_LEVEL2_ENGINE)?)
                .value_parser(LEVEL2_ENGINE_VALUES)
                .required(true),
        ))
}

/// `level2 container-root <project> [--withdraw]`.
fn container_root_command(
    say: &impl Fn(&str) -> Result<String, CliError>,
) -> Result<Command, CliError> {
    Ok(Command::new(COMMAND_LEVEL2_CONTAINER_ROOT)
        .about(say(CLI_CMD_LEVEL2_CONTAINER_ROOT)?)
        .arg(project_arg(say(CLI_ARG_LEVEL2_PROJECT)?))
        .arg(
            Arg::new(ARG_LEVEL2_WITHDRAW)
                .long(ARG_LEVEL2_WITHDRAW)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_LEVEL2_WITHDRAW)?),
        ))
}

/// The engine the user named; `none` (and anything else the parser let through) is no engine.
fn engine_of(name: &str) -> Option<ContainerEngineArg> {
    match name {
        LEVEL2_ENGINE_DOCKER => Some(ContainerEngineArg::Docker),
        LEVEL2_ENGINE_PODMAN => Some(ContainerEngineArg::Podman),
        _ => None,
    }
}

/// Reads the sub-command that clap matched.
pub fn action(matches: &ArgMatches) -> Result<Level2Action, CliError> {
    let project = |sub: &ArgMatches| {
        sub.get_one::<String>(ARG_LEVEL2_PROJECT)
            .cloned()
            .unwrap_or_default()
    };
    match matches.subcommand() {
        Some((COMMAND_LEVEL2_CONFIRM, sub)) => Ok(Level2Action::Confirm {
            project: project(sub),
            from_ui: sub.get_flag(ARG_LEVEL2_FROM_UI),
        }),
        Some((COMMAND_LEVEL2_REVOKE, sub)) => Ok(Level2Action::Revoke {
            project: project(sub),
        }),
        Some((COMMAND_LEVEL2_CONTAINER, sub)) => Ok(Level2Action::Container {
            project: project(sub),
            engine: sub
                .get_one::<String>(ARG_LEVEL2_ENGINE)
                .and_then(|name| engine_of(name)),
        }),
        Some((COMMAND_LEVEL2_CONTAINER_ROOT, sub)) => Ok(Level2Action::ContainerRoot {
            project: project(sub),
            withdraw: sub.get_flag(ARG_LEVEL2_WITHDRAW),
        }),
        _ => Err(CliError::Arguments(String::new())),
    }
}

/// What the user is told before they confirm: what level 2 runs and with which rights, that the
/// indexers are not sandboxed and that the confirmation is not bound to a commit.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn confirm_warning(messages: &Messages, language: &str) -> Result<String, I18nError> {
    messages.format(language, CLI_LEVEL2_WARNING, None)
}

/// Which project the user is about to confirm: its name, where its code comes from and, for a
/// Git repository, the branch (ADR 0033, decision 10).
///
/// # Errors
/// `I18N-201` if a message is missing.
pub fn confirm_target(
    messages: &Messages,
    language: &str,
    project: &str,
    place: &str,
    branch: Option<&str>,
) -> Result<String, I18nError> {
    let mut args = codeskimr_i18n::FluentArgs::new();
    args.set(arg::PROJECT, project.to_owned());
    args.set(arg::PLACE, place.to_owned());
    let mut text = messages.format(language, CLI_LEVEL2_TARGET, Some(&args))?;
    if let Some(branch) = branch {
        args.set(arg::BRANCH, branch.to_owned());
        text.push_str(LINE_BREAK);
        text.push_str(&messages.format(language, CLI_LEVEL2_TARGET_BRANCH, Some(&args))?);
    }
    Ok(text)
}

fn about_project(
    messages: &Messages,
    language: &str,
    key: &str,
    project: &str,
) -> Result<String, I18nError> {
    let mut args = codeskimr_i18n::FluentArgs::new();
    args.set(arg::PROJECT, project.to_owned());
    messages.format(language, key, Some(&args))
}

/// The question that asks the user to type the name of the project.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn confirm_prompt(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_PROMPT, project)
}

/// The extra line of a window that the server opened for the page in the browser (ADR 0071).
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn from_ui_notice(messages: &Messages, language: &str) -> Result<String, I18nError> {
    messages.format(language, CLI_LEVEL2_FROM_UI_NOTICE, None)
}

/// The line that asks to press Enter, shown at the end of a window that the server opened, so that
/// the answer can be read before the window closes (ADR 0071).
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn from_ui_wait(messages: &Messages, language: &str) -> Result<String, I18nError> {
    messages.format(language, CLI_LEVEL2_FROM_UI_WAIT, None)
}

/// The line that says level 2 is allowed now.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn level2_confirmed(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_CONFIRMED, project)
}

/// The line that says the user did not confirm and nothing changed.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn level2_declined(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_DECLINED, project)
}

/// The line that says level 2 is forbidden again.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn level2_revoked(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_REVOKED, project)
}

/// The warning before a root daemon is released.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn root_warning(messages: &Messages, language: &str) -> Result<String, I18nError> {
    messages.format(language, CLI_LEVEL2_ROOT_WARNING, None)
}

/// The question that asks the user to type the name of the project before a root daemon is
/// released.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn root_prompt(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_ROOT_PROMPT, project)
}

/// The line that says a root daemon may run the containers of the project now.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn root_released(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_ROOT_RELEASED, project)
}

/// The line that says the user did not release a root daemon and nothing changed.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn root_declined(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_ROOT_DECLINED, project)
}

/// The line that says a root daemon is refused again.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn root_withdrawn(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_ROOT_WITHDRAWN, project)
}

/// The line that says which engine runs the containers of the project now.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn container_chosen(
    messages: &Messages,
    language: &str,
    project: &str,
    engine: &str,
) -> Result<String, I18nError> {
    let mut args = codeskimr_i18n::FluentArgs::new();
    args.set(arg::PROJECT, project.to_owned());
    args.set(arg::ENGINE, engine.to_owned());
    messages.format(language, CLI_LEVEL2_CONTAINER_CHOSEN, Some(&args))
}

/// The line that says the container choice of the project is gone.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn container_forgotten(
    messages: &Messages,
    language: &str,
    project: &str,
) -> Result<String, I18nError> {
    about_project(messages, language, CLI_LEVEL2_CONTAINER_FORGOTTEN, project)
}
