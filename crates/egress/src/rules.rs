//! The rules of the egress proxy (ADR 0138, amendment of 2026-12-04, points 2, 4 and 11 to 12).
//!
//! The proxy is the only way out of the internal network of a run. These functions decide what
//! it may connect to. They are plain functions of text and addresses, so tests pin every rule
//! without a network.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::consts::{
    EGRESS_ERROR_BAD_HOST, EGRESS_ERROR_IP_LITERAL, EGRESS_ERROR_MALFORMED,
    EGRESS_ERROR_NOT_LISTED, EGRESS_ERROR_PORT, HEX_PREFIX, HOST_LABEL_MAX_CHARS,
    HOST_LABEL_SEPARATOR, HOST_MAX_CHARS, HTTPS_PORT, HYPHEN, PORT_SEPARATOR,
    TARGET_FORBIDDEN_CHARS, ranges,
};

/// Why the proxy refuses a target.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The target is not `host:443`, or it holds a user info part, a path or a bracket.
    #[error("{}", EGRESS_ERROR_MALFORMED)]
    Malformed,
    /// Only port 443 is allowed.
    #[error("{}", EGRESS_ERROR_PORT)]
    Port,
    /// The host is an IP address, which the list never holds.
    #[error("{}", EGRESS_ERROR_IP_LITERAL)]
    IpLiteral,
    /// The host holds a character that a host name of the list cannot hold (also non-ASCII).
    #[error("{}", EGRESS_ERROR_BAD_HOST)]
    BadHost,
    /// The host is not on the list.
    #[error("{}", EGRESS_ERROR_NOT_LISTED)]
    NotListed,
}

/// A target that the proxy may connect to, after normalising.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The host name, normalised (lower case, without the dot at the end).
    pub host: String,
}

/// The hosts a run may reach, from the language pack and the owner's settings. Exact names only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowlist {
    hosts: Vec<String>,
}

impl Allowlist {
    /// A list from the given names. A name that is not a valid host name, or is an IP address,
    /// is dropped, so a mistake in a pack can only shorten the list.
    #[must_use]
    pub fn new<'a>(hosts: impl IntoIterator<Item = &'a str>) -> Self {
        let hosts = hosts
            .into_iter()
            .filter_map(|host| normalise_host(host).ok())
            .collect();
        Self { hosts }
    }

    /// Whether the list holds no host.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.hosts.is_empty()
    }

    /// Checks the target of a `CONNECT` request (`host:port`).
    ///
    /// # Errors
    /// [`Refusal`] with the reason when the proxy must not connect.
    pub fn check_connect(&self, target: &str) -> Result<Target, Refusal> {
        let (host, port) = split_target(target)?;
        let host = normalise_host(host)?;
        if port != HTTPS_PORT {
            return Err(Refusal::Port);
        }
        if self.hosts.contains(&host) {
            Ok(Target { host })
        } else {
            Err(Refusal::NotListed)
        }
    }
}

fn split_target(target: &str) -> Result<(&str, u16), Refusal> {
    if target.contains(TARGET_FORBIDDEN_CHARS) || target.chars().any(char::is_whitespace) {
        return Err(Refusal::Malformed);
    }
    let (host, port) = target
        .rsplit_once(PORT_SEPARATOR)
        .ok_or(Refusal::Malformed)?;
    if host.contains(PORT_SEPARATOR) {
        return Err(Refusal::IpLiteral);
    }
    let port = port.parse::<u16>().map_err(|_| Refusal::Malformed)?;
    Ok((host, port))
}

/// Normalises a host name: lower case, without the dot at the end. Only letters, digits and
/// hyphens in labels of at most 63 characters are valid; a name with other characters (also an
/// internationalised one, which must be given as punycode) is refused, as is an IP address.
fn normalise_host(host: &str) -> Result<String, Refusal> {
    let host = host
        .strip_suffix(HOST_LABEL_SEPARATOR)
        .unwrap_or(host)
        .to_ascii_lowercase();
    if host.parse::<IpAddr>().is_ok() || looks_like_ipv4(&host) {
        return Err(Refusal::IpLiteral);
    }
    let labels_ok = host.split(HOST_LABEL_SEPARATOR).all(valid_label);
    if host.is_empty() || host.len() > HOST_MAX_CHARS || !labels_ok {
        return Err(Refusal::BadHost);
    }
    Ok(host)
}

