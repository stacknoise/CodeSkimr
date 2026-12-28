//! The program: reads the command line, runs the command and reports the outcome.

use std::cell::RefCell;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use codeskimr_application::error::CodedError;
use codeskimr_cli::{
    Action, CheckArgs, CheckFormat, CliError, CodesArgs, CredentialAction, ExportArgs, Invocation,
    Level2Action, OpenArgs, Parsed, ScanArgs, ScanSummary, ScopeArgs, StartArgs,
    baseline_written_text, check_json, check_markdown, check_sarif, check_text, codes_text,
    container_chosen, container_forgotten, credential_deleted, credential_stored, device_prompt,
    error_line, export_written, from_ui_notice, from_ui_wait, language_from, level2_confirmed,
    level2_declined, level2_revoked, open_ready, open_url_warning, parse, root_declined,
    root_released, root_withdrawn, scan_finished, scan_json, scan_started, secret_prompt,
    serve_started, start_keep_open, start_tray, tray_labels, watch_started, watch_updated,
};
use codeskimr_codes::i18n::{CLI_CREDENTIAL_UNUSABLE_HINT, CLI_CREDENTIALS_HINT};
use codeskimr_codes::{Coded, ErrorCode, ErrorDetail};
use codeskimr_i18n::Messages;
use codeskimr_secrets::CoreDumps;
use codeskimr_secrets::Prompt;

use crate::check::Checked;
use crate::consts::{
    ENV_LANGUAGE_TAGS, EXIT_FAILURE, EXIT_USAGE, LINE_BREAK, PLAIN_ERROR_SEPARATOR,
};
use crate::level2_console::Console;
use crate::locations::{Locations, Lookup};
use crate::log_writer::RedactingWriter;
use crate::logging;
use crate::source_arg::SourceError;
use crate::watch::{self, Report};
use crate::wiring::os_secrets;
use crate::{
    agent_setup_cli, annotations_cli, check, credential, export, instructions_cli, level2_consent,
    level2_console, mcp, mcp_functions_cli, mcp_stats_cli, open, query_cli, scan, scope_cli, serve,
    start, tray, ui_commands,
};

/// Why a command did not finish: a registered code, plus the parser's text for usage errors.
struct Failure {
    code: ErrorCode,
    detail: Option<String>,
    /// The details that the error carries (ADR 0296); the message names them when it can.
    details: Vec<ErrorDetail>,
    /// The failure was already shown to the user (in a window that closes right after), so
    /// `report` only turns it into the exit status.
    shown: bool,
}

impl From<CodedError> for Failure {
    fn from(error: CodedError) -> Self {
        Self {
            code: error.code(),
            detail: None,
            details: error.details(),
            shown: false,
        }
    }
}

impl From<CliError> for Failure {
    fn from(error: CliError) -> Self {
        let detail = match &error {
            CliError::Arguments(text) => Some(text.clone()),
            CliError::Messages(_) => None,
        };
        Self {
            code: error.code(),
            detail,
            details: Vec::new(),
            shown: false,
        }
    }
}

/// How a command that ran ended: findings are a result, not a failure, but CI needs them in the
/// exit code.
enum Outcome {
    Done,
    FindingsReported,
}

/// Runs the program with `arguments` (the first is the program name) and returns its exit code.
pub fn execute<I>(arguments: I, env: Lookup<'_>) -> ExitCode
where
    I: IntoIterator<Item = OsString>,
{
    ui_commands::mark_started();
    logging::init(env);
    // Blueprint 12.4: no core dump may hold a secret. A platform that cannot do it is only logged.
    match codeskimr_secrets::disable_core_dumps() {
        CoreDumps::Off => {}
        CoreDumps::Partly => tracing::debug!(core_dumps_partly = true),
        CoreDumps::Unavailable => tracing::warn!(code = ErrorCode::MemoryLockFailed.id()),
    }
    let tags: Vec<String> = ENV_LANGUAGE_TAGS
        .iter()
        .filter_map(|name| env(name))
        .collect();
    let language = language_from(tags.iter().map(String::as_str));
    let Ok(messages) = Messages::load() else {
        return report_plain(ErrorCode::UnexpectedInternalError);
    };
    match dispatch(arguments, env, &messages, language) {
        Ok(Outcome::Done) => ExitCode::SUCCESS,
        Ok(Outcome::FindingsReported) => ExitCode::from(EXIT_FAILURE),
        Err(failure) => report(&messages, language, &failure),
    }
}

fn dispatch<I>(
    arguments: I,
    env: Lookup<'_>,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure>
where
    I: IntoIterator<Item = OsString>,
{
    match parse(arguments, messages, language)? {
        Parsed::Display(text) => {
            write_out(&text);
            Ok(Outcome::Done)
        }
        Parsed::Run(invocation) => run_invocation(&invocation, env, messages, language),
    }
}

/// The folders of this run: the resolved ones, with the packs of the program if no folder has any
/// and the command reads packs at all (the credential commands do not).
fn resolve_locations(
    global: &codeskimr_cli::GlobalOptions,
    env: Lookup<'_>,
    current_dir: &Path,
    needs_packs: bool,
) -> Result<Locations, CodedError> {
    let executable_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from));
    let resolved = Locations::resolve(global, env, executable_dir.as_deref(), current_dir)?;
    if !needs_packs {
        return Ok(resolved);
    }
    crate::embedded_packs::prefer_embedded(
        resolved,
        global,
        env,
        crate::embedded_packs::FILES,
        crate::embedded_packs::FINGERPRINT,
    )
}

