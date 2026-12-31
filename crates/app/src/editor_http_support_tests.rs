//! Shared helpers of the editor HTTP tests: the parts of the real server over a catalog, and the
//! run of a client against it.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;

use codeskimr_application::events::EventBus;
use tokio::sync::oneshot;

use crate::confirm_window_http_tests::{counting_window, switched_on};
use crate::mcp::http_service;
use crate::mcp_http_tests::token_store;
use crate::running::RunningScans;
use crate::serve::{Parts, editor_wiring, serve_for_test, test_ui};
use crate::ui_commands::command_api_over;

/// The parts of the real server over a fresh catalog: UI, REST, MCP and the editor keys. `scan` gets
/// an API of its own over the same catalog, to fill it, and its result comes back with the parts.
pub(crate) fn server_parts<T>(
    data: &std::path::Path,
    scan: impl FnOnce(&Arc<codeskimr_server::CommandApi>) -> T,
) -> (Parts, T) {
    let (locations, global, config, catalog) = switched_on(data);
    let events = EventBus::new();
    let secrets = crate::memory_keystore::secrets();
    let make = || {
        command_api_over(
            &catalog,
            &config,
            (&global, &locations),
            (events.clone(), Arc::clone(&secrets)),
            (
                (None, RunningScans::default()),
                counting_window(&Arc::new(AtomicUsize::new(0))),
            ),
        )
        .unwrap()
    };
    let scanning = Arc::new(make().0);
    let (api, desk, pairing) = make();
    let scanned = scan(&scanning);
    let parts = Parts {
        ui: test_ui(),
        api,
        confirmation: Some(desk),
        editors: Some(editor_wiring(&catalog, pairing)),
        mcp: Some(http_service(&config, &locations, (events.clone(), &secrets)).unwrap()),
        events,
        token_lock: None,
        purge: None,
        work: None,
        jobs: None,
    };
    (parts, scanned)
}

/// Serves `parts` and runs `client` against its URL with the installation token on another thread;
/// the result of the client.
pub(crate) fn serve_and_run<T: Send + 'static>(
    parts: Parts,
    client: impl FnOnce(&str, &str) -> T + Send + 'static,
) -> T {
    let (store, token) = token_store();
    let (found, url) = channel::<String>();
    let (stop, stopped) = oneshot::channel::<()>();
    let client = std::thread::spawn(move || {
        let url = url.recv().unwrap();
        let result = client(&url, &token);
        stop.send(()).unwrap();
        result
    });
    serve_for_test(&store, parts, &found, stopped).unwrap();
    client.join().unwrap()
}
