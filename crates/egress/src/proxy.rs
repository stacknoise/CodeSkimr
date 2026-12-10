//! The proxy program (ADR 0138, amendment of 2026-12-04, points 2, 4 and 11 to 13).
//!
//! It answers `CONNECT host:443` for a host of the list and nothing else. It resolves the name
//! itself, refuses every address of a blocked range after the lookup and connects to exactly the
//! address it checked, with no second lookup. What the client sends before the tunnel is open is
//! refused, so no byte reaches a target before the target has passed every check.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::consts::{
    ACCEPT_ERROR_PAUSE_MS, CONNECT_SECONDS, HEAD_END, HEAD_MAX_BYTES, HEAD_SECONDS,
    HTTP_VERSION_PREFIX, HTTPS_PORT, IDLE_SECONDS, LOG_LINE_END, LOG_REFUSED, LOG_TARGET_MAX_CHARS,
    MAX_CONNECTIONS, METHOD_CONNECT, READ_CHUNK_BYTES, REPLY_BAD, REPLY_BUSY, REPLY_ESTABLISHED,
    REPLY_FORBIDDEN, REPLY_METHOD, REPLY_TOO_LARGE, REPLY_UNREACHABLE, REQUEST_LINE_SEPARATOR,
    WRITE_SECONDS,
};
use crate::{Allowlist, is_blocked_address};

/// Looks up the addresses of a host name.
pub trait Resolver: Send + Sync {
    /// All addresses of `host`.
    ///
    /// # Errors
    /// The error of the lookup.
    fn resolve(&self, host: &str) -> io::Result<Vec<IpAddr>>;
}

/// Opens the connection to a target.
pub trait Connector: Send + Sync {
    /// A connection to exactly `address`.
    ///
    /// # Errors
    /// The error of the connection.
    fn connect(&self, address: SocketAddr) -> io::Result<TcpStream>;
}

/// The resolver of the system.
pub struct SystemResolver;

impl Resolver for SystemResolver {
    fn resolve(&self, host: &str) -> io::Result<Vec<IpAddr>> {
        Ok((host, HTTPS_PORT)
            .to_socket_addrs()?
            .map(|address| address.ip())
            .collect())
    }
}

/// The connector of the system, with a time limit.
pub struct SystemConnector;

impl Connector for SystemConnector {
    fn connect(&self, address: SocketAddr) -> io::Result<TcpStream> {
        TcpStream::connect_timeout(&address, Duration::from_secs(CONNECT_SECONDS))
    }
}

/// Why a request does not get a tunnel; the reply says it, the log names a refused target.
#[derive(Debug)]
enum Reject {
    /// The client went away or the socket failed: no reply.
    Silent,
    /// Reply with this and close; the text is the refused target for the log, if there is one.
    Reply(&'static [u8], Option<String>),
}

/// The proxy: the list, the lookup and the way to connect.
pub struct Proxy {
    allow: Allowlist,
    resolver: Box<dyn Resolver>,
    connector: Box<dyn Connector>,
    active: AtomicUsize,
    max_connections: usize,
}

impl Proxy {
    /// A proxy for the hosts of `allow`.
    #[must_use]
    pub fn new(
        allow: Allowlist,
        resolver: Box<dyn Resolver>,
        connector: Box<dyn Connector>,
    ) -> Self {
        Self {
            allow,
            resolver,
            connector,
            active: AtomicUsize::default(),
            max_connections: MAX_CONNECTIONS,
        }
    }

    /// The same proxy, serving at most `max` connections at the same time.
    #[must_use]
    pub const fn with_limit(mut self, max: usize) -> Self {
        self.max_connections = max;
        self
    }

    /// Serves `listener` for ever, one thread for each connection, at most `MAX_CONNECTIONS` at
    /// the same time.
    pub fn serve(self, listener: &TcpListener) {
        let proxy = Arc::new(self);
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                std::thread::sleep(Duration::from_millis(ACCEPT_ERROR_PAUSE_MS));
                continue;
            };
            if proxy.active.fetch_add(1, Ordering::SeqCst) >= proxy.max_connections {
                proxy.active.fetch_sub(1, Ordering::SeqCst);
                let mut stream = stream;
                let _ignored = stream.set_write_timeout(Some(Duration::from_secs(WRITE_SECONDS)));
                let _ignored = stream.write_all(REPLY_BUSY);
                continue;
            }
            let proxy = Arc::clone(&proxy);
            std::thread::spawn(move || {
                proxy.handle(stream);
                proxy.active.fetch_sub(1, Ordering::SeqCst);
            });
        }
    }

    /// Serves one connection to its end.
    pub fn handle(&self, mut client: TcpStream) {
        let _ignored = client.set_write_timeout(Some(Duration::from_secs(WRITE_SECONDS)));
        match self.open_tunnel(&mut client) {
            Ok(upstream) => tunnel(&client, &upstream),
            Err(Reject::Reply(reply, refused)) => {
                let _ignored = client.write_all(reply);
                if let Some(target) = refused {
                    log_refused(&target);
                }
            }
            Err(Reject::Silent) => {}
        }
    }

    fn open_tunnel(&self, client: &mut TcpStream) -> Result<TcpStream, Reject> {
        let head = read_head(client)?;
        let target = parse_connect(&head)?;
        let refuse = |reply| Reject::Reply(reply, Some(target.to_owned()));
        let allowed = self
            .allow
            .check_connect(target)
            .map_err(|_| refuse(REPLY_FORBIDDEN))?;
        let addresses = self
            .resolver
            .resolve(&allowed.host)
            .map_err(|_| refuse(REPLY_UNREACHABLE))?;
        let address = addresses
            .into_iter()
            .find(|address| !is_blocked_address(*address))
            .ok_or_else(|| refuse(REPLY_FORBIDDEN))?;
        let upstream = self
            .connector
            .connect(SocketAddr::new(address, HTTPS_PORT))
            .map_err(|_| refuse(REPLY_UNREACHABLE))?;
        client
            .write_all(REPLY_ESTABLISHED)
            .map_err(|_| Reject::Silent)?;
        Ok(upstream)
    }
}

