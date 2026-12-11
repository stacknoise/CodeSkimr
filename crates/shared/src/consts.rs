//! The shared values themselves.

/// Route that creates (`POST`) and reports (`GET`) the one-time launch code (ADR 0030); the server
/// serves it and the program calls it to open the browser.
pub const LAUNCH_CODE_PATH: &str = "/api/v1/session/launch-code";
/// Loopback address of the local server; the server listens on it and the clients may reach plain
/// HTTP only there.
pub const LOOPBACK_HOST: &str = "127.0.0.1";
/// The file that makes a folder a language pack; the pack loader reads it and the program checks
/// for it when it unpacks the embedded packs.
pub const MANIFEST_FILE: &str = "language.toml";
