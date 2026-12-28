//! The definition of the command line with clap, and its translation into an [`Invocation`].
//!
//! Every help text comes from the Fluent files, so `--help` speaks the language of the user.

use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ABOUT, CLI_ARG_AUTOSTART, CLI_ARG_BRANCH, CLI_ARG_CHECK_FORMAT, CLI_ARG_CHECK_MARKDOWN,
    CLI_ARG_CONFIG, CLI_ARG_CONSOLE, CLI_ARG_DATA_DIR, CLI_ARG_EXPORT_PROJECT, CLI_ARG_HTML,
    CLI_ARG_INCLUDE_KNOWN, CLI_ARG_JSON, CLI_ARG_LANGUAGES, CLI_ARG_NO_BROWSER, CLI_ARG_PATHS,
    CLI_ARG_PRINT_URL, CLI_ARG_PROJECT, CLI_ARG_SCAN_BASE, CLI_ARG_SCAN_CREDENTIAL,
    CLI_ARG_SCAN_NAME, CLI_ARG_SET, CLI_ARG_SOURCE, CLI_ARG_STRICT, CLI_ARG_TOOLS,
    CLI_ARG_UPDATE_BASELINE, CLI_ARG_WATCH, CLI_CMD_CHECK, CLI_CMD_EXPORT, CLI_CMD_MCP,
    CLI_CMD_OPEN, CLI_CMD_SCAN, CLI_CMD_SERVE,
};
use codeskimr_i18n::Messages;

use crate::agent_setup;
use crate::args::{
    Action, BaseArg, CheckArgs, CheckFormat, ExportArgs, GlobalOptions, Invocation, McpArgs,
    OpenArgs, Parsed, ScanArgs, ServeArgs, StartArgs,
};
use crate::codes;
use crate::consent;
use crate::consts::{
    ARG_AUTOSTART, ARG_BASE, ARG_BRANCH, ARG_CONFIG, ARG_CONSOLE, ARG_CREDENTIAL, ARG_DATA_DIR,
    ARG_EXPORT_PROJECT, ARG_FORMAT, ARG_HTML, ARG_INCLUDE_KNOWN, ARG_JSON, ARG_LANGUAGES,
    ARG_MARKDOWN, ARG_NAME, ARG_NO_BROWSER, ARG_PATHS, ARG_PRINT_URL, ARG_PROJECT, ARG_SET,
    ARG_SOURCE, ARG_STRICT, ARG_TOOLS, ARG_UPDATE_BASELINE, ARG_WATCH, BINARY_NAME, CHECK_FORMATS,
    COMMAND_AGENT_SETUP, COMMAND_ALERTS, COMMAND_ANNOTATIONS, COMMAND_CHECK, COMMAND_CODES,
    COMMAND_CREDENTIAL, COMMAND_EXPORT, COMMAND_INSTRUCTIONS, COMMAND_LEVEL2, COMMAND_MCP,
    COMMAND_MCP_FUNCTIONS, COMMAND_MCP_STATS, COMMAND_OPEN, COMMAND_SCAN, COMMAND_SCOPE,
    COMMAND_SERVE, FORMAT_JSON, FORMAT_MARKDOWN, FORMAT_SARIF, OVERRIDE_SEPARATOR, TOOLS_CORE,
    VALUE_BRANCH, VALUE_DIR, VALUE_EXPORT_PROJECT, VALUE_FILE, VALUE_FORMAT, VALUE_ID, VALUE_NAME,
    VALUE_OVERRIDE, VALUE_PATH, VALUE_SCAN_BASE, VALUE_SOURCE, VERSION,
};
use crate::credential;
use crate::error::CliError;
use crate::mcp_functions;
use crate::mcp_stats;
use crate::notes;
use crate::query;
use crate::scope;

/// Reads `arguments`, the first of which is the program name.
///
/// # Errors
/// - `CLI-101` for invalid arguments; the clap message is the detail.
/// - `I18N-201` if a help text is missing.
pub fn parse<I, T>(arguments: I, messages: &Messages, language: &str) -> Result<Parsed, CliError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    match definition(messages, language)?.try_get_matches_from(arguments) {
        Ok(matches) => invocation(&matches).map(Parsed::Run),
        Err(error) => match error.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                Ok(Parsed::Display(error.render().to_string()))
            }
            _ => Err(CliError::Arguments(error.render().to_string())),
        },
    }
}

fn text(messages: &Messages, language: &str, key: &str) -> Result<String, CliError> {
    Ok(messages.format(language, key, None)?)
}

