//! The egress proxy against a real engine (issue #1441, ADR 0138 amendment of 2026-12-04): a
//! stand-in indexer in the internal network reaches nothing but the proxy, and the proxy lets
//! through only `CONNECT host:443` for the hosts it was started with.
//!
//! They need the image of the proxy in `CODESKIMR_TEST_PROXY_IMAGE`, and an image with `sh`, `nc`,
//! `nslookup`, `head` and `printf` in `CODESKIMR_TEST_IMAGE`.

use std::time::Duration;

use codeskimr_application::cancel::CancelToken;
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
const LIMIT: Duration = Duration::from_secs(30);

/// Runs `script` in a container of the internal network that has no DNS and no way out; returns
/// what it wrote.
fn probe(engine: &CliEngine, number: u32, script: &str) -> String {
    let name = format!("codeskimr-{RUN}-probe{number}");
    let args: Vec<String> = [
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
    .chain([
        format!("--network={NETWORK}"),
        format!("--dns={NO_ROUTE_DNS}"),
        format!("--name={name}"),
        format!("--label=codeskimr.run={RUN}"),
        image(),
        "sh".to_owned(),
        "-c".to_owned(),
        script.to_owned(),
    ])
    .collect();
    engine.create(&args).unwrap();
    engine.start(&name, LIMIT, &CancelToken::new()).unwrap();
    engine.logs(&name).unwrap()
}

/// The status line the proxy answers to a request that is sent to it by `nc`.
fn answer(engine: &CliEngine, number: u32, request: &str) -> String {
    let script = format!(
        "printf '{request}\\r\\nHost: x\\r\\n\\r\\n' | nc -w 5 {PROXY_IP} 3128 | head -n 1; true"
    );
    probe(engine, number, &script)
}

fn start_proxy(engine: &CliEngine) {
    let proxy = std::env::var("CODESKIMR_TEST_PROXY_IMAGE")
        .expect("CODESKIMR_TEST_PROXY_IMAGE names the proxy image");
    engine.create_network(NETWORK, RUN, SUBNET).unwrap();
    let args: Vec<String> = [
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

/// Sends the request, the status line of the answer has to contain `status`.
fn expect(engine: &CliEngine, number: u32, request: &str, status: &str) {
    let got = answer(engine, number, request);
    assert!(
        got.contains(status),
        "{request}: wanted {status}, got {got:?}"
    );
}

#[test]
#[ignore = "needs a local container engine and the proxy image"]
fn a_stand_in_indexer_reaches_only_the_proxy_and_the_proxy_only_the_listed_hosts() {
    let scratch = tempfile::tempdir().unwrap();
    let engine = engine(scratch.path());
    start_proxy(&engine);
    // Rule 10 to 13: only CONNECT, only the port 443, only a listed host, no address, no host.
    expect(&engine, 1, "CONNECT evil.example.test:443 HTTP/1.1", "403");
    expect(&engine, 2, &format!("CONNECT {ALLOWED}:80 HTTP/1.1"), "403");
    expect(&engine, 3, "CONNECT 127.0.0.1:443 HTTP/1.1", "403");
    expect(&engine, 4, "CONNECT 172.17.0.1:443 HTTP/1.1", "403");
    expect(
        &engine,
        5,
        "CONNECT host.docker.internal:443 HTTP/1.1",
        "403",
    );
    expect(&engine, 6, "CONNECT 10.250.79.2:443 HTTP/1.1", "403");
    expect(
        &engine,
        7,
        &format!("GET http://{ALLOWED}/ HTTP/1.1"),
        "405",
    );
    // Rule 6: no way out but the proxy; the engine's DNS is not reachable, an address is not either.
    let direct = probe(
        &engine,
        8,
        "nc -w 3 -z 1.1.1.1 443 && echo reached || echo unreachable; \
         nslookup example.com 2>&1 | head -n 3; true",
    );
    assert!(
        direct.contains("unreachable") && !direct.contains("reached\n"),
        "{direct}"
    );
    // Rule 17: the proxy is the only one of the two that is also outside, and it is still running.
    assert!(engine.is_running(PROXY_NAME).unwrap());
    if let Err(why) = engine.remove_run_checked(RUN) {
        panic!("{why}");
    }
}
