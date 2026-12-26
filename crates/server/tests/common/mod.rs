//! A running server with test commands, and a minimal HTTP/1.1 client that can send any header.
#![cfg(test)]
#![allow(dead_code, missing_docs)]

pub mod editors;
pub mod log;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Registry, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_server::{
    CommandApi, EditorSettings, InstallationToken, Server, UiOptions, UiSettings,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub const TOKEN: &str = "csk_canary-installation-token-0123456789";

/// Reading commands need `read`, the others need the permission they are given.
const fn descriptor(id: &'static str, permission: Permission) -> CommandDescriptor {
    let key = "text";
    CommandDescriptor {
        id: CommandId::new(id),
        description_key: key,
        title_key: key,
        read_only: matches!(permission, Permission::Read | Permission::ReadSource),
        shortcut: Some("Mod+T"),
        permission,
    }
}

/// A command that only reads.
pub struct Echo;

impl Command for Echo {
    type Input = String;
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.echo", Permission::Read);

    fn execute(&self, request: Request<'_, Self>) -> Result<String, CodedError> {
        Ok(request.input.to_uppercase())
    }
}

/// A command that hands out source text.
pub struct Peek;

impl Command for Peek {
    type Input = ();
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.peek", Permission::ReadSource);

    fn execute(&self, _: Request<'_, Self>) -> Result<String, CodedError> {
        Ok("fn main() {}".to_owned())
    }
}

/// A command that changes something and counts its runs.
pub struct Wipe(pub Arc<AtomicUsize>);

impl Command for Wipe {
    type Input = ();
    type Output = usize;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.wipe", Permission::Scan);

    fn execute(&self, _: Request<'_, Self>) -> Result<usize, CodedError> {
        Ok(self.0.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

/// A command that fails with a registered code.
pub struct Missing;

impl Command for Missing {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.missing", Permission::Read);

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        Err(CodedError::new(ErrorCode::ProjectNotFound))
    }
}

/// A command that panics.
pub struct Explode;

impl Command for Explode {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.explode", Permission::Read);

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        panic!("canary-panic-text")
    }
}

/// A server on a free loopback port.
pub struct Running {
    pub address: SocketAddr,
    pub wipes: Arc<AtomicUsize>,
    pub events: EventBus,
}

/// Starts a server that runs every request as `principal` and has no UI.
pub async fn start(principal: Principal) -> Running {
    start_with(principal, None, Duration::from_secs(60)).await
}

/// The commands of the test server.
fn test_api(wipes: &Arc<AtomicUsize>) -> CommandApi {
    let mut registry = Registry::new();
    registry.register(Echo).unwrap();
    registry.register(Peek).unwrap();
    registry.register(Wipe(Arc::clone(wipes))).unwrap();
    registry.register(Missing).unwrap();
    registry.register(Explode).unwrap();
    let mut api = CommandApi::new(Arc::new(registry));
    api.expose::<Echo>().unwrap();
    api.expose::<Peek>().unwrap();
    api.expose::<Wipe>().unwrap();
    api.expose::<Missing>().unwrap();
    api.expose::<Explode>().unwrap();
    api
}

/// Starts a server that serves the UI in `dir`; its launch codes live for `lifetime`.
pub async fn start_with(
    principal: Principal,
    dir: Option<std::path::PathBuf>,
    lifetime: Duration,
) -> Running {
    let wipes = Arc::new(AtomicUsize::new(0));
    let events = EventBus::new();
    let server = test_server(&wipes, &events, principal, (dir, &[]), lifetime);
    run(server, wipes, events).await
}

/// Starts a server that serves the UI files compiled into the program.
pub async fn start_embedded(files: &'static [codeskimr_server::EmbeddedFile]) -> Running {
    let wipes = Arc::new(AtomicUsize::new(0));
    let events = EventBus::new();
    let server = test_server(
        &wipes,
        &events,
        owner(),
        (None, files),
        Duration::from_secs(60),
    );
    run(server, wipes, events).await
}

/// Starts a server with the MCP route, answered by [`Ping`].
pub async fn start_mcp(principal: Principal) -> Running {
    let wipes = Arc::new(AtomicUsize::new(0));
    let events = EventBus::new();
    let server = test_server(
        &wipes,
        &events,
        principal,
        (None, &[]),
        Duration::from_secs(60),
    );
    run(server.with_mcp(Ping), wipes, events).await
}

/// A request header that makes [`Ping`] refuse the body as the real service does for broken JSON.
pub const REFUSE_BODY: &str = "x-refuse-body";

/// The service behind `/mcp` in the tests: it answers every request with `pong`,
/// except a `GET` (405) and a request with [`REFUSE_BODY`] (415), both in plain text.
#[derive(Clone)]
pub struct Ping;

impl tower_service::Service<axum::extract::Request> for Ping {
    type Response = axum::response::Response;
    type Error = std::convert::Infallible;
    type Future = std::future::Ready<Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &mut self,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        std::task::Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: axum::extract::Request) -> Self::Future {
        let mut response = axum::response::Response::new(axum::body::Body::from("pong"));
        // Like the real service: a plain-text refusal for a method or a body it does not take.
        if request.method() == axum::http::Method::GET {
            *response.status_mut() = axum::http::StatusCode::METHOD_NOT_ALLOWED;
        } else if request.headers().contains_key(REFUSE_BODY) {
            *response.status_mut() = axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE;
        }
        std::future::ready(Ok(response))
    }
}

fn test_server(
    wipes: &Arc<AtomicUsize>,
    events: &EventBus,
    principal: Principal,
    ui: (
        Option<std::path::PathBuf>,
        &'static [codeskimr_server::EmbeddedFile],
    ),
    lifetime: Duration,
) -> Server {
    let mut options = ui_options();
    options.dir = ui.0;
    options.embedded = ui.1;
    options.launch_lifetime = lifetime;
    Server::new(
        test_api(wipes),
        events.clone(),
        principal,
        InstallationToken::from_token(TOKEN),
        options,
    )
}

/// UI options without a UI folder and with the default editor link.
pub fn ui_options() -> UiOptions {
    UiOptions {
        dir: None,
        embedded: &[],
        launch_lifetime: Duration::from_secs(60),
        settings: UiSettings {
            editor: EditorSettings {
                url_template: "vscode://file/{path}:{line}".to_owned(),
                allowed_schemes: vec!["vscode".to_owned()],
            },
            default_theme: "petrol".to_owned(),
            level2_poll_seconds: 2,
            level2_poll_max_seconds: 300,
            approximate_languages: vec!["python".to_owned()],
        },
    }
}

async fn run(server: Server, wipes: Arc<AtomicUsize>, events: EventBus) -> Running {
    run_as(server, (wipes, None), events).await
}

/// Starts `server` on a free port; with a peer every request counts as coming from that address.
pub async fn run_as(
    server: Server,
    (wipes, peer): (Arc<AtomicUsize>, Option<SocketAddr>),
    events: EventBus,
) -> Running {
    let bound = server.bind(([127, 0, 0, 1], 0).into()).await.unwrap();
    let address = bound.address().unwrap();
    tokio::spawn(async move {
        match peer {
            Some(peer) => bound.serve_as_peer(peer, std::future::pending()).await,
            None => bound.serve(std::future::pending()).await,
        }
    });
    Running {
        address,
        wipes,
        events,
    }
}

pub fn owner() -> Principal {
    Principal::limited(PermissionSet::all())
}

pub fn reader() -> Principal {
    Principal::limited(PermissionSet::none().with(Permission::Read))
}

/// What came back.
#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        let wanted = name.to_ascii_lowercase();
        let found = self
            .headers
            .iter()
            .find(|(key, _)| key.to_ascii_lowercase() == wanted);
        found.map(|(_, value)| value.as_str())
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap()
    }

    pub fn code(&self) -> String {
        self.json()["code"].as_str().unwrap().to_owned()
    }
}