/// The two flags of the bare start: stay in the console, or start as the system does at login.
fn start_flags(say: &dyn Fn(&str) -> Result<String, CliError>) -> Result<Vec<Arg>, CliError> {
    Ok(vec![
        Arg::new(ARG_CONSOLE)
            .long(ARG_CONSOLE)
            .action(ArgAction::SetTrue)
            .help(say(CLI_ARG_CONSOLE)?),
        Arg::new(ARG_AUTOSTART)
            .long(ARG_AUTOSTART)
            .action(ArgAction::SetTrue)
            .conflicts_with(ARG_CONSOLE)
            .help(say(CLI_ARG_AUTOSTART)?),
    ])
}

fn definition(messages: &Messages, language: &str) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(Command::new(BINARY_NAME)
        .version(VERSION)
        .about(say(CLI_ABOUT)?)
        .args(global_args(messages, language)?)
        .args(start_flags(&say)?)
        .subcommand(scan_command(messages, language)?)
        .subcommand(check_command(messages, language)?)
        .subcommand(codes::command(&say)?)
        .subcommand(export_command(messages, language)?)
        .subcommand(scope::command(&say)?)
        .subcommand(mcp_stats::command(&say)?)
        .subcommand(mcp_functions::command(&say)?)
        .subcommand(agent_setup::command(&say)?)
        .subcommand(credential::command(&say)?)
        .subcommand(consent::command(&say)?)
        .subcommand(notes::annotations_command(&say)?)
        .subcommand(notes::alerts_command(&say)?)
        .subcommand(notes::instructions_command(&say)?)
        .subcommands(query::commands(&say)?)
        .subcommand(
            Command::new(COMMAND_MCP)
                .about(say(CLI_CMD_MCP)?)
                .arg(path_arg(ARG_PROJECT, VALUE_DIR, say(CLI_ARG_PROJECT)?))
                .arg(agent_setup::tools_arg(say(CLI_ARG_TOOLS)?)),
        )
        .subcommand(Command::new(COMMAND_SERVE).about(say(CLI_CMD_SERVE)?))
        .subcommand(open_command(messages, language)?))
}

fn open_command(messages: &Messages, language: &str) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(Command::new(COMMAND_OPEN)
        .about(say(CLI_CMD_OPEN)?)
        .arg(
            Arg::new(ARG_NO_BROWSER)
                .long(ARG_NO_BROWSER)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_NO_BROWSER)?),
        )
        .arg(
            Arg::new(ARG_PRINT_URL)
                .long(ARG_PRINT_URL)
                .action(ArgAction::SetTrue)
                .requires(ARG_NO_BROWSER)
                .help(say(CLI_ARG_PRINT_URL)?),
        ))
}

fn scan_command(messages: &Messages, language: &str) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    let command = Command::new(COMMAND_SCAN)
        .about(say(CLI_CMD_SCAN)?)
        .arg(
            Arg::new(ARG_SOURCE)
                .value_name(VALUE_SOURCE)
                .help(say(CLI_ARG_SOURCE)?)
                .required(true),
        )
        .arg(
            Arg::new(ARG_BRANCH)
                .long(ARG_BRANCH)
                .value_name(VALUE_BRANCH)
                .help(say(CLI_ARG_BRANCH)?),
        )
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_JSON)?),
        )
        .arg(
            Arg::new(ARG_WATCH)
                .long(ARG_WATCH)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_WATCH)?),
        );
    scan_source_args(command, &say)
}

/// The arguments of `scan` that say what is scanned and under which name.
fn scan_source_args(
    command: Command,
    say: &dyn Fn(&str) -> Result<String, CliError>,
) -> Result<Command, CliError> {
    Ok(command
        .arg(
            Arg::new(ARG_CREDENTIAL)
                .long(ARG_CREDENTIAL)
                .value_name(VALUE_ID)
                .help(say(CLI_ARG_SCAN_CREDENTIAL)?),
        )
        .arg(
            Arg::new(ARG_NAME)
                .long(ARG_NAME)
                .value_name(VALUE_NAME)
                .help(say(CLI_ARG_SCAN_NAME)?),
        )
        .arg(
            Arg::new(ARG_BASE)
                .long(ARG_BASE)
                .value_name(VALUE_SCAN_BASE)
                .value_parser(BaseArg::parse)
                .conflicts_with(ARG_WATCH)
                .help(say(CLI_ARG_SCAN_BASE)?),
        ))
}

