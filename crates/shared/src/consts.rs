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
/// Media type of a JSON body or of an `Accept` header; the server checks it on requests, the secrets
/// and explain adapters send it.
pub const MEDIA_JSON: &str = "application/json";
/// Host name of the local machine; the server accepts it as a host and the explain adapter treats it as local.
pub const LOCALHOST_NAME: &str = "localhost";
/// Start of a secure address; the login of a credential and the device flow accept only it.
pub const HTTPS_PREFIX: &str = "https://";
/// Prefix of the environment variables that belong to the program; the level 2 runners keep them from the child process.
pub const APPLICATION_ENV_PREFIX: &str = "CODESKIMR";
/// File name of the SCIP index that an indexer writes; the process runner and the container runner read it.
pub const INDEX_FILE_NAME: &str = "index.scip";
/// Name of the program the person types in a terminal; the usage lines and the copied command use it.
pub const PROGRAM_NAME: &str = "codeskimr";
