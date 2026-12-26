//! Fixed values of the local server: routes, header names and limits.

use std::time::Duration;

/// Route that lists the commands the caller may run.
pub const COMMANDS_PATH: &str = "/api/v1/commands";
/// Route that runs one command; `{id}` is the command id such as `scan.start`.
pub const COMMAND_PATH: &str = "/api/v1/commands/{id}";
/// Route of the WebSocket that streams the domain events.
pub const EVENTS_PATH: &str = "/api/v1/events";
/// Route that exchanges the launch code for the installation token (ADR 0028).
pub const EXCHANGE_PATH: &str = "/api/v1/session/exchange";
/// Path of the MCP endpoint (streamable HTTP, blueprint 10.4).
pub const MCP_PATH: &str = "/mcp";
/// Path of the MCP endpoint of one project (ADR 0295): the project is part of the address.
pub const MCP_PROJECT_PATH: &str = "/mcp/{project}";
/// Route that asks the server to open the console window of the level 2 confirmation. It is the
/// one route that starts a process, and it lies outside the command registry (ADR 0071).
pub const CONFIRM_WINDOW_PATH: &str = "/api/v1/level2/confirm-window";
/// Route with the settings the UI needs before it shows anything.
pub const UI_CONFIG_PATH: &str = "/api/v1/ui-config";
/// Start of every API path; what is below it and unknown is an API error, not a page.
pub const API_PREFIX: &str = "/api/";
/// The page every unknown path of the UI falls back to.
pub const INDEX_FILE: &str = "index.html";

/// Random bytes of a launch code: 128 bits (ADR 0028).
pub const LAUNCH_CODE_BYTES: usize = 16;
/// Bits in a hexadecimal digit.
pub const HEX_DIGIT_BITS: u32 = 4;
/// Hexadecimal digits that one byte takes.
pub const HEX_DIGITS_PER_BYTE: usize = 2;
/// Mask of the low hexadecimal digit of a byte.
pub const HEX_LOW_MASK: u8 = 0x0F;
/// Radix of hexadecimal digits.
pub const HEX_RADIX: u32 = 16;
/// Largest body of the exchange request: a small JSON object with the code.
/// Fixed limit (ADR 0221): a hostile body must stay small.
pub const MAX_EXCHANGE_BYTES: usize = 256;
/// Event name in the log when a launch code was created. The code itself is never logged.
pub const LOG_LAUNCH_CODE_ISSUED: &str = "launch_code_issued";
/// Largest body of the confirm-window request: a small JSON object with the project id.
/// Fixed limit (ADR 0221): a hostile body must stay small.
pub const MAX_CONFIRM_WINDOW_BYTES: usize = 256;
/// Event name in the log when a confirmation window was requested and opened.
pub const LOG_CONFIRM_WINDOW_OPENED: &str = "confirm_window_opened";
/// Event name in the log when a confirmation window was requested and refused.
pub const LOG_CONFIRM_WINDOW_REFUSED: &str = "confirm_window_refused";
/// Log event: a request of the UI to the server was answered with an error status.
pub const LOG_REQUEST_FAILED: &str = "request_failed";
/// The code field of that log line when the answer carried no registered code.
pub const LOG_NO_CODE: &str = "none";
/// The most characters of a request path in the log. The path comes from the caller, so a page
/// that sends requests blindly to the local port cannot fill the log with long lines.
pub const LOG_PATH_MAX_CHARS: usize = 120;
/// The end of a path that the log cut.
pub const LOG_CUT_MARK: &str = "…";
/// Event name in the log when a launch code was exchanged.
pub const LOG_LAUNCH_CODE_USED: &str = "launch_code_used";
/// Event name in the log when an exchange failed.
pub const LOG_LAUNCH_CODE_REFUSED: &str = "launch_code_refused";