/// One request to build.
pub struct Call<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub host: Option<String>,
    pub headers: Vec<(&'a str, String)>,
    pub body: Vec<u8>,
}

impl<'a> Call<'a> {
    pub fn get(path: &'a str) -> Self {
        Self::new("GET", path)
    }

    pub fn post(path: &'a str) -> Self {
        Self::new("POST", path)
    }

    pub fn new(method: &'a str, path: &'a str) -> Self {
        Self {
            method,
            path,
            host: None,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn host(mut self, host: &str) -> Self {
        self.host = Some(host.to_owned());
        self
    }

    pub fn header(mut self, name: &'a str, value: &str) -> Self {
        self.headers.push((name, value.to_owned()));
        self
    }

    pub fn token(self, token: &str) -> Self {
        self.header("Authorization", &format!("Bearer {token}"))
    }

    pub fn json(mut self, body: &str) -> Self {
        self.headers
            .push(("Content-Type", "application/json".to_owned()));
        self.body = body.as_bytes().to_vec();
        self
    }

    pub fn raw(mut self, content_type: &str, body: &[u8]) -> Self {
        self.headers.push(("Content-Type", content_type.to_owned()));
        self.body = body.to_vec();
        self
    }

    /// Sends the request to `server` and reads the whole answer.
    pub async fn send(self, server: &Running) -> Reply {
        let host = self
            .host
            .clone()
            .unwrap_or_else(|| server.address.to_string());
        let mut lines = vec![
            format!("{} {} HTTP/1.1", self.method, self.path),
            format!("Host: {host}"),
            "Connection: close".to_owned(),
        ];
        lines.extend(
            self.headers
                .iter()
                .map(|(name, value)| format!("{name}: {value}")),
        );
        lines.push(format!("Content-Length: {}", self.body.len()));
        let text = format!("{}\r\n\r\n", lines.join("\r\n"));
        let mut stream = TcpStream::connect(server.address).await.unwrap();
        stream.write_all(text.as_bytes()).await.unwrap();
        stream.write_all(&self.body).await.unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).await.unwrap();
        parse(&raw)
    }
}

fn parse(raw: &[u8]) -> Reply {
    let text = String::from_utf8_lossy(raw);
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    let mut lines = head.lines();
    let status = lines
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect();
    Reply {
        status,
        headers,
        body: body.to_owned(),
    }
}

/// Serves `bound` until the returned sender is used; the handle ends with the server.
pub fn serve_until_told(
    bound: codeskimr_server::BoundServer,
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<Result<(), CodedError>>,
) {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let task = tokio::spawn(bound.serve(async move {
        stopped.await.ok();
    }));
    (stop, task)
}