/// Whether the last label of the name is a number (`127.1`, `2130706433`) or a hexadecimal one
/// (`0x7f`): the resolver of many systems reads such a name as an IPv4 address.
fn looks_like_ipv4(host: &str) -> bool {
    host.rsplit(HOST_LABEL_SEPARATOR)
        .next()
        .is_some_and(|last| {
            let number =
                |digits: &str| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
            let hex = last.strip_prefix(HEX_PREFIX).is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit())
            });
            number(last) || hex
        })
}

fn valid_label(label: &str) -> bool {
    let edge = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    label.len() <= HOST_LABEL_MAX_CHARS
        && edge(label.chars().next())
        && edge(label.chars().last())
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == HYPHEN)
}

/// Whether the proxy must never connect to `address`, after the lookup of the name. The proxy
/// connects to exactly the address it checked.
///
/// Blocked: for IPv4 `0.0.0.0/8`, loopback, private, link-local (also 169.254.169.254),
/// carrier-grade NAT, `198.18.0.0/15`, multicast, `240.0.0.0/4` and broadcast; for IPv6 `::`,
/// `::1`, `fe80::/10`, `fc00::/7`, multicast, and the forms that embed an IPv4 address
/// (IPv4-mapped, IPv4-compatible, NAT64, 6to4, Teredo), each checked as the embedded address.
#[must_use]
pub fn is_blocked_address(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => blocked_v4(v4),
        IpAddr::V6(v6) => blocked_v6(v6),
    }
}

fn blocked_v4(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();
    let (cgnat_first, cgnat_mask, cgnat_value) = ranges::CGNAT;
    let (benchmark_first, benchmark_second) = ranges::BENCHMARK;
    address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_multicast()
        || address.is_broadcast()
        || address.is_unspecified()
        || first == ranges::THIS_NETWORK_FIRST_OCTET
        || first >= ranges::RESERVED_FIRST_OCTET_FROM
        || (first == cgnat_first && second & cgnat_mask == cgnat_value)
        || (first == benchmark_first
            && (benchmark_second..=ranges::BENCHMARK_SECOND_OCTET_LAST).contains(&second))
}

fn blocked_v6(address: Ipv6Addr) -> bool {
    if let Some(embedded) = embedded_v4(address) {
        return blocked_v4(embedded);
    }
    let segments = address.segments();
    let [first, ..] = segments;
    let (local_mask, local_value) = ranges::UNIQUE_LOCAL;
    let (link_mask, link_value) = ranges::LINK_LOCAL;
    address.is_unspecified()
        || address.is_loopback()
        || address.is_multicast()
        || first.to_be_bytes()[0] & local_mask == local_value
        || first & link_mask == link_value
}

/// The IPv4 address that an IPv6 address carries, for the forms that carry one.
fn embedded_v4(address: Ipv6Addr) -> Option<Ipv4Addr> {
    if let Some(mapped) = address.to_ipv4_mapped() {
        return Some(mapped);
    }
    let [first, second, third, fourth, fifth, sixth, high, low] = address.segments();
    let head = [first, second, third, fourth, fifth, sixth];
    if head == ranges::NAT64 {
        Some(octets_of(high, low))
    } else if first == ranges::SIX_TO_FOUR {
        Some(octets_of(second, third))
    } else if [first, second] == ranges::TEREDO {
        // Teredo hides the client address inverted in the last 32 bits.
        Some(octets_of(!high, !low))
    } else if head.iter().all(|segment| *segment == 0)
        && (high, low) != (0, 0)
        && (high, low) != (0, 1)
    {
        // IPv4-compatible (deprecated) `::a.b.c.d`; `::` and `::1` are not.
        Some(octets_of(high, low))
    } else {
        None
    }
}

