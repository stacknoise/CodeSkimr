//! Which addresses count as local (ADR 0158 step 6, ADR 0187).

use codeskimr_shared::LOCALHOST_NAME;
use std::net::IpAddr;

use reqwest::Url;

use crate::consts::{BRACKET_CLOSE, BRACKET_OPEN, SCHEME_HTTP, SCHEME_HTTPS};

/// The address if it names this machine: a loopback IP address or `localhost`, with `http` or
/// `https`. Any other host is a remote provider and is refused for the local endpoint.
#[must_use]
pub fn loopback_url(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok()?;
    if url.scheme() != SCHEME_HTTP && url.scheme() != SCHEME_HTTPS {
        return None;
    }
    is_loopback_host(url.host_str()?).then_some(url)
}

/// Whether the host (an IPv6 address comes in brackets) is `localhost` or a loopback address.
fn is_loopback_host(host: &str) -> bool {
    let bare = host
        .trim_start_matches(BRACKET_OPEN)
        .trim_end_matches(BRACKET_CLOSE);
    if bare.eq_ignore_ascii_case(LOCALHOST_NAME) {
        return true;
    }
    bare.parse::<IpAddr>()
        .is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::loopback_url;

    #[test]
    fn only_loopback_hosts_are_local() {
        for local in [
            "http://127.0.0.1:11434",
            "http://localhost:8080",
            "http://[::1]:1234/",
            "https://127.5.5.5",
        ] {
            assert!(loopback_url(local).is_some(), "{local}");
        }
        for remote in [
            "http://192.168.1.5:11434",
            "http://example.com",
            "http://127.0.0.1.example.com",
            "http://localhost.example.com",
            "ftp://127.0.0.1",
            "http://user@evil.example/",
            "not a url",
        ] {
            assert!(loopback_url(remote).is_none(), "{remote}");
        }
    }
}