/// Name of the header with which a browser says where a request comes from.
pub const FETCH_SITE_HEADER: &str = "sec-fetch-site";
/// Values of `Sec-Fetch-Site` that a request of this server's own page or of the address bar
/// has. A request from another site (`cross-site`, `same-site`) never does.
pub const FETCH_SITE_OWN: [&str; 2] = [FETCH_SITE_SAME_ORIGIN, FETCH_SITE_NONE];
/// The `Sec-Fetch-Site` value of a request that was typed or bookmarked. The pairing route accepts
/// this one and no header at all, nothing else (ADR 0261).
pub const FETCH_SITE_NONE: &str = "none";
/// The only `Sec-Fetch-Site` value that proves a request comes from the page of this server: the
/// proof of the UI (ADR 0153) does not accept a request without the header or typed into the bar.
pub const FETCH_SITE_SAME_ORIGIN: &str = "same-origin";

/// Name of the `Content-Security-Policy` header.
pub const CSP_HEADER: &str = "content-security-policy";
/// Directives of the policy that do not depend on the address (ADR 0028): everything from this
/// origin only, no inline script or style, no framing, no base tag, no form, no plug-in.
pub const CSP_FIXED: &str = "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'";
/// Separates the sources of a directive.
pub const CSP_SEPARATOR: char = ' ';
/// Start of the `connect-src` directive; the WebSocket addresses follow (Safari does not let
/// `'self'` cover `ws:`).
pub const CSP_CONNECT: &str = "; connect-src 'self'";
/// Scheme of the WebSocket addresses in `connect-src`.
pub const WEBSOCKET_SCHEME: &str = "ws://";
/// Name of the `Referrer-Policy` header and its value.
pub const REFERRER_HEADER: &str = "referrer-policy";
/// Value of the `Referrer-Policy` header.
pub const REFERRER_VALUE: &str = "no-referrer";
/// Name of the `Cross-Origin-Opener-Policy` header.
pub const OPENER_HEADER: &str = "cross-origin-opener-policy";
/// Value of the `Cross-Origin-Opener-Policy` header.
pub const OPENER_VALUE: &str = "same-origin";

/// Name of the `Permissions-Policy` header.
pub const PERMISSIONS_HEADER: &str = "permissions-policy";
/// Value of the `Permissions-Policy` header: the UI uses none of the browser features that ask
/// for a permission.
pub const PERMISSIONS_VALUE: &str = "camera=(), microphone=(), geolocation=(), payment=(), usb=()";

/// Media types of the files the UI consists of, by extension.
pub const MEDIA_TYPES: [(&str, &str); 11] = [
    ("html", "text/html; charset=utf-8"),
    ("js", "text/javascript; charset=utf-8"),
    ("mjs", "text/javascript; charset=utf-8"),
    ("css", "text/css; charset=utf-8"),
    ("json", "application/json"),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("ico", "image/x-icon"),
    ("woff2", "font/woff2"),
    ("txt", "text/plain; charset=utf-8"),
    ("map", "application/json"),
];
/// Media type of a file with an unknown extension.
pub const MEDIA_UNKNOWN: &str = "application/octet-stream";

/// Prefix of every token the installation hands out (ADR 0019): the log redaction matches it.
pub const TOKEN_PREFIX: &str = "csk_";
/// Scheme word in front of the token in the `Authorization` header.
pub const BEARER_SCHEME: &str = "Bearer ";

/// Separates the media type from its parameters in a `Content-Type` value.
pub const MEDIA_PARAMETER_SEPARATOR: char = ';';
/// Largest request body in bytes; a command input is small.
/// Fixed limit (ADR 0221): keeps a hostile or broken request from filling memory.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// Largest message a WebSocket client may send in bytes. The stream is one-way, so this is small.
/// Fixed limit (ADR 0221): a client of a one-way stream has nothing to send.
pub const MAX_SOCKET_MESSAGE_BYTES: usize = 1024;

/// Separates host name and port in a `Host` header.
pub const HOST_PORT_SEPARATOR: char = ':';
/// Scheme of an `Origin` header of this server; it speaks plain HTTP on the loopback address only.
pub const ORIGIN_SCHEME: &str = "http://";