/// Whether the command reads language packs; the credential commands and `open` do not.
fn needs_packs(action: &Action) -> bool {
    !matches!(
        action,
        Action::Credential(_)
            | Action::Open(_)
            | Action::Codes(_)
            | Action::McpStats(_)
            | Action::McpFunctions(_)
            | Action::AgentSetup(_)
    )
}

fn run_scope(
    args: &ScopeArgs,
    invocation: &Invocation,
    locations: &Locations,
    texts: (&Messages, &str),
) -> Result<Outcome, Failure> {
    let around = surroundings(invocation, locations, texts);
    print_text(scope_cli::run_scope(args, &around))
}

/// The commands on annotations, alerts and instructions, which all run commands of the registry.
fn run_notes(
    action: &Action,
    around: &annotations_cli::Surroundings<'_>,
) -> Result<String, CodedError> {
    match action {
        Action::Annotations(action) => annotations_cli::run_annotations(action, around),
        Action::Instructions(action) => instructions_cli::run_instructions(action, around),
        Action::Alerts(action) => annotations_cli::run_alerts(action, around),
        _ => Err(CodedError::new(ErrorCode::UnexpectedInternalError)),
    }
}

fn run_invocation(
    invocation: &Invocation,
    env: Lookup<'_>,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure> {
    let current_dir =
        std::env::current_dir().map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
    let locations = resolve_locations(
        &invocation.global,
        env,
        &current_dir,
        needs_packs(&invocation.action),
    )?;
    match &invocation.action {
        Action::Annotations(_) | Action::Instructions(_) | Action::Alerts(_) => {
            let around = surroundings(invocation, &locations, (messages, language));
            print_text(run_notes(&invocation.action, &around))
        }
        Action::Query(action) => {
            let around = surroundings(invocation, &locations, (messages, language));
            run_query(action, &around, &current_dir)
        }
        Action::Credential(action) => run_credential(action, messages, language),
        Action::Level2(action) => run_level2(action, invocation, &locations, messages, language),
        Action::Scan(args) => run_scan(args, invocation, &locations, messages, language),
        Action::Mcp(args) => mcp::run(args, &invocation.global, &locations, &current_dir)
            .map(|()| Outcome::Done)
            .map_err(Into::into),
        Action::Start(args) => run_start(*args, invocation, &locations, env, (messages, language)),
        Action::Open(args) => run_open(*args, invocation, &locations, env, (messages, language)),
        Action::Serve(_) => run_serve(invocation, &locations, (messages, language)),
        Action::Export(args) => run_export(args, invocation, &locations, messages, language),
        Action::Scope(args) => run_scope(args, invocation, &locations, (messages, language)),
        Action::McpStats(_) | Action::McpFunctions(_) | Action::AgentSetup(_) => {
            let around = surroundings(invocation, &locations, (messages, language));
            print_text(run_help_text(&invocation.action, &around, &current_dir))
        }
        Action::Codes(args) => print_codes(args, messages, language),
        Action::Check(args) => {
            let checked = check::run(args, &invocation.global, &locations, &current_dir)?;
            print_check(args, &checked, (messages, language), &current_dir)
        }
    }
}

