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
/// Allowed names whose lookup gives an address in a blocked range (the rebinding fixture).
const REBIND_PRIVATE: &str = "rebind-private.example.test";
const REBIND_LOOPBACK: &str = "rebind-loopback.example.test";
const REBIND_METADATA: &str = "rebind-metadata.example.test";
/// An address of TEST-NET-2: not blocked by the proxy, not routed on the internet, so a fixture
/// server there stands for a public host.
const FIXTURE_NETWORK: &str = "codeskimr-egresscase1-fixture";
const FIXTURE_SUBNET: &str = "198.51.100.0/28";
const FIXTURE_IP: &str = "198.51.100.3";
const FIXTURE_NAME: &str = "codeskimr-egresscase1-fixture-server";
const FIXTURE_WORD: &str = "fixture-ok";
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

/// The program of the engine under test, like the one the adapter starts.
fn program() -> &'static str {
    match std::env::var("CODESKIMR_TEST_ENGINE").as_deref() {
        Ok("podman") => "podman",
        _ => "docker",
    }
}

/// The normal network of the engine.
fn outside_network() -> &'static str {
    if program() == "podman" {
        "podman"
    } else {
        "bridge"
    }
}

/// Runs the engine program with `args` and returns what it printed; a failure is a failed test.
fn cli(args: &[&str]) -> String {
    let output = std::process::Command::new(program())
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A server on port 443 at an address that is not blocked, in a network of its own that the proxy
/// joins: it stands for a public host that the proxy may reach.
fn start_fixture(engine: &CliEngine) {
    let label = format!("codeskimr.run={RUN}");
    cli(&[
        "network",
        "create",
        "--label",
        &label,
        &format!("--subnet={FIXTURE_SUBNET}"),
        FIXTURE_NETWORK,
    ]);
    let server = format!("while true; do echo {FIXTURE_WORD} | nc -l -p 443; done");
    let args: Vec<String> = hardened()
        .into_iter()
        .chain([
            "--cap-add=NET_BIND_SERVICE".to_owned(),
            format!("--network={FIXTURE_NETWORK}"),
            format!("--ip={FIXTURE_IP}"),
            format!("--name={FIXTURE_NAME}"),
            format!("--label={label}"),
            image(),
            "sh".to_owned(),
            "-c".to_owned(),
            server,
        ])
        .collect();
    engine.create(&args).unwrap();
    engine.start_background(FIXTURE_NAME).unwrap();
}

/// Runs `script` in a container of the internal network that has no DNS and no way out; returns
/// what it wrote.
fn probe(engine: &CliEngine, script: &str) -> String {
    probe_with(engine, script, &[format!("--dns={NO_ROUTE_DNS}")], NETWORK)
}

/// Like [`probe`], with the DNS option and the network of the caller.
fn probe_with(engine: &CliEngine, script: &str, dns: &[String], network: &str) -> String {
    let number = PROBES.fetch_add(1, Ordering::Relaxed);
    let name = format!("codeskimr-{RUN}-probe{number}");
    let args: Vec<String> = hardened()
        .into_iter()
        .chain([format!("--network={network}")])
        .chain(dns.iter().cloned())
        .chain([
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
    start_fixture(engine);
    let args: Vec<String> = hardened()
        .into_iter()
        .chain([
            format!("--network={NETWORK}"),
            format!("--ip={PROXY_IP}"),
            format!("--name={PROXY_NAME}"),
            format!("--label=codeskimr.run={RUN}"),
            format!("--add-host={ALLOWED}:{FIXTURE_IP}"),
            format!("--add-host={REBIND_PRIVATE}:10.250.79.1"),
            format!("--add-host={REBIND_LOOPBACK}:127.0.0.1"),
            format!("--add-host={REBIND_METADATA}:169.254.169.254"),
            proxy,
            "--listen".to_owned(),
            format!("{PROXY_IP}:3128"),
            "--allow".to_owned(),
            [ALLOWED, REBIND_PRIVATE, REBIND_LOOPBACK, REBIND_METADATA].join(","),
        ])
        .collect();
    engine.create(&args).unwrap();
    engine.attach_outside(PROXY_NAME).unwrap();
    cli(&["network", "connect", FIXTURE_NETWORK, PROXY_NAME]);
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

/// Rule 17, rebinding: names that are on the list but give an address of a blocked range get no
/// tunnel (the lookup happens in the proxy, after the check of the name).
fn refused_rebinding(engine: &CliEngine) {
    for name in [REBIND_PRIVATE, REBIND_LOOPBACK, REBIND_METADATA] {
        expect(engine, &format!("CONNECT {name}:443 HTTP/1.1"), "403");
    }
}

/// Rule 17, the positive case: the listed name on port 443 gets a tunnel to the fixture server.
fn allowed_name_gets_a_tunnel(engine: &CliEngine) {
    let script = format!(
        "(printf 'CONNECT {ALLOWED}:443 HTTP/1.1\\r\\nHost: x\\r\\n\\r\\n'; sleep 2) | nc -w 5 {PROXY_IP} 3128 | head -n 4"
    );
    let mut got = String::new();
    for _ in 0..ANSWER_TRIES {
        got = probe(engine, &script);
        if got.contains(FIXTURE_WORD) {
            return;
        }
    }
    let proxy = engine.logs(PROXY_NAME).unwrap_or_default();
    panic!("no tunnel to the fixture: got {got:?}; the proxy logged {proxy:?}");
}

/// Rule 14: the stand-in indexer, which has no DNS server, gets no answer to a name or a TXT
/// query. On Docker the built-in DNS of an internal network is checked too.
fn dns_is_no_way_out(engine: &CliEngine) {
    let script = "for type in A TXT; do \
        if nslookup -type=$type example.com >/dev/null 2>&1; then echo resolved-$type; else echo failed-$type; fi; \
        done";
    let none = probe(engine, script);
    assert!(
        none.contains("failed-A") && none.contains("failed-TXT") && !none.contains("resolved"),
        "{none}"
    );
    if program() == "docker" {
        let builtin = probe_with(engine, script, &[], NETWORK);
        assert!(!builtin.contains("resolved"), "{builtin}");
    }
}

/// Rule 17: the proxy does not listen on its address in the normal network, so a container there
/// does not reach it.
fn proxy_is_closed_to_the_outside(engine: &CliEngine) {
    let format = "{{range $name, $net := .NetworkSettings.Networks}}{{if ne $name \"codeskimr-egresscase1-net\"}}{{$net.IPAddress}} {{end}}{{end}}";
    let addresses = cli(&["inspect", "--format", format, PROXY_NAME]);
    let outside: Vec<&str> = addresses
        .split_whitespace()
        .filter(|ip| !ip.is_empty() && *ip != FIXTURE_IP)
        .collect();
    assert!(
        !outside.is_empty(),
        "the proxy has no address outside: {addresses:?}"
    );
    for ip in outside {
        let script = format!(
            "if (printf 'CONNECT {ALLOWED}:443 HTTP/1.1\\r\\n\\r\\n'; sleep 1) | nc -w 3 {ip} 3128 | head -n 1 | grep -q HTTP; then echo reached; else echo closed; fi"
        );
        let got = probe_with(engine, &script, &[], outside_network());
        assert!(got.lines().next() == Some("closed"), "{ip}: {got}");
    }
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
    refused_rebinding(&engine);
    allowed_name_gets_a_tunnel(&engine);
    dns_is_no_way_out(&engine);
    proxy_is_closed_to_the_outside(&engine);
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