/// The three ways to ask for a format of `check`: `--format`, `--json` and `--markdown`.
fn check_format_args(
    command: Command,
    messages: &Messages,
    language: &str,
) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(command
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .conflicts_with_all([ARG_FORMAT, ARG_MARKDOWN])
                .help(say(CLI_ARG_JSON)?),
        )
        .arg(
            Arg::new(ARG_MARKDOWN)
                .long(ARG_MARKDOWN)
                .action(ArgAction::SetTrue)
                .conflicts_with(ARG_FORMAT)
                .help(say(CLI_ARG_CHECK_MARKDOWN)?),
        )
        .arg(
            Arg::new(ARG_FORMAT)
                .long(ARG_FORMAT)
                .value_name(VALUE_FORMAT)
                .value_parser(clap::builder::PossibleValuesParser::new(CHECK_FORMATS))
                .help(say(CLI_ARG_CHECK_FORMAT)?),
        ))
}

fn check_command(messages: &Messages, language: &str) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(
        check_format_args(Command::new(COMMAND_CHECK), messages, language)?
            .about(say(CLI_CMD_CHECK)?)
            .arg(
                Arg::new(ARG_PATHS)
                    .value_name(VALUE_PATH)
                    .value_parser(clap::value_parser!(PathBuf))
                    .num_args(0..)
                    .help(say(CLI_ARG_PATHS)?),
            )
            .arg(
                Arg::new(ARG_UPDATE_BASELINE)
                    .long(ARG_UPDATE_BASELINE)
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all([ARG_PATHS, ARG_INCLUDE_KNOWN])
                    .help(say(CLI_ARG_UPDATE_BASELINE)?),
            )
            .arg(
                Arg::new(ARG_INCLUDE_KNOWN)
                    .long(ARG_INCLUDE_KNOWN)
                    .action(ArgAction::SetTrue)
                    .help(say(CLI_ARG_INCLUDE_KNOWN)?),
            )
            .arg(
                Arg::new(ARG_STRICT)
                    .long(ARG_STRICT)
                    .action(ArgAction::SetTrue)
                    .help(say(CLI_ARG_STRICT)?),
            ),
    )
}

fn export_command(messages: &Messages, language: &str) -> Result<Command, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(Command::new(COMMAND_EXPORT)
        .about(say(CLI_CMD_EXPORT)?)
        .arg(
            Arg::new(ARG_EXPORT_PROJECT)
                .value_name(VALUE_EXPORT_PROJECT)
                .help(say(CLI_ARG_EXPORT_PROJECT)?)
                .required(true),
        )
        .arg(path_arg(ARG_HTML, VALUE_FILE, say(CLI_ARG_HTML)?).required(true)))
}

fn global_args(messages: &Messages, language: &str) -> Result<Vec<Arg>, CliError> {
    let say = |key: &str| text(messages, language, key);
    Ok(vec![
        path_arg(ARG_DATA_DIR, VALUE_DIR, say(CLI_ARG_DATA_DIR)?).global(true),
        path_arg(ARG_LANGUAGES, VALUE_DIR, say(CLI_ARG_LANGUAGES)?).global(true),
        path_arg(ARG_CONFIG, VALUE_FILE, say(CLI_ARG_CONFIG)?).global(true),
        Arg::new(ARG_SET)
            .long(ARG_SET)
            .value_name(VALUE_OVERRIDE)
            .action(ArgAction::Append)
            .global(true)
            .help(say(CLI_ARG_SET)?),
    ])
}

fn path_arg(id: &'static str, value_name: &'static str, help: String) -> Arg {
    Arg::new(id)
        .long(id)
        .value_name(value_name)
        .value_parser(clap::value_parser!(PathBuf))
        .help(help)
}

fn mcp_args(mcp: &ArgMatches) -> McpArgs {
    McpArgs {
        project: mcp.get_one::<PathBuf>(ARG_PROJECT).cloned(),
        core_tools: mcp.get_one::<String>(ARG_TOOLS).map(String::as_str) == Some(TOOLS_CORE),
    }
}

