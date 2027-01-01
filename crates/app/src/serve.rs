//! `codeskimr serve`: the local server, without opening a browser (blueprint 10.2, 4.3).

use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use codeskimr_application::compare::CompareLimits;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::level2::ConfirmationDesk;
use codeskimr_application::ports::{CredentialStore, WorkNotables};
use codeskimr_application::review::ReviewReaders;
use codeskimr_cli::GlobalOptions;
use codeskimr_codes::Coded as _;
use codeskimr_codes::ErrorCode;
use codeskimr_mcp::HttpService;
use codeskimr_secrets::{OsCredentialStore, OsKeystore};
use codeskimr_server::{
    CommandApi, EditorKeys, EditorSettings, PairingDesk, Server, UiOptions, UiSettings,
};
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::consts::{SHUTDOWN_GRACE, URL_SCHEME, WORK_TIMER_THREAD_NAME};
use crate::fresh_limits::FreshLimits;
use crate::job_watch::JobWatch;
use crate::locations::Locations;
use crate::retention::DailyPurge;
use crate::running::RunningScans;
use crate::wiring::{Secrets, index_runner, open_store, os_secrets, tool_checker};
use crate::work_scan_env::WorkScanEnv;
use crate::work_scanner::BaseWorkScanner;
use crate::work_timer::{TimerPorts, WorkTimer};
use crate::work_world::AppWorld;
use crate::{config_files, installation_token, mcp, principal, ui_commands};

/// Serves until the user interrupts the program. `listening` is called once with the address as
/// soon as the server answers.
///
/// The server listens on the loopback address and the port of `server.port`, nothing else
/// (blueprint S-04).
///
/// # Errors
/// - Any coded failure of the configuration.
/// - `SEC-402` or `SEC-601` if the keystore of the installation token cannot be used.
/// - `API-301` if the port is taken, `APP-901` if the runtime fails.
pub fn run(
    global: &GlobalOptions,
    locations: &Locations,
    listening: impl FnOnce(&str),
) -> Result<(), CodedError> {
    run_until(global, locations, listening, interrupted())
}

/// Like [`run`], but serves until `shutdown` completes instead of until Ctrl+C. The tray program
/// ends the server this way when the user picks "Quit".
///
/// # Errors
/// The same as [`run`].
pub fn run_until(
    global: &GlobalOptions,
    locations: &Locations,
    listening: impl FnOnce(&str),
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), CodedError> {
    let config = config_files::load(locations, global, None)?;
    let store = OsCredentialStore::new(OsKeystore);
    let secrets = os_secrets();
    let events = EventBus::new();
    // The UI and the MCP service refuse a second scan of a project together.
    let running = RunningScans::default();
    // One store for both: they share one usages index, which a level 2 import renews.
    let catalog = open_store(locations, &config)?;
    let parts = serving_parts(
        &catalog,
        &config,
        (global, locations),
        (events, &secrets),
        running.clone(),
    )?;
    block_on_then_stop(
        serve(&store, config.server.port, parts, listening, shutdown),
        // A level 2 run that is still going is cancelled the way `projects.cancel` does it.
        || running.cancel_all(SHUTDOWN_GRACE),
        SHUTDOWN_GRACE,
    )?
}

/// Runs `future` to its end on a runtime of its own and then stops the runtime, waiting at most
/// `grace` for the blocking tasks that are still running, after `cancel` has told the work that
/// can be cancelled to stop. Dropping the runtime instead would wait for them for good: a command
/// that is still running (an export, a statistic) would keep the program alive after "Quit" in the
/// tray.
fn block_on_then_stop<T>(
    future: impl Future<Output = T>,
    cancel: impl FnOnce(),
    grace: Duration,
) -> Result<T, CodedError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
    let output = runtime.block_on(future);
    cancel();
    runtime.shutdown_timeout(grace);
    Ok(output)
}