/// Value of `Cache-Control` on every response: nothing is stored by caches or proxies.
pub const CACHE_CONTROL_VALUE: &str = "no-store";
/// Value of `X-Content-Type-Options` on every response.
pub const NO_SNIFF_VALUE: &str = "nosniff";
/// Name of the header that stops content sniffing.
pub const NO_SNIFF_HEADER: &str = "x-content-type-options";

/// Most connections the server holds at once. Further clients wait in the backlog of the
/// system until a slot is free; a connection that sends no request head gives its slot back
/// after `HEADER_READ_TIMEOUT`.
/// Fixed limit (ADR 0221): keeps a flood of clients from exhausting the file table.
pub const MAX_CONNECTIONS: usize = 256;
/// Most event streams (web sockets) at once; one more is refused with `API-502`.
/// Fixed limit (ADR 0221): keeps open streams from exhausting threads and memory.
pub const MAX_EVENT_STREAMS: usize = 16;
/// Events that wait for a slow client. A client that falls further behind is disconnected
/// (close code "try again later") and connects again, so memory per stream stays bounded.
pub const EVENT_BUFFER: usize = 256;
/// How long the server waits for open connections after it was told to stop.
/// Fixed time (ADR 0221): internal timing of the stop, a user gains nothing from changing it.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
/// How long a client may take to send the head of a request before the connection is closed.
/// Fixed limit (ADR 0221): drops a client that sends its request head too slowly (slow-loris guard).
pub const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// Seconds a client is told to wait before it asks again after `API-502` (`Retry-After`).
pub const RETRY_AFTER_SECONDS: &str = "5";
/// How long a client may take to send the body of a request.
/// Fixed limit (ADR 0221): drops a client that sends its request body too slowly.
pub const BODY_READ_TIMEOUT: Duration = Duration::from_secs(30);
/// How long one message to a WebSocket client may take before the client is dropped.
/// Fixed limit (ADR 0221): drops a stream client that does not read.
pub const SOCKET_SEND_TIMEOUT: Duration = Duration::from_secs(10);
/// A send that takes longer than this counts as slow against the budget of the stream. Faster
/// sends cost nothing, so a client that always takes just under this time is not dropped by the
/// budget; the ping and the idle limit cover it.
pub const SOCKET_SLOW_SEND: Duration = Duration::from_secs(1);
/// The most time one event stream may spend in slow sends in total before it is dropped. A client
/// that reads just fast enough to beat `SOCKET_SEND_TIMEOUT` cannot hold a place for long. The
/// budget never expires: a very long stream on a bad network is dropped once and connects again.
pub const SOCKET_SLOW_BUDGET: Duration = Duration::from_secs(30);
/// How often an idle event stream sends a ping, so that a client that left is noticed.
/// Fixed time (ADR 0221): internal timing of the stream keep-alive.
pub const SOCKET_PING_INTERVAL: Duration = Duration::from_secs(20);
/// How long an event stream may hear nothing from the client, not even an answer to a ping.
/// Fixed limit (ADR 0221): drops a stream client that has left without closing.
pub const SOCKET_IDLE_LIMIT: Duration = Duration::from_secs(90);
/// Reason text of the close frame of a stream that was cut off.
pub const SOCKET_CLOSE_REASON: &str = "stream ended";
/// Pause after a failed `accept` so that a full file table does not spin the loop.
/// Fixed time (ADR 0221): internal timing of the accept loop.
pub const ACCEPT_RETRY: Duration = Duration::from_millis(100);

/// How often the thread that carries events to a socket checks whether the socket is gone.
/// Fixed time (ADR 0221): internal timing of the event thread.
pub const EVENT_POLL: Duration = Duration::from_millis(200);
/// Name of the thread that carries events to a socket.
pub const EVENT_THREAD_NAME: &str = "codeskimr-events";

/// Reason of a stopped scan on the wire: the user cancelled it.
pub const REASON_CANCELLED: &str = "cancelled";
/// Reason of a stopped scan on the wire: a stage failed.
pub const REASON_FAILED: &str = "failed";

/// Separates the segments of a request path.
pub const SEGMENT_SEPARATOR: char = '/';
/// Separates a file name from its extension.
pub const EXTENSION_SEPARATOR: char = '.';
/// Characters besides letters and digits that a path segment may hold.
pub const SEGMENT_EXTRA: [char; 3] = ['.', '_', '-'];

