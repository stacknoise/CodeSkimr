//! A server for the end-to-end tests of the UI (`web/e2e`), started by Playwright:
//! `cargo test -p codeskimr e2e_server -- --ignored --nocapture`.
//!
//! It is the real server with the real launch file and the real exchange, over an in-memory
//! keystore, because a build machine has no keystore of the operating system. Nothing of it is in
//! the program: it exists only in the test build. The protocol is lines on standard output
//! (`E2E_URL=…`, `E2E_LAUNCH_FILE=…`) and on standard input (`launch` creates a new launch file,
//! `reset` removes the stored preferences of the user so that the next test starts as a new
//! installation, `wipe` removes every project so that a screen starts with an empty data folder,
//! the end of the input stops the server).

use std::io::{BufRead, Write, stdin, stdout};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use codeskimr_application::events::EventBus;
use codeskimr_application::ports::{ProjectCatalog, ProjectRemoval};
use codeskimr_cli::GlobalOptions;
use codeskimr_secrets::KeystoreCredentials;
use codeskimr_storage::SqliteStore;
use tokio::sync::oneshot;

use crate::e2e_work::{REMOTE_DONE_LINE, REMOTE_LINE, TestRemote, WORK_VARIABLE, work_parts};
use crate::mcp_http_tests::locations;
use crate::memory_keystore::Memory;
use crate::open::{Plan, Ready, launch};
use crate::running::RunningScans;
use crate::serve::{Parts, bare_parts, editor_wiring, serve_for_test, test_ui};
use crate::ui_commands::command_api_with_catalog;

const UI_DIR_VARIABLE: &str = "CODESKIMR_E2E_UI_DIR";
/// The setting that names the UI folder, so that the export command finds its page there.
const UI_DIR_KEY: &str = "ui.dir";
const LAUNCH_COMMAND: &str = "launch";
const RESET_COMMAND: &str = "reset";
const WIPE_COMMAND: &str = "wipe";
const BRANCH_COMMAND: &str = "remote_branch";
const COMMIT_COMMAND: &str = "remote_commit";
const RESET_DONE_LINE: &str = "E2E_RESET=done";
const WIPE_DONE_LINE: &str = "E2E_WIPE=done";
const CODE_LIFETIME: Duration = Duration::from_secs(60);

fn say(line: &str) {
    let mut out = stdout().lock();
    writeln!(out, "{line}").unwrap();
    out.flush().unwrap();
}

/// Removes every project, so that the next screen starts with an empty data folder.
fn wipe(catalog: &SqliteStore) {
    for overview in catalog.overviews().unwrap() {
        catalog.remove_project(overview.project.id).unwrap();
    }
}

/// Runs a line that works on the test remote (`remote_branch <name>`, `remote_commit <name>`);
/// false if the line is none.
fn remote_command(remote: &TestRemote, line: &str) -> bool {
    let Some((command, name)) = line.split_once(' ') else {
        return false;
    };
    match command {
        BRANCH_COMMAND => remote.branch(name),
        COMMIT_COMMAND => remote.add_commit(name),
        _ => return false,
    }
    say(REMOTE_DONE_LINE);
    true
}

/// Creates launch files on request and stops the server when the input ends.
fn serve_requests(
    (store, catalog): (&Arc<KeystoreCredentials<Memory>>, &SqliteStore),
    (port, data): (u16, &std::path::Path),
    (remote, stop): (Option<&TestRemote>, oneshot::Sender<()>),
) {
    let folder = tempfile::tempdir().unwrap();
    for line in stdin().lock().lines().map_while(Result::ok) {
        if line.trim() == RESET_COMMAND {
            // No file is the same as no choice.
            let _ = std::fs::remove_file(data.join(crate::ui_commands::PREFERENCES_FILE));
            say(RESET_DONE_LINE);
            continue;
        }
        if line.trim() == WIPE_COMMAND {
            wipe(catalog);
            say(WIPE_DONE_LINE);
            continue;
        }
        if remote.is_some_and(|remote| remote_command(remote, line.trim())) {
            continue;
        }
        if line.trim() != LAUNCH_COMMAND {
            continue;
        }
        let store = Arc::clone(store);
        let plan = Plan {
            port,
            lifetime: CODE_LIFETIME,
            dir: folder.path().to_path_buf(),
            browser: false,
            print_url: false,
        };
        thread::spawn(move || {
            let result = launch(&*store, &plan, |ready| {
                if let Ready::File { path, .. } = ready {
                    say(&format!("E2E_LAUNCH_FILE={}", path.display()));
                }
            });
            result.unwrap();
        });
    }
    stop.send(()).ok();
}

/// The server parts of the other screens: the commands over the catalog, no timer.
fn plain_parts(
    options: &GlobalOptions,
    data: &std::path::Path,
    events: EventBus,
    ui: codeskimr_server::UiOptions,
) -> (Parts, Arc<SqliteStore>) {
    let (api, catalog, pairing) = command_api_with_catalog(
        options,
        &locations(data),
        (events.clone(), crate::memory_keystore::secrets()),
        (None, RunningScans::default()),
    )
    .unwrap();
    // The route of the pairing of editors exists in this test server only because the test of the
    // editors tab redeems a code for real (issue #1969); the program wires it in `serve`.
    let parts = Parts {
        api,
        events,
        editors: Some(editor_wiring(&catalog, pairing)),
        ..bare_parts(ui)
    };
    (parts, catalog)
}

#[test]
#[ignore = "started by the end-to-end tests of web/"]
fn e2e_server() {
    let ui_dir = PathBuf::from(std::env::var(UI_DIR_VARIABLE).unwrap());
    let events = EventBus::new();
    let mut ui = test_ui();
    // The export command reads its page from the same folder: a test build embeds no UI.
    let options = GlobalOptions {
        overrides: vec![(
            UI_DIR_KEY.to_owned(),
            format!("{:?}", ui_dir.display().to_string()),
        )],
        ..GlobalOptions::default()
    };
    ui.dir = Some(ui_dir);
    let data = tempfile::tempdir().unwrap();
    let with_work = std::env::var_os(WORK_VARIABLE).is_some();
    let remote = with_work.then(TestRemote::create);
    let (parts, catalog) = if with_work {
        let (parts, catalog) = work_parts(&options, &locations(data.path()), events.clone());
        (Parts { ui, ..parts }, catalog)
    } else {
        plain_parts(&options, data.path(), events, ui)
    };
    let store = Arc::new(KeystoreCredentials::new(Memory::default()));
    let (stop, stopped) = oneshot::channel::<()>();
    let (found, url) = channel::<String>();
    let for_requests = Arc::clone(&store);
    let data_path = data.path().to_path_buf();
    let requests = thread::spawn(move || {
        let url = url.recv().unwrap();
        if let Some(remote) = &remote {
            say(&format!("{REMOTE_LINE}{}", remote.url()));
        }
        say(&format!("E2E_URL={url}"));
        let port = url.rsplit(':').next().unwrap().parse().unwrap();
        serve_requests(
            (&for_requests, &catalog),
            (port, &data_path),
            (remote.as_ref(), stop),
        );
    });
    serve_for_test(&*store, parts, &found, stopped).unwrap();
    requests.join().unwrap();
}