/// What the browser UI gets from the configuration. Without a built UI folder the server answers
/// the API only.
fn ui_options(config: &codeskimr_application::config::Config, locations: &Locations) -> UiOptions {
    let dir = locations.existing_dir(&config.ui.dir);
    if let Some(folder) = dir
        .as_deref()
        .filter(|folder| !is_inside(folder, &locations.data_dir))
    {
        // The folder is served to the browser of the user; one that lies outside the data folder
        // (a build folder, a shared drive) is worth a line in the log.
        tracing::warn!(ui_dir = %folder.display(), data_dir = %locations.data_dir.display());
    }
    UiOptions {
        dir,
        embedded: crate::embedded_ui::FILES,
        launch_lifetime: Duration::from_secs(u64::from(config.ui.launch_code_seconds)),
        settings: UiSettings {
            editor: EditorSettings {
                url_template: config.editor.url_template.clone(),
                allowed_schemes: config.editor.allowed_schemes.clone(),
            },
            default_theme: config.ui.default_theme.clone(),
            level2_poll_seconds: config.ui.level2_poll_seconds,
            level2_poll_max_seconds: config.ui.level2_poll_max_seconds,
            approximate_languages: config.ui.approximate_languages.clone(),
        },
    }
}

/// Whether `folder` lies in or below `base`, links resolved. A folder that cannot be resolved
/// counts as outside.
fn is_inside(folder: &std::path::Path, base: &std::path::Path) -> bool {
    match (folder.canonicalize(), base.canonicalize()) {
        (Ok(folder), Ok(base)) => folder.starts_with(base),
        _ => false,
    }
}

/// The UI and the MCP service of the running app, both over the one `catalog`: they share its
/// usages index, which a level 2 import through either renews (#358). The scans of both are
/// counted in `running`.
///
/// # Errors
/// A coded failure of the commands or of the MCP service.
pub(crate) fn serving_parts(
    catalog: &Arc<SqliteStore>,
    config: &Config,
    (global, locations): (&GlobalOptions, &Locations),
    (events, secrets): (EventBus, &Arc<Secrets>),
    running: RunningScans,
) -> Result<Parts, CodedError> {
    running.read_register_on_start(catalog.clone());
    let work = work_timer(
        (catalog, config),
        (global, locations),
        (&events, secrets, &running),
    );
    let watch = JobWatch::polling(catalog.clone(), events.clone(), running.clone());
    let (api, confirmation, pairing) = ui_commands::command_api_over(
        catalog,
        config,
        (global, locations),
        (events.clone(), Arc::clone(secrets)),
        (
            (None, running.clone()),
            ui_commands::Window::of_this_system(global),
        ),
    )?;
    Ok(Parts {
        ui: ui_options(config, locations),
        api,
        confirmation: Some(confirmation),
        editors: Some(editor_wiring(catalog, pairing)),
        mcp: Some(mcp_service(
            catalog,
            config,
            (global, locations),
            (&events, secrets),
            running,
        )?),
        events,
        token_lock: Some(locations.token_lock()),
        purge: Some(DailyPurge::daily(
            catalog.clone(),
            config.annotations.dismissed_retention_days,
        )),
        work,
        jobs: Some(watch),
    })
}

/// The MCP service over HTTP, sharing the scans and the limits of the running program.
fn mcp_service(
    catalog: &Arc<SqliteStore>,
    config: &Config,
    (global, locations): (&GlobalOptions, &Locations),
    (events, secrets): (&EventBus, &Arc<Secrets>),
    running: RunningScans,
) -> Result<HttpService, CodedError> {
    let limits = Arc::new(FreshLimits {
        global: global.clone(),
        locations: locations.clone(),
        started_with: config.level2.clone(),
    });
    mcp::http_service_sharing(
        Arc::clone(catalog),
        config,
        locations,
        (events.clone(), secrets),
        (running, limits),
    )
}

/// The timer of the work of agents over the catalog; `None` while the area is off (ADR 0315).
/// The scans of fetched tips run over the scans of bases of the browser, within `work.*` budgets.
fn work_timer(
    (catalog, config): (&Arc<SqliteStore>, &Config),
    (global, locations): (&GlobalOptions, &Locations),
    (events, secrets, running): (&EventBus, &Arc<Secrets>, &RunningScans),
) -> Option<WorkTimer> {
    if !config.work.enabled {
        return None;
    }
    let runner = index_runner(locations, &config.level2);
    let tools = match tool_checker(catalog, (locations, runner)) {
        Ok(tools) => tools,
        Err(error) => {
            tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
            return None;
        }
    };
    let env = WorkScanEnv {
        global: global.clone(),
        locations: locations.clone(),
        events: events.clone(),
        secrets: Arc::clone(secrets),
        tools,
        running: running.clone(),
    };
    let scans = crate::base_scan_service::service(Arc::new(env), catalog);
    WorkTimer::start(
        Arc::new(AppWorld::new(catalog, (locations, secrets))),
        TimerPorts {
            store: catalog.clone(),
            scanner: Arc::new(BaseWorkScanner::new(scans, &config.work, locations)),
            signals: catalog.clone(),
            notables: notable_counts(catalog, config, locations),
        },
        config.work.clone(),
    )
}