/// Route that pairs an editor with the app: the one place where a short code is exchanged for an
/// editor key. It lies outside the command registry (ADR 0261, decision 4).
pub const PAIR_PATH: &str = "/api/v1/editors/pair";
/// Start of the path of a command call; an editor key is accepted nowhere else (ADR 0261).
pub const COMMAND_RUN_PREFIX: &str = "/api/v1/commands/";
/// Start of every editor key (ADR 0261); the log redaction of S-01 masks it.
pub const EDITOR_KEY_PREFIX: &str = "cske_";
/// Random bytes of an editor key: 256 bits (ADR 0261).
pub const EDITOR_KEY_BYTES: usize = 32;
/// Hexadecimal digits of an editor key after the prefix.
pub const EDITOR_KEY_HEX_LEN: usize = 64;
/// Most editor keys that are valid at once (`EDT-501`).
/// Fixed limit (ADR 0221): bounds the keys a pairing can add.
pub const EDITOR_KEYS_MAX_LIVE: u32 = 16;
/// A key notes its last use at most this often, in seconds.
/// Fixed time (ADR 0221): one write a minute, however busy the editor is.
pub const EDITOR_TOUCH_GAP_SECONDS: i64 = 60;
/// Largest body of the pairing request: a small JSON object with code, name and kind.
/// Fixed limit (ADR 0221): a hostile body must stay small.
pub const MAX_PAIR_BYTES: usize = 1024;
/// Most characters of the name of an editor.
/// Fixed limit (ADR 0221): bounds what the pairing route stores.
pub const EDITOR_NAME_MAX_CHARS: usize = 64;
/// The characters of a pairing code: digits and capital letters without look-alikes (no 0, 1, I
/// or O), 32 of them, so that each character carries 5 bits.
pub const PAIRING_ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
/// Characters of a pairing code: 8 of 5 bits are 40 bits.
pub const PAIRING_CODE_LEN: usize = 8;
/// Mask of the 5 bits of one character of a pairing code.
pub const PAIRING_CHAR_MASK: u8 = 0x1F;
/// How long a pairing code is valid, in seconds.
/// Fixed time (ADR 0221): short, so that a code seen on the screen is of little use.
pub const PAIRING_CODE_LIFETIME_SECONDS: i64 = 120;
/// Wrong pairing codes within the window that start the pause.
/// Fixed limit (ADR 0221): with 40 bits per code, five tries do not find one.
pub const PAIRING_WRONG_LIMIT: u32 = 5;
/// The window in which wrong pairing codes are counted, in seconds.
/// Fixed time (ADR 0221): the window of the limit of wrong codes.
pub const PAIRING_WINDOW_SECONDS: i64 = 600;
/// How long the pairing is paused after too many wrong codes, in seconds.
/// Fixed time (ADR 0221): the pause after too many wrong codes.
pub const PAIRING_PAUSE_SECONDS: i64 = 600;
/// The state of the pairing is written to the catalog at most this often, in seconds, besides
/// when the pause starts.
/// Fixed time (ADR 0221): a caller without a key cannot cause a write per request.
pub const PAIRING_SAVE_GAP_SECONDS: i64 = 60;
/// Event name in the log when an editor was paired. The key and the code are never logged.
pub const LOG_EDITOR_PAIRED: &str = "editor_paired";
/// Event name in the log when a pairing request was refused.
pub const LOG_EDITOR_PAIRING_REFUSED: &str = "editor_pairing_refused";
/// Event name in the log when the pause of the pairing started.
pub const LOG_EDITOR_PAIRING_PAUSED: &str = "editor_pairing_paused";
/// Event name in the log when the state of the pairing could not be written.
pub const LOG_EDITOR_PAIRING_STATE_LOST: &str = "editor_pairing_state_not_saved";
/// Event name in the log when a key was used; the log names the number of the key only.
pub const LOG_EDITOR_KEY_USED: &str = "editor_key_used";
