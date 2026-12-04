use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use codeskimr_egress::{Allowlist, Connector, Proxy, Resolver};

struct Lookup(Vec<IpAddr>);

impl Resolver for Lookup {
    fn resolve(&self, _host: &str) -> io::Result<Vec<IpAddr>> {
        Ok(self.0.clone())
    }
}

struct ToEcho {
    echo: SocketAddr,
    asked: Arc<Mutex<Vec<SocketAddr>>>,
}

impl Connector for ToEcho {
    fn connect(&self, address: SocketAddr) -> io::Result<TcpStream> {
        self.asked.lock().unwrap().push(address);
        TcpStream::connect(self.echo)
    }
}

struct Fixture {
    proxy: SocketAddr,
    asked: Arc<Mutex<Vec<SocketAddr>>>,
}

/// An echo server for one connection.
fn echo() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buffer = [0_u8; 64];
            while let Ok(read) = stream.read(&mut buffer) {
                if read == 0 || stream.write_all(&buffer[..read]).is_err() {
                    break;
                }
            }
        }
    });
    address
}

/// A proxy for `allowed` that resolves every name to `answers`, serving one connection.
fn fixture(allowed: &[&str], answers: &[&str]) -> Fixture {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connector = ToEcho {
        echo: echo(),
        asked: Arc::clone(&asked),
    };
    let lookup = Lookup(answers.iter().map(|a| a.parse().unwrap()).collect());
    let proxy = Proxy::new(
        Allowlist::new(allowed.iter().copied()),
        Box::new(lookup),
        Box::new(connector),
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            proxy.handle(stream);
        }
    });
    Fixture {
        proxy: address,
        asked,
    }
}

/// What the proxy answers to `request`, as text (the reply up to the end of its head).
fn reply(fixture: &Fixture, request: &[u8]) -> String {
    let mut stream = TcpStream::connect(fixture.proxy).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(request).unwrap();
    let mut text = Vec::new();
    let _ = stream.read_to_end(&mut text);
    String::from_utf8_lossy(&text).into_owned()
}

fn status(reply: &str) -> &str {
    reply.lines().next().unwrap_or_default()
}

const CONNECT_OK: &[u8] = b"CONNECT repo.example:443 HTTP/1.1\r\nHost: repo.example:443\r\n\r\n";

#[test]
fn an_allowed_name_gets_a_tunnel_to_exactly_the_checked_address() {
    let fixture = fixture(&["repo.example"], &["10.0.0.5", "93.184.216.34"]);
    let mut stream = TcpStream::connect(fixture.proxy).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(CONNECT_OK).unwrap();
    let mut head = [0_u8; 39];
    stream.read_exact(&mut head).unwrap();
    assert!(String::from_utf8_lossy(&head).starts_with("HTTP/1.1 200"));
    stream.write_all(b"hello").unwrap();
    let mut back = [0_u8; 5];
    stream.read_exact(&mut back).unwrap();
    assert_eq!(&back, b"hello");
    let asked = fixture.asked.lock().unwrap().clone();
    assert_eq!(asked, ["93.184.216.34:443".parse::<SocketAddr>().unwrap()]);
}

#[test]
fn an_allowed_name_that_points_to_a_private_or_special_address_is_refused() {
    for answer in [
        "127.0.0.1",
        "10.1.2.3",
        "192.168.65.254",
        "169.254.169.254",
        "100.64.0.1",
        "::1",
        "fe80::1",
        "::ffff:10.0.0.1",
        "64:ff9b::a00:1",
    ] {
        let fixture = fixture(&["repo.example"], &[answer]);
        assert_eq!(
            status(&reply(&fixture, CONNECT_OK)),
            "HTTP/1.1 403 Forbidden",
            "{answer}"
        );
        assert!(fixture.asked.lock().unwrap().is_empty(), "{answer}");
    }
}

#[test]
fn only_connect_to_a_listed_host_on_port_443_is_served() {
    let public = &["93.184.216.34"];
    let cases: &[(&[u8], &str)] = &[
        (b"CONNECT other.example:443 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT repo.example:80 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT repo.example:8443 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT 93.184.216.34:443 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT [2001:db8::1]:443 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT user@repo.example:443 HTTP/1.1\r\n\r\n", "403"),
        (b"CONNECT repo.example HTTP/1.1\r\n\r\n", "403"),
        (
            b"GET http://repo.example/ HTTP/1.1\r\nHost: repo.example\r\n\r\n",
            "405",
        ),
        (b"POST / HTTP/1.1\r\n\r\n", "405"),
        (b"CONNECT repo.example:443\r\n\r\n", "400"),
        (b"CONNECT repo.example:443 HTTP/2\r\n\r\n", "400"),
        (b"CONNECT repo.example:443 HTTP/1.1 extra\r\n\r\n", "400"),
    ];
    for (request, code) in cases {
        let fixture = fixture(&["repo.example"], public);
        let answer = reply(&fixture, request);
        assert!(status(&answer).contains(code), "{request:?}: {answer}");
        assert!(fixture.asked.lock().unwrap().is_empty(), "{request:?}");
    }
}

#[test]
fn data_before_the_tunnel_is_open_and_a_huge_head_are_refused() {
    let fixture_a = fixture(&["repo.example"], &["93.184.216.34"]);
    let mut early = CONNECT_OK.to_vec();
    early.extend_from_slice(b"early data");
    assert!(status(&reply(&fixture_a, &early)).contains("400"));
    assert!(fixture_a.asked.lock().unwrap().is_empty());

    let fixture_b = fixture(&["repo.example"], &["93.184.216.34"]);
    let mut huge = b"CONNECT repo.example:443 HTTP/1.1\r\nX: ".to_vec();
    huge.extend(std::iter::repeat_n(b'a', 20_000));
    huge.extend_from_slice(b"\r\n\r\n");
    assert!(status(&reply(&fixture_b, &huge)).contains("431"));
    assert!(fixture_b.asked.lock().unwrap().is_empty());
}

#[test]
fn names_are_compared_after_normalising() {
    let fixture = fixture(&["repo.example"], &["93.184.216.34"]);
    let mut stream = TcpStream::connect(fixture.proxy).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .write_all(b"CONNECT REPO.Example.:443 HTTP/1.1\r\n\r\n")
        .unwrap();
    let mut head = [0_u8; 12];
    stream.read_exact(&mut head).unwrap();
    assert_eq!(&head, b"HTTP/1.1 200");
}

#[test]
fn at_the_limit_the_next_connection_gets_503() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connector = ToEcho {
        echo: echo(),
        asked,
    };
    let lookup = Lookup(vec!["93.184.216.34".parse().unwrap()]);
    let proxy = Proxy::new(
        Allowlist::new(["repo.example"]),
        Box::new(lookup),
        Box::new(connector),
    )
    .with_limit(1);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || proxy.serve(&listener));

    let mut first = TcpStream::connect(address).unwrap();
    first
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    first.write_all(CONNECT_OK).unwrap();
    let mut head = [0_u8; 12];
    first.read_exact(&mut head).unwrap();
    assert_eq!(&head, b"HTTP/1.1 200");

    let mut second = TcpStream::connect(address).unwrap();
    second
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut text = String::new();
    let _ = second.read_to_string(&mut text);
    assert!(status(&text).contains("503"), "{text}");
}
