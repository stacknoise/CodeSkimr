//! The command line of the proxy program: where to listen and which hosts to allow.

use std::net::{SocketAddr, TcpListener, ToSocketAddrs};

use crate::consts::{
    ALLOW_SEPARATOR, ALLOW_TEXT, BIND_TEXT, LISTEN_TEXT, LOG_LINE_END, OPTION_ALLOW, OPTION_LISTEN,
    READY_LINE, USAGE_TEXT,
};
use crate::{Allowlist, Proxy, SystemConnector, SystemResolver};

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    listen: String,
    hosts: Vec<String>,
}

/// Reads `--listen <host:port> --allow <host>[,<host>...]`, in either order, each exactly once.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Request, &'static str> {
    let mut args = args.into_iter();
    let (mut listen, mut allow) = (None, None);
    while let Some(option) = args.next() {
        let slot = match option.as_str() {
            OPTION_LISTEN => &mut listen,
            OPTION_ALLOW => &mut allow,
            _ => return Err(USAGE_TEXT),
        };
        if slot.is_some() {
            return Err(USAGE_TEXT);
        }
        *slot = Some(args.next().ok_or(USAGE_TEXT)?);
    }
    let (Some(listen), Some(allow)) = (listen, allow) else {
        return Err(USAGE_TEXT);
    };
    let hosts = allow.split(ALLOW_SEPARATOR).map(str::to_owned).collect();
    Ok(Request { listen, hosts })
}

/// The one specific address of `spec`. A wildcard (`0.0.0.0`, `::`) or a name with several
/// addresses is refused: the proxy listens on the side of the internal network only (ADR 0138,
/// rule 13), and the container has one address there.
fn listen_address(spec: &str) -> Result<SocketAddr, &'static str> {
    let addresses: Vec<SocketAddr> = spec.to_socket_addrs().map_err(|_| LISTEN_TEXT)?.collect();
    match addresses.as_slice() {
        [address] if !address.ip().is_unspecified() => Ok(*address),
        _ => Err(LISTEN_TEXT),
    }
}

/// Runs the proxy program with the arguments after the program name. It returns only with an
/// error: a proxy that is running does not return.
///
/// # Errors
/// The text to print when the arguments are wrong or the proxy cannot listen.
pub fn run(args: impl IntoIterator<Item = String>) -> Result<(), &'static str> {
    let request = parse_args(args)?;
    let allow = Allowlist::new(request.hosts.iter().map(String::as_str));
    if allow.is_empty() {
        return Err(ALLOW_TEXT);
    }
    let address = listen_address(&request.listen)?;
    let listener = TcpListener::bind(address).map_err(|_| BIND_TEXT)?;
    report_failure(READY_LINE);
    Proxy::new(allow, Box::new(SystemResolver), Box::new(SystemConnector)).serve(&listener);
    Ok(())
}

/// Writes the reason a start failed as one line to the standard error.
pub fn report_failure(text: &str) {
    let line = [text, LOG_LINE_END].concat();
    let _ignored = std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn both_options_are_needed_once() {
        let request = parse_args(args(&[
            "--allow",
            "a.example,b.example",
            "--listen",
            "h:3128",
        ]));
        assert_eq!(
            request,
            Ok(Request {
                listen: "h:3128".to_owned(),
                hosts: vec!["a.example".to_owned(), "b.example".to_owned()],
            })
        );
        for bad in [
            &["--listen", "h:1"][..],
            &["--allow", "a"],
            &["--listen", "h:1", "--listen", "h:2", "--allow", "a"],
            &["--listen", "h:1", "--allow"],
            &["--listen", "h:1", "--allow", "a", "--other"],
            &[],
        ] {
            assert_eq!(parse_args(args(bad)), Err(USAGE_TEXT), "{bad:?}");
        }
    }

    #[test]
    fn only_one_specific_address_is_a_place_to_listen() {
        assert_eq!(
            listen_address("10.1.2.3:3128"),
            Ok("10.1.2.3:3128".parse().unwrap())
        );
        assert_eq!(listen_address("0.0.0.0:3128"), Err(LISTEN_TEXT));
        assert_eq!(listen_address("[::]:3128"), Err(LISTEN_TEXT));
        assert_eq!(listen_address("no-port"), Err(LISTEN_TEXT));
    }

    #[test]
    fn a_list_without_a_valid_host_does_not_start() {
        let argv = args(&["--listen", "127.0.0.1:0", "--allow", "10.0.0.1,"]);
        assert_eq!(run(argv), Err(ALLOW_TEXT));
    }
}