/// Reads the head of the request: up to its end, at most `HEAD_MAX_BYTES`. Anything after the end
/// is refused, because the client must wait for the reply before it sends data.
fn read_head(client: &mut TcpStream) -> Result<String, Reject> {
    let deadline = Instant::now() + Duration::from_secs(HEAD_SECONDS);
    let mut head = Vec::new();
    let mut chunk = [u8::default(); READ_CHUNK_BYTES];
    loop {
        // The whole head has `HEAD_SECONDS`, so a client that sends one byte at a time cannot
        // hold a place for long.
        let left = deadline
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or(Reject::Silent)?;
        client
            .set_read_timeout(Some(left))
            .map_err(|_| Reject::Silent)?;
        let read = client.read(&mut chunk).map_err(|_| Reject::Silent)?;
        if read == usize::default() {
            return Err(Reject::Silent);
        }
        head.extend_from_slice(chunk.get(..read).unwrap_or_default());
        if let Some(end) = head
            .windows(HEAD_END.len())
            .position(|window| window == HEAD_END)
        {
            if end + HEAD_END.len() != head.len() {
                return Err(Reject::Reply(REPLY_BAD, None));
            }
            return String::from_utf8(head).map_err(|_| Reject::Reply(REPLY_BAD, None));
        }
        if head.len() > HEAD_MAX_BYTES {
            return Err(Reject::Reply(REPLY_TOO_LARGE, None));
        }
    }
}

/// The target of a `CONNECT host:port HTTP/1.x` request line. Any other method, also a request
/// with an absolute URI (plain HTTP), is refused.
fn parse_connect(head: &str) -> Result<&str, Reject> {
    let line = head.lines().next().unwrap_or_default();
    let mut parts = line.split(REQUEST_LINE_SEPARATOR);
    let (method, target, version) = (parts.next(), parts.next(), parts.next());
    if method != Some(METHOD_CONNECT) {
        return Err(Reject::Reply(REPLY_METHOD, None));
    }
    match (target, version, parts.next()) {
        (Some(target), Some(version), None) if version.starts_with(HTTP_VERSION_PREFIX) => {
            Ok(target)
        }
        _ => Err(Reject::Reply(REPLY_BAD, None)),
    }
}

/// Copies in both directions until one side ends or nothing moves for `IDLE_SECONDS`.
fn tunnel(client: &TcpStream, upstream: &TcpStream) {
    let idle = Some(Duration::from_secs(IDLE_SECONDS));
    let _ignored = client.set_read_timeout(idle);
    let _ignored = upstream.set_read_timeout(idle);
    let write = Some(Duration::from_secs(WRITE_SECONDS));
    let _ignored = client.set_write_timeout(write);
    let _ignored = upstream.set_write_timeout(write);
    let (Ok(client_read), Ok(upstream_read)) = (client.try_clone(), upstream.try_clone()) else {
        return;
    };
    std::thread::scope(|scope| {
        scope.spawn(|| pipe(client_read, upstream));
        pipe(upstream_read, client);
    });
}

/// Copies `from` to `to`, then closes both so the other direction ends too.
fn pipe(mut from: TcpStream, to: &TcpStream) {
    let mut to_writer = to;
    let _ignored = io::copy(&mut from, &mut to_writer);
    let _ignored = to.shutdown(Shutdown::Both);
    let _ignored = from.shutdown(Shutdown::Both);
}

/// Writes one line to the standard error: the refused target, cut and with only printable ASCII.
fn log_refused(target: &str) {
    let shown: String = target
        .chars()
        .filter(char::is_ascii_graphic)
        .take(LOG_TARGET_MAX_CHARS)
        .collect();
    let line = [LOG_REFUSED, shown.as_str(), LOG_LINE_END].concat();
    let _ignored = io::stderr().write_all(line.as_bytes());
}
