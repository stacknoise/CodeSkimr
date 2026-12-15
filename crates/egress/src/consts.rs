//! Fixed values of the egress proxy rules.

/// Port of the only connections the egress proxy makes (HTTPS).
pub const HTTPS_PORT: u16 = 443;
/// Separates host and port in the target of a `CONNECT` request.
pub const PORT_SEPARATOR: char = ':';
/// Longest host name (RFC 1035) in characters.
/// Fixed limit (ADR 0221): RFC 1035 sets it.
pub const HOST_MAX_CHARS: usize = 253;
/// Longest label of a host name in characters.
/// Fixed limit (ADR 0221): RFC 1035 sets it.
pub const HOST_LABEL_MAX_CHARS: usize = 63;
/// Separates the labels of a host name.
pub const HOST_LABEL_SEPARATOR: char = '.';
/// Characters that make a target a user info part, a path or a bracketed address.
pub const TARGET_FORBIDDEN_CHARS: &[char] = &['@', '/', '\\', '?', '#', '[', ']', '%'];

/// Bit masks and prefixes of the address ranges that the proxy never connects to.
pub mod ranges {
    /// `0.0.0.0/8`.
    pub const THIS_NETWORK_FIRST_OCTET: u8 = 0;
    /// Carrier-grade NAT `100.64.0.0/10`: first octet and the mask on the second.
    pub const CGNAT: (u8, u8, u8) = (100, 0b1100_0000, 0b0100_0000);
    /// First octet from which `240.0.0.0/4` (reserved) and broadcast begin.
    pub const RESERVED_FIRST_OCTET_FROM: u8 = 240;
    /// Documentation, benchmarking and protocol assignments: first two octets.
    pub const BENCHMARK: (u8, u8) = (198, 18);
    /// The second octet of `198.18.0.0/15` is 18 or 19.
    pub const BENCHMARK_SECOND_OCTET_LAST: u8 = 19;
    /// IPv6 unique local `fc00::/7`: mask and value of the first byte.
    pub const UNIQUE_LOCAL: (u8, u8) = (0b1111_1110, 0b1111_1100);
    /// IPv6 link-local `fe80::/10`: mask and value of the first two bytes.
    pub const LINK_LOCAL: (u16, u16) = (0xffc0, 0xfe80);
    /// NAT64 `64:ff9b::/96`: the first six 16-bit segments.
    pub const NAT64: [u16; 6] = [0x0064, 0xff9b, 0, 0, 0, 0];
    /// 6to4 `2002::/16`: the first segment.
    pub const SIX_TO_FOUR: u16 = 0x2002;
    /// Teredo `2001::/32`: the first two segments.
    pub const TEREDO: [u16; 2] = [0x2001, 0];
}
/// The prefix of a hexadecimal number in the form of an IPv4 address.
pub const HEX_PREFIX: &str = "0x";
/// The hyphen in a label of a host name.
pub const HYPHEN: char = '-';

/// Message of `egress` error `Malformed`.
pub const EGRESS_ERROR_MALFORMED: &str = "the target is not a host and port";
/// Message of `egress` error `Port`.
pub const EGRESS_ERROR_PORT: &str = "only port 443 is allowed";
/// Message of `egress` error `IpLiteral`.
pub const EGRESS_ERROR_IP_LITERAL: &str = "the host is an IP address";
/// Message of `egress` error `BadHost`.
pub const EGRESS_ERROR_BAD_HOST: &str = "the host name is not valid";
/// Message of `egress` error `NotListed`.
pub const EGRESS_ERROR_NOT_LISTED: &str = "the host is not on the list";