/// `codeskimr mcp-stats` and `codeskimr agent-setup`: texts built by a command of the registry.
fn run_help_text(
    action: &Action,
    around: &annotations_cli::Surroundings<'_>,
    current_dir: &Path,
) -> Result<String, CodedError> {
    match action {
        Action::McpStats(args) => mcp_stats_cli::run_mcp_stats(args, around),
        Action::AgentSetup(args) => agent_setup_cli::run_agent_setup(args, around, current_dir),
        Action::McpFunctions(args) => mcp_functions_cli::run_mcp_functions(args, around),
        _ => Ok(String::new()),
    }
}

/// `codeskimr codes`: the list of the error codes, or the explanation of one.
fn print_codes(args: &CodesArgs, messages: &Messages, language: &str) -> Result<Outcome, Failure> {
    let text = codes_text(messages, language, args)?;
    write_out(&text);
    Ok(Outcome::Done)
}

/// `codeskimr serve`: runs until the server stops and prints the address once it listens.
fn run_serve(
    invocation: &Invocation,
    locations: &Locations,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    serve::run(&invocation.global, locations, |url| {
        if let Ok(line) = serve_started(messages, language, url) {
            write_out(&line);
        }
    })?;
    Ok(Outcome::Done)
}

/// `codeskimr credential ...`: the secret comes from the terminal or standard input, and only the
/// name of the credential is ever printed.
fn run_credential(
    action: &CredentialAction,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure> {
    let read_secret = || {
        let prompt = secret_prompt(messages, language).unwrap_or_default();
        credential::read_secret(&prompt)
    };
    let announce = |prompt: &Prompt| {
        let text = device_prompt(
            messages,
            language,
            &prompt.verification_uri,
            &prompt.user_code,
        );
        if let Ok(line) = text {
            write_err(&line);
        }
    };
    let io = credential::Io {
        read_secret: &read_secret,
        announce: &announce,
        wait: &std::thread::sleep,
    };
    let line = match credential::run(action, &io)? {
        credential::Done::Stored(id) => credential_stored(messages, language, &id),
        credential::Done::Deleted(id) => credential_deleted(messages, language, &id),
    };
    write_out(&line.map_err(CliError::from)?);
    Ok(Outcome::Done)
}

/// `codeskimr level2`: asks the user on the terminal; without one nothing is confirmed. In a
/// window the server opened (`--from-ui`) it says so first and waits for Enter at the end, so that
/// the answer can be read; the consent is the same.
fn run_level2(
    action: &Level2Action,
    invocation: &Invocation,
    locations: &Locations,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure> {
    let from_ui = matches!(action, Level2Action::Confirm { from_ui: true, .. });
    // Only Windows needs a console of its own: the window there has no standard streams.
    #[cfg(windows)]
    let console = RefCell::new(if from_ui {
        Console::window()?
    } else {
        Console::standard()
    });
    #[cfg(not(windows))]
    let console = RefCell::new(Console::standard());
    if from_ui {
        let notice = from_ui_notice(messages, language).map_err(CliError::from)?;
        console.borrow_mut().say(&notice);
    }
    let ask = |target: &level2_consent::Target| {
        level2_console::ask((messages, language), &console, target)
    };
    let result = level2_consent::run(action, &invocation.global, locations, &ask);
    let line = result.map_err(Failure::from).and_then(|done| {
        level2_line(&done, messages, language).map_err(|error| Failure::from(CliError::from(error)))
    });
    if !from_ui {
        write_out(&line?);
        return Ok(Outcome::Done);
    }
    finish_window(&mut console.borrow_mut(), line, (messages, language))
}

/// The line that says what `codeskimr level2` did.
fn level2_line(
    done: &level2_consent::Done,
    messages: &Messages,
    language: &str,
) -> Result<String, codeskimr_i18n::I18nError> {
    use level2_consent::Done;
    match done {
        Done::Confirmed(name) => level2_confirmed(messages, language, name),
        Done::Declined(name) => level2_declined(messages, language, name),
        Done::Revoked(name) => level2_revoked(messages, language, name),
        Done::Container(name, Some(engine)) => container_chosen(
            messages,
            language,
            name,
            level2_consent::engine_name(*engine),
        ),
        Done::Container(name, None) => container_forgotten(messages, language, name),
        Done::RootReleased(name) => root_released(messages, language, name),
        Done::RootDeclined(name) => root_declined(messages, language, name),
        Done::RootWithdrawn(name) => root_withdrawn(messages, language, name),
    }
}

/// The end of a window the server opened: the answer or the error is shown in the window itself
/// (the standard error of the program is not what the user looks at), then the window waits for
/// Enter. A failure is reported as shown, so that it is not printed a second time.
fn finish_window(
    console: &mut Console,
    line: Result<String, Failure>,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    let text = match &line {
        Ok(text) => text.clone(),
        Err(failure) => error_line(messages, language, failure.code, &failure.details)
            .unwrap_or_else(|_| failure.code.id().to_owned()),
    };
    console.say(&text);
    if let Ok(wait) = from_ui_wait(messages, language) {
        console.say(&wait);
    }
    console.wait_for_enter();
    line.map(|_| Outcome::Done).map_err(|failure| Failure {
        shown: true,
        ..failure
    })
}

/// `codeskimr open`: tells where the launch file is, then waits until the browser has used it.
fn run_open(
    args: OpenArgs,
    invocation: &Invocation,
    locations: &Locations,
    env: Lookup<'_>,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    let announce = |ready: &open::Ready<'_>| match ready {
        open::Ready::File { path, seconds } => {
            let path = path.display().to_string();
            if let Ok(line) = open_ready(messages, language, &path, *seconds) {
                write_out(&line);
            }
        }
        open::Ready::Url { url, seconds } => {
            if let Ok(line) = open_url_warning(messages, language, *seconds) {
                write_err(&line);
            }
            write_out(url);
        }
    };
    open::run(args, &invocation.global, locations, env, announce)?;
    Ok(Outcome::Done)
}

/// `codeskimr` without a command. On Windows and macOS the program starts itself in the tray and
/// ends (ADR 0067); with `--console`, and everywhere else, it stays in this window.
fn run_start(
    args: StartArgs,
    invocation: &Invocation,
    locations: &Locations,
    env: Lookup<'_>,
    texts: (&Messages, &str),
) -> Result<Outcome, Failure> {
    match tray::mode(args, env) {
        tray::Start::Console => run_console_start(invocation, locations, env, texts),
        tray::Start::Detach => run_detach(locations, texts),
        tray::Start::Tray => run_tray_start(args.autostart, invocation, locations, texts),
    }
}

/// Starts the copy of the program that lives in the tray, tells where its log is and ends.
fn run_detach(
    locations: &Locations,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    let log = tray::detach(locations, std::env::args_os().skip(1))?;
    if let Ok(line) = start_tray(messages, language, &log.display().to_string()) {
        write_out(&line);
    }
    Ok(Outcome::Done)
}

/// The tray copy: the server runs on its own thread, the tray icon on this one. "Quit" in its menu
/// ends the server and the program. After the start at login (`autostart`) the browser stays closed.
fn run_tray_start(
    autostart: bool,
    invocation: &Invocation,
    locations: &Locations,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    let labels = tray_labels(messages, language).map_err(CliError::from)?;
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server_ended = std::sync::atomic::AtomicBool::new(false);
    let serve = |address: std::sync::mpsc::Sender<String>| {
        let listening = move |url: &str| {
            let _ = address.send(url.to_owned());
        };
        let shutdown = async move {
            let _ = stopped.await;
        };
        let result = serve::run_until(&invocation.global, locations, listening, shutdown);
        // The tray looks at this: a server that ended on its own takes the icon with it.
        server_ended.store(true, std::sync::atomic::Ordering::Release);
        result
    };
    let listening = |_: &str| {
        let shown = tray::show(
            &invocation.global,
            locations,
            &labels,
            // The start at login shows the icon only; the browser opens with "Open" (ADR 0271).
            (!autostart, &server_ended),
        );
        // However the icon ended, the server ends with it.
        let _ = stop.send(());
        shown
    };
    let failed = |code: CodedError| {
        let _ = report(messages, language, &Failure::from(code));
    };
    start::together(serve, listening, failed)?;
    Ok(Outcome::Done)
}

/// The server runs on its own thread, and as soon as it listens the browser gets the launch code.
/// The server keeps running until it is interrupted, also when the browser could not be started.
fn run_console_start(
    invocation: &Invocation,
    locations: &Locations,
    env: Lookup<'_>,
    (messages, language): (&Messages, &str),
) -> Result<Outcome, Failure> {
    let serve = |address: std::sync::mpsc::Sender<String>| {
        serve::run(&invocation.global, locations, move |url| {
            let _ = address.send(url.to_owned());
        })
    };
    let listening = |url: &str| {
        if let Ok(line) = serve_started(messages, language, url) {
            write_out(&line);
        }
        if let Ok(line) = start_keep_open(messages, language) {
            write_out(&line);
        }
        let args = OpenArgs {
            no_browser: false,
            print_url: false,
        };
        run_open(args, invocation, locations, env, (messages, language)).map(|_| ())
    };
    let failed = |failure: Failure| {
        let _ = report(messages, language, &failure);
    };
    start::together(serve, listening, failed)?;
    Ok(Outcome::Done)
}

/// What `codeskimr annotations` and `codeskimr alerts` run in.
fn surroundings<'a>(
    invocation: &'a Invocation,
    locations: &'a Locations,
    (messages, language): (&'a Messages, &'a str),
) -> annotations_cli::Surroundings<'a> {
    annotations_cli::Surroundings {
        global: &invocation.global,
        locations,
        messages,
        language,
    }
}

