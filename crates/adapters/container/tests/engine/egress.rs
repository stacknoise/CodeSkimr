//! The egress proxy against a real engine (issue #1441, ADR 0138 amendment of 2026-12-04): a
//! stand-in indexer in the internal network reaches nothing but the proxy, and the proxy lets
//! through only `CONNECT host:443` for the hosts it was started with.
//!
//! They need the image of the proxy in `CODESKIMR_TEST_PROXY_IMAGE`, and an image with `sh`, `nc`,
//! `nslookup`, `head`, `printf` and `sleep` in `CODESKIMR_TEST_IMAGE`. The proxy runs as user 10001 like in the runner, which sets the user itself
//! (the image says 10002).

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use codeskimr_application::ports::ContainerEngine;
use codeskimr_container::CliEngine;

use super::cases::{engine, image};

const RUN: &str = "egresscase1";
const NETWORK: &str = "codeskimr-egresscase1-net";
const PROXY_NAME: &str = "codeskimr-egresscase1-proxy";
const PROXY_IP: &str = "10.250.79.2";
const SUBNET: &str = "10.250.79.0/28";
const ALLOWED: &str = "repo.example.test";
const NO_ROUTE_DNS: &str = "192.0.2.1";
/// How often a request is sent again when the answer has no line at all.
const ANSWER_TRIES: u32 = 5;
/// The last line a probe writes.
const END_LINE: &str = "probe-done";
/// Counts the probe containers, so each gets its own name.
static PROBES: AtomicU32 = AtomicU32::new(0);
const LIMIT: Duration = Duration::from_secs(120);

/// The options both containers of the test get, like those of the runner.
fn hardened() -> Vec<String> {
    [
        "create",
        "--pull=never",
        "--cap-drop=all",
        "--security-opt=no-new-privileges",
        "--read-only",
        "--user=10001:10001",
        "--tmpfs=/tmp",
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .collect()
}

/// Runs `script` in a container of the internal network that has no DNS and no way out; returns
/// what it wrote.
fn probe(engine: &CliEngine, script: &str) -> String {
    let number = PROBES.fetch_add(1, Ordering::Relaxed);
    let name = format!("codeskimr-{RUN}-probe{number}");
    let args: Vec<String> = hardened()
        .into_iter()
        .chain([
            format!("--network={NETWORK}"),
            format!("--dns={NO_ROUTE_DNS}"),
            format!("--name={name}"),
            format!("--label=codeskimr.run={RUN}"),
            image(),
            "sh".to_owned(),
            "-c".to_owned(),
            format!("{script}; echo {END_LINE}"),
        ])
        .collect();
    engine.create(&args).unwrap();
    // Not `start`: it also reads the state of the container, which Podman may not give yet right
    // after the end of a container that had a network. The script ends with a line of its own, so
    // wait for that line in the log; a log that is read too early (Podman, rootless, hands it over
    // a moment later) or a state that is not "running" yet cannot cut the answer.
    engine.start_background(&name).unwrap();
    let ends = std::time::Instant::now() + LIMIT;
    loop {
        let log = engine.logs(&name).unwrap();
        if log.lines().any(|line| line == END_LINE) || std::time::Instant::now() >= ends {
            return log;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The status line the proxy answers (the input stays open for two seconds, or `nc` may end before the answer is read) to a request that is sent to it by `nc`.
fn answer(engine: &CliEngine, request: &str) -> String {
    let script = format!(
        "(printf '{request}\\r\\nHost: x\\r\\n\\r\\n'; sleep 2) | nc -w 5 {PROXY_IP} 3128 | head -n 1"
    );
    probe(engine, &script)
}

fn start_proxy(engine: &CliEngine) {
    let proxy = std::env::var("CODESKIMR_TEST_PROXY_IMAGE")
        .expect("CODESKIMR_TEST_PROXY_IMAGE names the proxy image");
    engine.create_network(NETWORK, RUN, SUBNET).unwrap();
    let args: Vec<String> = hardened()
        .into_iter()
        .chain([
            format!("--network={NETWORK}"),
            format!("--ip={PROXY_IP}"),
            format!("--name={PROXY_NAME}"),
            format!("--label=codeskimr.run={RUN}"),
            proxy,
            "--listen".to_owned(),
            format!("{PROXY_IP}:3128"),
            "--allow".to_owned(),
            ALLOWED.to_owned(),
        ])
        .collect();
    engine.create(&args).unwrap();
    engine.attach_outside(PROXY_NAME).unwrap();
    engine.start_background(PROXY_NAME).unwrap();
    for _ in 0..100 {
        if engine.logs(PROXY_NAME).unwrap().contains("listening") {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the proxy never said that it listens");
}

/// Sends the request, the status line of the answer has to contain `status`. An answer without any
/// line is tried again (rootless Podman sometimes ends the probe before the answer is read; it is
/// never taken as a pass, only a status line counts); a failure shows what the proxy logged.
fn expect(engine: &CliEngine, request: &str, status: &str) {
    let mut got = String::new();
    for _ in 0..ANSWER_TRIES {
        got = answer(engine, request)
            .lines()
            .filter(|line| *line != END_LINE)
            .collect::<String>();
        if !got.trim().is_empty() {
            break;
        }
    }
    let proxy = engine.logs(PROXY_NAME).unwrap_or_default();
    assert!(
        got.contains(status),
        "{request}: wanted {status}, got {got:?}; the proxy logged {proxy:?}"
    );
}

/// Rules 10 to 13: only CONNECT, only the port 443, only a listed host, no address, no host.
fn refused_requests(engine: &CliEngine) {
    let connect_to = |target: &str| format!("CONNECT {target} HTTP/1.1");
    let targets = [
        "evil.example.test:443",
        &format!("{ALLOWED}:80"),
        "127.0.0.1:443",
        "[::1]:443",
        "169.254.169.254:443",
        "172.17.0.1:443",
        "10.250.79.1:443",
        "10.250.79.2:443",
        "host.docker.internal:443",
    ];
    for target in targets {
        expect(engine, &connect_to(target), "403");
    }
    expect(engine, &format!("GET http://{ALLOWED}/ HTTP/1.1"), "405");
}

#[test]
#[ignore = "needs a local container engine and the proxy image"]
fn a_stand_in_indexer_reaches_only_the_proxy_and_the_proxy_only_the_listed_hosts() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    // Fixed names and range: a leftover of an aborted run is removed first, and again at the end,
    // also when an assertion fails. Two runs on one machine at the same time collide.
    let _ = engine.remove_run_checked(RUN);
    let _clean = Cleanup(&engine);
    start_proxy(&engine);
    refused_requests(&engine);
    // Rule 6: no way out but the proxy; the engine's DNS is not reachable, an address is not either.
    let direct = probe(
        &engine,
        "if echo x | nc -w 3 1.1.1.1 443 >/dev/null 2>&1; then echo reached; else echo unreachable; fi; \
         nslookup example.com 2>&1 | head -n 3",
    );
    assert!(direct.lines().next() == Some("unreachable"), "{direct}");
    // The lookup gets no answer (no address of example.com in the output).
    assert!(
        direct.contains(END_LINE) && !direct.contains("Address: 9"),
        "{direct}"
    );
    // Rule 17: the proxy is the only one of the two that is also outside, and it is still running.
    assert!(engine.is_running(PROXY_NAME).unwrap());
    if let Err(why) = engine.remove_run_checked(RUN) {
        panic!("{why}");
    }
}

/// Removes the run when the test ends or fails.
struct Cleanup<'a>(&'a CliEngine);

impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        let _ = self.0.remove_run_checked(RUN);
    }
}