/// The count of what stands out in a work, over the comparison of two scans (ADR 0315).
fn notable_counts(
    catalog: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> Arc<dyn WorkNotables> {
    let roots = crate::project_roots::ProjectRoots::new(locations).with_groups(catalog.clone());
    Arc::new(codeskimr_screens::work_notable::WorkNotablePorts {
        works: catalog.clone(),
        signals: catalog.clone(),
        comparer: Arc::new(crate::scan_compare::comparer(catalog, config, roots)),
        window: CompareLimits::from(&config.compare).first_window(),
        reviews: ReviewReaders::over(catalog, Arc::new(codeskimr_parsing::Blake3Digest)),
    })
}

/// The check of editor keys and the desk of the pairing, over the catalog (ADR 0261).
pub(crate) fn editor_wiring(catalog: &Arc<SqliteStore>, pairing: Arc<PairingDesk>) -> EditorWiring {
    (
        Arc::new(EditorKeys::new(catalog.clone(), Arc::new(SystemClock))),
        pairing,
    )
}

/// What the server offers: the UI, the commands over REST and the events over the WebSocket. The
/// commands publish on the same bus the WebSocket streams.
pub(crate) struct Parts {
    pub ui: UiOptions,
    pub api: CommandApi,
    /// The desk of the level 2 confirmation window; `None` where no route for it is wanted.
    pub confirmation: Option<Arc<ConfirmationDesk>>,
    /// The desk of the pairing of editors (ADR 0261); `None` where no editor key is wanted.
    pub editors: Option<EditorWiring>,
    pub mcp: Option<HttpService>,
    pub events: EventBus,
    /// File that serialises the first start of several programs (`None`: no lock, for tests).
    pub token_lock: Option<PathBuf>,
    /// The timer that deletes expired dismissed alerts; it ends with the server (ADR 0068).
    pub purge: Option<DailyPurge>,
    /// The timer that polls the remotes for the work of agents; it runs only with `work.enabled`
    /// and ends with the server (ADR 0315).
    pub work: Option<WorkTimer>,
    /// The thread that reads the scans of other processes from the job register; it ends with the
    /// server (ADR 0120).
    pub jobs: Option<JobWatch>,
}

/// The keys of the editors and the desk of their pairing (ADR 0261).
pub(crate) type EditorWiring = (Arc<EditorKeys>, Arc<PairingDesk>);

/// What the server offers besides the commands: MCP, the window of the confirmation and the keys
/// of the editors; a part that is `None` is not offered.
fn offering(
    server: Server,
    (mcp, confirmation, editors): (
        Option<HttpService>,
        Option<Arc<ConfirmationDesk>>,
        Option<EditorWiring>,
    ),
) -> Server {
    let server = match mcp {
        Some(service) => server.with_mcp(service),
        None => server,
    };
    let server = match confirmation {
        Some(desk) => server.with_confirmation(desk),
        None => server,
    };
    match editors {
        Some((keys, desk)) => server.with_editors(keys, desk),
        None => server,
    }
}

/// Wires the server and runs it until `shutdown` completes.
pub(crate) async fn serve(
    store: &impl CredentialStore,
    port: u16,
    parts: Parts,
    listening: impl FnOnce(&str),
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), CodedError> {
    // Kept until the server ends, so the purge timer runs as long as the server does.
    let _purge = parts.purge;
    let _work = parts.work;
    let _jobs = parts.jobs;
    let token = match &parts.token_lock {
        Some(lock) => installation_token::load_or_create_locked(store, lock)?,
        None => installation_token::load_or_create(store)?,
    };
    let server = Server::new(
        parts.api,
        parts.events,
        principal::browser_client(),
        token,
        parts.ui,
    );
    let server = offering(server, (parts.mcp, parts.confirmation, parts.editors));
    let bound = server
        .bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .await?;
    let mut url = String::from(URL_SCHEME);
    url.push_str(&bound.address()?.to_string());
    ui_commands::mark_ready();
    listening(&url);
    bound.serve(shutdown).await
}

/// A server without any command, for the tests of the wiring.
#[cfg(test)]
pub(crate) fn bare_parts(ui: UiOptions) -> Parts {
    Parts {
        ui,
        mcp: None,
        confirmation: None,
        editors: None,
        api: CommandApi::new(std::sync::Arc::new(
            codeskimr_application::registry::Registry::new(),
        )),
        events: EventBus::new(),
        token_lock: None,
        purge: None,
        work: None,
        jobs: None,
    }
}

/// Completes when the user presses Ctrl+C. If the signal cannot be watched, the server runs on
/// until the process is ended another way.
async fn interrupted() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// The UI options of the shipped defaults, without a UI folder, for the tests of the wiring.
#[cfg(test)]
pub(crate) fn test_ui() -> UiOptions {
    let config = codeskimr_application::config::Config::defaults().unwrap();
    let locations = Locations {
        data_dir: std::path::PathBuf::new(),
        languages_dir: std::path::PathBuf::new(),
        user_config: None,
        bases: Vec::new(),
        program_dir: None,
    };
    ui_options(&config, &locations)
}

/// Runs the server of a test on a free port in a runtime of its own until `stopped` completes.
/// The address is sent to `found` as soon as the server answers.
#[cfg(test)]
pub(crate) fn serve_for_test(
    store: &impl CredentialStore,
    parts: Parts,
    found: &std::sync::mpsc::Sender<String>,
    stopped: tokio::sync::oneshot::Receiver<()>,
) -> Result<(), CodedError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
    let listening = |url: &str| found.send(url.to_owned()).unwrap();
    let shutdown = async {
        stopped.await.ok();
    };
    runtime.block_on(serve(store, 0, parts, listening, shutdown))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use codeskimr_secrets::KeystoreCredentials;
    use tokio::sync::oneshot::channel;

    use super::*;
    use crate::memory_keystore::Memory;

    fn get(url: &str, path: &str, host: &str) -> String {
        let address = url.trim_start_matches(URL_SCHEME);
        let mut stream = TcpStream::connect(address).unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    #[test]
    fn a_blocking_task_that_is_still_running_does_not_hold_the_stop() {
        let (running, is_running) = std::sync::mpsc::channel::<()>();
        let order = std::sync::Mutex::new(Vec::new());
        let started = std::time::Instant::now();
        let done = block_on_then_stop(
            async {
                // Never awaited, like a command that is still running when the user picks "Quit".
                drop(tokio::task::spawn_blocking(move || {
                    running.send(()).unwrap();
                    std::thread::sleep(Duration::from_secs(30));
                }));
                // The task has really started before the server ends.
                is_running.recv().unwrap();
                order.lock().unwrap().push("served");
                7
            },
            || order.lock().unwrap().push("cancelled"),
            Duration::from_millis(100),
        );
        assert_eq!(done.unwrap(), 7);
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(*order.lock().unwrap(), ["served", "cancelled"]);
    }

    #[test]
    fn the_server_listens_on_loopback_answers_and_stops() {
        let store = KeystoreCredentials::new(Memory::default());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (stop, stopped) = channel::<()>();
        let (found, url) = channel::<String>();
        let client = std::thread::spawn(move || {
            let url = runtime_free_wait(url);
            assert!(url.starts_with("http://127.0.0.1:"), "{url}");
            let own = url.trim_start_matches(URL_SCHEME).to_owned();
            let list = get(&url, "/api/v1/commands", &own);
            assert!(list.starts_with("HTTP/1.1 200"), "{list}");
            assert!(list.ends_with("[]"), "{list}");
            let foreign = get(&url, "/api/v1/commands", "evil.example");
            assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
            stop.send(()).unwrap();
        });
        runtime
            .block_on(serve(
                &store,
                0,
                bare_parts(test_ui()),
                |url| found.send(url.to_owned()).unwrap(),
                async {
                    stopped.await.ok();
                },
            ))
            .unwrap();
        client.join().unwrap();
    }

    fn runtime_free_wait(url: tokio::sync::oneshot::Receiver<String>) -> String {
        url.blocking_recv().unwrap()
    }
}

#[cfg(test)]
mod ui_folder_tests {
    use super::is_inside;

    #[test]
    fn a_ui_folder_is_inside_the_data_folder_only_below_it() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        let below = data.join("ui");
        let beside = root.path().join("ui");
        for folder in [&below, &beside] {
            std::fs::create_dir_all(folder).unwrap();
        }
        assert!(is_inside(&below, &data));
        assert!(!is_inside(&beside, &data));
        assert!(!is_inside(&root.path().join("missing"), &data));
    }
}