/// The only method the proxy answers.
pub const METHOD_CONNECT: &str = "CONNECT";
/// The start of the protocol version in the request line.
pub const HTTP_VERSION_PREFIX: &str = "HTTP/1.";
/// Separates the parts of the request line.
pub const REQUEST_LINE_SEPARATOR: char = ' ';
/// Ends the head of a request.
pub const HEAD_END: &[u8] = b"\r\n\r\n";
/// Largest head of a request in bytes; a larger one is refused.
/// Fixed limit (ADR 0221): protects the proxy from endless request heads.
pub const HEAD_MAX_BYTES: usize = 8192;
/// Bytes read from the client at once.
/// Fixed limit (ADR 0221): internal read size, no user effect.
pub const READ_CHUNK_BYTES: usize = 1024;
/// Most connections the proxy serves at the same time; more are refused.
/// Fixed limit (ADR 0221): protects the proxy from too many open sockets.
pub const MAX_CONNECTIONS: usize = 64;
/// Seconds the client has to send the head of its request.
/// Fixed time (ADR 0221): a client that sends no head in time is dropped.
pub const HEAD_SECONDS: u64 = 10;
/// Seconds the proxy waits for the connection to the target.
/// Fixed time (ADR 0221): a target that does not answer in time is given up.
pub const CONNECT_SECONDS: u64 = 10;
/// Seconds without data in either direction after which a tunnel is closed.
/// Fixed time (ADR 0221): frees tunnels that nobody uses.
pub const IDLE_SECONDS: u64 = 120;
/// Longest part of a refused target that is written to the log, in characters.
/// Fixed limit (ADR 0221): keeps a hostile target name out of the log.
pub const LOG_TARGET_MAX_CHARS: usize = 260;
/// What the proxy writes before a refused target (one line on its standard error).
pub const LOG_REFUSED: &str = "refused ";

/// End of one log line.
pub const LOG_LINE_END: &str = "\n";
/// The reply that opens the tunnel.
pub const REPLY_ESTABLISHED: &[u8] = b"HTTP/1.1 200 Connection Established\r\n\r\n";
/// The reply to a request that is not a `CONNECT` request.
pub const REPLY_METHOD: &[u8] = b"HTTP/1.1 405 Method Not Allowed\r\nConnection: close\r\n\r\n";
/// The reply to a target that the proxy does not connect to.
pub const REPLY_FORBIDDEN: &[u8] = b"HTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\n";
/// The reply to a request that is malformed or sends data before the tunnel is open.
pub const REPLY_BAD: &[u8] = b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n";
/// The reply to a head that is too large.
pub const REPLY_TOO_LARGE: &[u8] =
    b"HTTP/1.1 431 Request Header Fields Too Large\r\nConnection: close\r\n\r\n";
/// The reply when the connection to the target fails.
pub const REPLY_UNREACHABLE: &[u8] = b"HTTP/1.1 502 Bad Gateway\r\nConnection: close\r\n\r\n";
/// The reply when the proxy serves as many connections as it may.
pub const REPLY_BUSY: &[u8] = b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n";

/// The option that names the address and port the proxy listens on.
pub const OPTION_LISTEN: &str = "--listen";
/// The option that names the allowed hosts, separated by commas.
pub const OPTION_ALLOW: &str = "--allow";
/// Separates the hosts of the list.
pub const ALLOW_SEPARATOR: char = ',';
/// What the program says when its arguments are wrong.
pub const USAGE_TEXT: &str =
    "usage: codeskimr-egress-proxy --listen <host:port> --allow <host>[,<host>...]";
/// What the program says when the address to listen on is not one single, specific address.
pub const LISTEN_TEXT: &str = "--listen must resolve to exactly one specific address (no wildcard)";
/// What the program says when the list holds no valid host.
pub const ALLOW_TEXT: &str = "--allow holds no valid host name";
/// What the program says when it cannot listen.
pub const BIND_TEXT: &str = "cannot listen on the address";

/// Milliseconds the accept loop waits after a failed `accept`, so a lasting error does not spin.
/// Fixed time (ADR 0221): avoids a busy loop on a lasting error.
pub const ACCEPT_ERROR_PAUSE_MS: u64 = 100;
/// Seconds a write to the client or the target may take before the connection is dropped.
/// Fixed time (ADR 0221): a stuck peer must not hold a connection.
pub const WRITE_SECONDS: u64 = 30;
/// The line the proxy writes to the standard error once it listens; the runner waits for it.
pub const READY_LINE: &str = "listening";