/// `codeskimr symbols`, `usages`, `impact`, `context`: with `--json` a failure is JSON on standard
/// output too, so a script reads one stream whatever happens.
fn run_query(
    action: &codeskimr_cli::QueryAction,
    around: &annotations_cli::Surroundings<'_>,
    current_dir: &Path,
) -> Result<Outcome, Failure> {
    match query_cli::run(action, around, current_dir) {
        Ok(answered) => {
            write_out(&answered.text);
            Ok(if answered.failing {
                Outcome::FindingsReported
            } else {
                Outcome::Done
            })
        }
        Err(failure) => {
            let json = action.target().json;
            if json {
                write_out(&failure.json());
            }
            Err(Failure {
                code: failure.code(),
                detail: None,
                details: failure.details(),
                shown: json,
            })
        }
    }
}

/// Prints what a command made and ends the run.
fn print_text(text: Result<String, CodedError>) -> Result<Outcome, Failure> {
    write_out(&text?);
    Ok(Outcome::Done)
}

/// `codeskimr export`: writes the page and says where it is.
fn run_export(
    args: &ExportArgs,
    invocation: &Invocation,
    locations: &Locations,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure> {
    let written = export::run(args, &invocation.global, locations)?;
    let path = args.html.display().to_string();
    let line = export_written(
        messages,
        language,
        &path,
        written.symbols,
        written.kilobytes,
    )
    .map_err(CliError::from)?;
    write_out(&line);
    Ok(Outcome::Done)
}

/// `codeskimr scan`, once or, with `--watch`, until the user stops it.
fn run_scan(
    args: &ScanArgs,
    invocation: &Invocation,
    locations: &Locations,
    messages: &Messages,
    language: &str,
) -> Result<Outcome, Failure> {
    let spec = scan::prepare(args).map_err(|error| source_failure(error, messages, language))?;
    if args.watch {
        watch::require_folder(&spec)?;
    }
    if !args.json {
        write_err(&scan_started(messages, language, spec.location()).map_err(CliError::from)?);
    }
    if args.watch {
        let session = scan::open(spec, &invocation.global, locations, &os_secrets())?;
        let mut show = |report| show_report(report, args.json, messages, language);
        watch::run(&session, &locations.data_dir, &mut show)?;
        return Ok(Outcome::Done);
    }
    let summary = match &args.base {
        Some(base) => scan::run_base(spec, &invocation.global, locations, &os_secrets(), base)?,
        None => scan::run(spec, &invocation.global, locations, &os_secrets())?,
    };
    write_out(&summary_text(&summary, args.json, messages, language)?);
    Ok(Outcome::Done)
}

/// Prints the report of `check` and tells whether it found anything.
fn print_check(
    args: &CheckArgs,
    checked: &Checked,
    (messages, language): (&Messages, &str),
    current_dir: &Path,
) -> Result<Outcome, Failure> {
    let report = &checked.report;
    let project = current_dir
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let text = match args.format {
        CheckFormat::Json => check_json(report, args.include_known)
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?,
        CheckFormat::Markdown => {
            check_markdown(messages, language, (report, &project)).map_err(CliError::from)?
        }
        CheckFormat::Sarif => check_sarif(messages, language, (report, env!("CARGO_PKG_VERSION")))
            .map_err(CliError::from)?,
        CheckFormat::Text => {
            check_text(messages, language, (report, args.include_known)).map_err(CliError::from)?
        }
    };
    write_out(&text);
    if let Some(count) = checked.written {
        write_out(&baseline_written_text(messages, language, count).map_err(CliError::from)?);
    }
    Ok(
        if report.fails(args.strict) || !report.unmatched.is_empty() {
            Outcome::FindingsReported
        } else {
            Outcome::Done
        },
    )
}

fn summary_text(
    summary: &ScanSummary,
    json: bool,
    messages: &Messages,
    language: &str,
) -> Result<String, Failure> {
    if json {
        Ok(scan_json(summary, (messages, language)).map_err(CliError::from)?)
    } else {
        Ok(scan_finished(messages, language, summary).map_err(CliError::from)?)
    }
}

/// Prints what watch mode reports: the first summary, then one line per re-scan. A failure ends
/// nothing here; it is printed and watching goes on.
fn show_report(report: Report, json: bool, messages: &Messages, language: &str) {
    let show = |text: Result<String, Failure>| match text {
        Ok(text) => write_out(&text),
        Err(failure) => {
            let _ = self::report(messages, language, &failure);
        }
    };
    let cli = |error| Failure::from(CliError::from(error));
    match report {
        Report::Initial(summary) => {
            show(summary_text(&summary, json, messages, language));
            if !json {
                show(watch_started(messages, language).map_err(cli));
            }
        }
        Report::Updated {
            summary,
            changed,
            millis,
        } => show(if json {
            summary_text(&summary, json, messages, language)
        } else {
            watch_updated(messages, language, changed, millis).map_err(cli)
        }),
        Report::Failed(error) => show(Err(Failure::from(error))),
    }
}

fn report(messages: &Messages, language: &str, failure: &Failure) -> ExitCode {
    tracing::debug!(code = failure.code.id(), detail = ?failure.detail);
    if failure.shown {
        return ExitCode::from(exit_status(failure.code));
    }
    let Ok(line) = error_line(messages, language, failure.code, &failure.details) else {
        return report_plain(failure.code);
    };
    write_err(&line);
    if let Some(detail) = &failure.detail {
        write_err(detail);
    }
    ExitCode::from(exit_status(failure.code))
}

/// The report when not even the message texts are available: code and English description.
fn report_plain(code: ErrorCode) -> ExitCode {
    let separator = PLAIN_ERROR_SEPARATOR;
    write_err(&format!("{}{separator}{}", code.id(), code.description()));
    ExitCode::from(exit_status(code))
}

fn exit_status(code: ErrorCode) -> u8 {
    if code == ErrorCode::CliArgumentsInvalid {
        EXIT_USAGE
    } else {
        EXIT_FAILURE
    }
}

fn write_out(text: &str) {
    // A closed pipe is the reader's decision; there is nobody left to tell.
    emit(io::stdout(), text);
}

/// Error output passes through the redaction layer like the log: an error text may echo an
/// argument that holds a secret (blueprint S-01, S-02).
fn write_err(text: &str) {
    emit(RedactingWriter::new(io::stderr()), text);
}

/// Writes `text` and a line break.
fn emit(mut sink: impl Write, text: &str) {
    for part in [text, LINE_BREAK] {
        if sink.write_all(part.as_bytes()).is_err() {
            return;
        }
    }
}

/// `PRJ-101`, with the reason for secrets in a URL, which the code alone does not say.
fn source_failure(error: SourceError, messages: &Messages, language: &str) -> Failure {
    let detail = match error {
        SourceError::HasCredentials => messages.format(language, CLI_CREDENTIALS_HINT, None).ok(),
        SourceError::CredentialNotUsable => messages
            .format(language, CLI_CREDENTIAL_UNUSABLE_HINT, None)
            .ok(),
        SourceError::NotASource | SourceError::NameInvalid => None,
    };
    Failure {
        code: CodedError::from(error).code(),
        detail,
        details: Vec::new(),
        shown: false,
    }
}

#[cfg(test)]
mod needs_packs_tests {
    use super::*;

    #[test]
    fn only_the_credential_commands_go_without_packs() {
        let delete = Action::Credential(CredentialAction::Delete { id: "x".to_owned() });
        assert!(!needs_packs(&delete));
        assert!(!needs_packs(&Action::Open(OpenArgs::default())));
        assert!(needs_packs(&Action::Start(StartArgs::default())));
    }
}