fn octets_of(high: u16, low: u16) -> Ipv4Addr {
    let [first, second] = high.to_be_bytes();
    let [third, fourth] = low.to_be_bytes();
    Ipv4Addr::new(first, second, third, fourth)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Allowlist {
        Allowlist::new(["repo.maven.apache.org", "Plugins.Gradle.org."])
    }

    #[test]
    fn a_listed_host_on_443_passes_after_normalising() {
        for target in [
            "repo.maven.apache.org:443",
            "REPO.maven.apache.org.:443",
            "plugins.gradle.org:443",
        ] {
            assert!(list().check_connect(target).is_ok(), "{target}");
        }
    }

    #[test]
    fn everything_but_connect_to_a_listed_host_on_443_is_refused() {
        let cases = [
            ("repo.maven.apache.org:80", Refusal::Port),
            ("repo.maven.apache.org:8443", Refusal::Port),
            ("repo.maven.apache.org", Refusal::Malformed),
            ("http://repo.maven.apache.org/x", Refusal::Malformed),
            ("user@repo.maven.apache.org:443", Refusal::Malformed),
            ("repo.maven.apache.org:443/x", Refusal::Malformed),
            ("repo.maven.apache.org :443", Refusal::Malformed),
            ("[::1]:443", Refusal::Malformed),
            ("evil.example:443", Refusal::NotListed),
            ("maven.apache.org:443", Refusal::NotListed),
            ("repo.maven.apache.org.evil.example:443", Refusal::NotListed),
        ];
        for (target, why) in cases {
            assert_eq!(list().check_connect(target), Err(why), "{target}");
        }
    }

    #[test]
    fn an_ip_literal_or_a_non_ascii_name_is_refused() {
        for target in [
            "127.0.0.1:443",
            "192.168.65.254:443",
            "2130706433:443",
            "0x7f.1:443",
            "1.1.1.1.:443",
        ] {
            assert_eq!(
                list().check_connect(target),
                Err(Refusal::IpLiteral),
                "{target}"
            );
        }
        for target in [
            "m\u{fc}nchen.example:443",
            "-a.example:443",
            "a_b.example:443",
            ":443",
        ] {
            assert_eq!(
                list().check_connect(target),
                Err(Refusal::BadHost),
                "{target}"
            );
        }
    }

    #[test]
    fn a_mistake_in_the_list_only_shortens_it() {
        let list = Allowlist::new(["10.0.0.1", "ok.example", "bad name", ""]);
        assert!(list.check_connect("ok.example:443").is_ok());
        assert_eq!(list.check_connect("10.0.0.1:443"), Err(Refusal::IpLiteral));
        assert_eq!(list.hosts.len(), 1);
    }

    fn blocked(text: &str) -> bool {
        is_blocked_address(text.parse().unwrap())
    }

    #[test]
    fn the_addresses_of_the_host_and_the_lan_are_blocked() {
        for text in [
            "0.0.0.0",
            "0.1.2.3",
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.65.254",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.255",
            "198.18.0.1",
            "198.19.255.255",
            "224.0.0.1",
            "239.255.255.255",
            "240.0.0.1",
            "255.255.255.255",
        ] {
            assert!(blocked(text), "{text}");
        }
    }

    #[test]
    fn public_addresses_are_not_blocked() {
        for text in [
            "8.8.8.8",
            "151.101.1.1",
            "100.63.255.255",
            "100.128.0.1",
            "172.32.0.1",
            "198.20.0.1",
            "2606:4700:4700::1111",
        ] {
            assert!(!blocked(text), "{text}");
        }
    }

    #[test]
    fn ipv6_local_and_embedded_forms_are_blocked() {
        for text in [
            "::",
            "::1",
            "fe80::1",
            "febf::1",
            "fc00::1",
            "fd12::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:192.168.65.254",
            "64:ff9b::7f00:1",
            "64:ff9b::a9fe:a9fe",
            "2002:7f00:1::1",
            "2002:c0a8:4101::",
            "::7f00:1",
            "::a00:1",
        ] {
            assert!(blocked(text), "{text}");
        }
        // 2001:0:...: Teredo with the client address 127.0.0.1 inverted (80ff:fffe).
        assert!(blocked("2001:0:4136:e378:8000:63bf:80ff:fffe"));
        assert!(!blocked("::ffff:8.8.8.8"));
        assert!(!blocked("64:ff9b::808:808"));
        assert!(!blocked("2002:808:808::"));
    }
}
