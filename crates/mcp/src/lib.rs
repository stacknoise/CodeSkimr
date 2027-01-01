//! MCP server for code agents. Never depends on secrets.
//!
//! The server is a driving adapter (blueprint 4.1, 10.4): it reads through the ports of
//! `codeskimr_application` and never touches a database itself. [`Tools`] holds the synchronous
//! logic of `search_symbols`, `get_symbol`, `get_project`, `get_architecture`, `find_usages`,
//! `impact_of_change`, `impact_of_diff`, `get_context`, `get_dependencies`, `find_similar_code`, `find_constants`,
//! `find_syntax_errors`, `preview_rename`, `check_conventions`, `list_annotations`, `get_alerts`,
//! `get_instructions`, `list_instructions`, `get_instruction`, `write_instruction`, `sync_explanations`, `edit_architecture`, `verify_change` and `rescan`;
//! [`McpServer`] wraps it for the protocol, [`serve_stdio`]
//! runs it over standard input and output and [`http_service`] offers it over streamable HTTP.

mod args;
mod consts;
mod drain;
mod error;
mod observe;
mod profile;
mod prompts;
mod resources;
mod server;
mod shape;
mod tool_groups;
mod tools;

pub use args::{
    AlertsArgs, AnnotationsArgs, ArchitectureArgs, ConstantsArgs, ContextArgs, ConventionsArgs,
    CouplingArgs, DependenciesArgs, DiffArgs, DriftArgs, DriftGroup, EditArchitectureArgs,
    ExplanationItemArg, ForbidArg, HotspotsArgs, ImpactArgs, InstructionArgs, InstructionListArgs,
    InstructionsArgs, LayerArg, PathArgs, PatternsArgs, ProjectArgs, PublicApiArg, ReachableArgs,
    RenameArgs, RescanArgs, ReviewArgs, RulesArgs, RulesEditArg, ScopeArgs, SearchArgs,
    SimilarArgs, SubmitPlanArgs, SymbolArgs, SyncExplanationsArgs, SyntaxErrorsArgs, TestsArgs,
    TraceArgs, WorkFeedbackArgs,
    UnusedArgs, UsagesArgs, VerifyArgs, WriteInstructionArgs,
};
pub use consts::{LEVEL_MODULE, LOG_ANSWER_TEXT_MAX, LOG_CHARS_KEY, LOG_PARAMS_TEXT_MAX};
pub use error::{CodeReport, McpError};
pub use observe::fit_answer;
pub use profile::ToolProfile;
pub use resources::ResourceKind;
pub use server::{McpServer, tool_overview, tool_overview_standard, tool_sizes_standard};
pub use tool_groups::GROUPED_TOOLS;
pub use tools::older_switch_states;
pub use tools::{Ports, ResourceProject, SnapshotInfo, Tools, conventions_answer};

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use rmcp::ServiceExt;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

/// The streamable HTTP transport of the server (blueprint 10.4): a `tower` service the web
/// server mounts at `/mcp`. It decides nothing about who may call it; the web server checks the
/// token and the `Host` and `Origin` headers first.
pub type HttpService = StreamableHttpService<McpServer, NeverSessionManager>;

/// Serves `server` over streamable HTTP, stateless: every request is answered on its own with a
/// JSON body, so no session outlives a request and a restart of the app loses nothing. All
/// requests run as the principal `server` was built with.
#[must_use]
pub fn http_service(server: &McpServer) -> HttpService {
    let handler = server.clone();
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(consts::HTTP_MAX_BODY_BYTES);
    StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(NeverSessionManager::default()),
        config,
    )
}

/// Serves `server` over standard input and output until the client disconnects. Calls that
/// still run when the input ends are answered first (issue 2119).
///
/// # Errors
/// `APP-901` if the protocol handshake or the transport fails.
pub async fn serve_stdio(server: McpServer) -> Result<(), CodedError> {
    serve_io(server, tokio::io::stdin(), tokio::io::stdout()).await
}

/// Serves `server` over `input` and `output`; the end of `input` waits for the running calls.
///
/// # Errors
/// `APP-901` if the protocol handshake or the transport fails.
pub async fn serve_io<R, W>(server: McpServer, input: R, output: W) -> Result<(), CodedError>
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
    W: tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let input = drain::AfterCalls::new(input, server.running());
    let running = server
        .serve((input, output))
        .await
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
    running
        .waiting()
        .await
        .map(|_| ())
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))
}