fn invocation(matches: &ArgMatches) -> Result<Invocation, CliError> {
    let action = match matches.subcommand() {
        Some((COMMAND_SCAN, scan)) => Action::Scan(scan_args(scan)),
        Some((COMMAND_CREDENTIAL, credential)) => {
            Action::Credential(credential::action(credential)?)
        }
        Some((COMMAND_LEVEL2, level2)) => Action::Level2(consent::action(level2)?),
        Some((COMMAND_ANNOTATIONS, notes)) => {
            Action::Annotations(Box::new(notes::annotations_action(notes)?))
        }
        Some((COMMAND_ALERTS, notes)) => Action::Alerts(Box::new(notes::alerts_action(notes)?)),
        Some((COMMAND_INSTRUCTIONS, notes)) => {
            Action::Instructions(Box::new(notes::instructions_action(notes)?))
        }
        Some((COMMAND_MCP, mcp)) => Action::Mcp(mcp_args(mcp)),
        Some((COMMAND_SERVE, _)) => Action::Serve(ServeArgs),
        Some((COMMAND_CHECK, check)) => Action::Check(check_args(check)),
        Some((COMMAND_CODES, codes)) => Action::Codes(codes::args(codes)),
        Some((COMMAND_OPEN, open)) => Action::Open(OpenArgs {
            no_browser: open.get_flag(ARG_NO_BROWSER),
            print_url: open.get_flag(ARG_PRINT_URL),
        }),
        Some((COMMAND_EXPORT, export)) => Action::Export(export_args(export)),
        Some((COMMAND_SCOPE, scope)) => Action::Scope(scope::args(scope)),
        Some((COMMAND_MCP_STATS, stats)) => Action::McpStats(mcp_stats::args(stats)),
        Some((COMMAND_MCP_FUNCTIONS, get)) => Action::McpFunctions(mcp_functions::args(get)),
        Some((COMMAND_AGENT_SETUP, setup)) => Action::AgentSetup(agent_setup::args(setup)),
        Some((name, matches)) if query::is_query(name) => {
            Action::Query(Box::new(query::action(name, matches)))
        }
        None => Action::Start(start_args(matches)),
        _ => return Err(CliError::Arguments(String::new())),
    };
    Ok(Invocation {
        global: global_options(matches)?,
        action,
    })
}

/// The arguments of the start without a command.
fn start_args(matches: &ArgMatches) -> StartArgs {
    StartArgs {
        console: matches.get_flag(ARG_CONSOLE),
        autostart: matches.get_flag(ARG_AUTOSTART),
    }
}

fn scan_args(scan: &ArgMatches) -> ScanArgs {
    ScanArgs {
        source: scan
            .get_one::<String>(ARG_SOURCE)
            .cloned()
            .unwrap_or_default(),
        branch: scan.get_one::<String>(ARG_BRANCH).cloned(),
        json: scan.get_flag(ARG_JSON),
        watch: scan.get_flag(ARG_WATCH),
        credential: scan.get_one::<String>(ARG_CREDENTIAL).cloned(),
        name: scan.get_one::<String>(ARG_NAME).cloned(),
        base: scan.get_one::<BaseArg>(ARG_BASE).cloned().map(Box::new),
    }
}

/// The format that `--json`, `--markdown` or `--format` ask for; text if none does.
fn check_format(check: &ArgMatches) -> CheckFormat {
    if check.get_flag(ARG_JSON) {
        return CheckFormat::Json;
    }
    if check.get_flag(ARG_MARKDOWN) {
        return CheckFormat::Markdown;
    }
    match check.get_one::<String>(ARG_FORMAT).map(String::as_str) {
        Some(FORMAT_JSON) => CheckFormat::Json,
        Some(FORMAT_MARKDOWN) => CheckFormat::Markdown,
        Some(FORMAT_SARIF) => CheckFormat::Sarif,
        _ => CheckFormat::Text,
    }
}

fn check_args(check: &ArgMatches) -> CheckArgs {
    CheckArgs {
        paths: check
            .get_many::<PathBuf>(ARG_PATHS)
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        format: check_format(check),
        update_baseline: check.get_flag(ARG_UPDATE_BASELINE),
        include_known: check.get_flag(ARG_INCLUDE_KNOWN),
        strict: check.get_flag(ARG_STRICT),
    }
}

// codeskimr: allow CHK-102 maps the parsed arguments of export into its argument struct
fn export_args(export: &ArgMatches) -> ExportArgs {
    ExportArgs {
        project: export
            .get_one::<String>(ARG_EXPORT_PROJECT)
            .cloned()
            .unwrap_or_default(),
        html: export
            .get_one::<PathBuf>(ARG_HTML)
            .cloned()
            .unwrap_or_default(),
    }
}

fn global_options(matches: &ArgMatches) -> Result<GlobalOptions, CliError> {
    let overrides = matches
        .get_many::<String>(ARG_SET)
        .into_iter()
        .flatten()
        .map(|pair| split_override(pair))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(GlobalOptions {
        data_dir: matches.get_one::<PathBuf>(ARG_DATA_DIR).cloned(),
        languages_dir: matches.get_one::<PathBuf>(ARG_LANGUAGES).cloned(),
        config_file: matches.get_one::<PathBuf>(ARG_CONFIG).cloned(),
        overrides,
    })
}

fn split_override(pair: &str) -> Result<(String, String), CliError> {
    pair.split_once(OVERRIDE_SEPARATOR)
        .filter(|(key, _)| !key.trim().is_empty())
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .ok_or_else(|| CliError::Arguments(pair.to_owned()))
}
