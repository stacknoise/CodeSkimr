//! The REST routes: the list of commands, the call of one command, and the answers for
//! everything else.

use axum::Extension;
use axum::Json;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{Path, Request, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use codeskimr_application::access;
use codeskimr_application::registry::{CommandDescriptor, UiProof, UiProven};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use codeskimr_shared::MEDIA_JSON;
use http_body_util::LengthLimitError;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::time::timeout;

use crate::commands::CommandInfo;
use crate::consts::{
    API_PREFIX, BODY_READ_TIMEOUT, LOG_CUT_MARK, LOG_NO_CODE, LOG_PATH_MAX_CHARS,
    LOG_REQUEST_FAILED, MAX_BODY_BYTES, MEDIA_PARAMETER_SEPARATOR,
};
use crate::editor_keys::editor_key_of;
use crate::error::{AnsweredCode, Failure};
use crate::peer::PeerAddr;
use crate::state::AppState;

/// `GET /api/v1/commands`: the commands the caller may run.
pub async fn list(State(app): State<AppState>) -> Json<Vec<CommandInfo>> {
    Json(app.api.list(&app.principal))
}

/// Whether the caller must show the installation token: a command that changes something, and
/// one that hands out source text, so that no other program on this machine can read the code
/// through the open loopback port (ADR 0035).
fn needs_token(descriptor: &CommandDescriptor) -> bool {
    !descriptor.read_only || descriptor.permission == Permission::ReadSource
}

/// The proof of the UI for the call of command `id`, if it can have one. A command that requires
/// it is refused without; one that only uses it runs as an agent's call without.
fn ui_proof_of(
    app: &AppState,
    id: &str,
    headers: &HeaderMap,
    peer: Option<PeerAddr>,
) -> Result<Option<UiProven>, Failure> {
    let proof = || app.guard.check_ui_proof(headers, peer);
    match app.api.ui_proof(id) {
        Some(UiProof::Required) => Ok(Some(proof()?)),
        Some(UiProof::Optional) => Ok(proof().ok()),
        Some(UiProof::Never) | None => Ok(None),
    }
}

/// `POST /api/v1/commands/{id}`: runs a command with the JSON body as its input and answers with
/// its output.
///
/// The order is fixed and tested: a command that changes something, reads source text or does not
/// exist needs the token; the caller needs the permission; the command must exist; only then the
/// body is read. A caller who may not run a command gets the answer for an unknown one (`API-201`),
/// so the answer is no oracle for which commands exist (ADR 0044).
pub async fn run(
    State(app): State<AppState>,
    Path(id): Path<String>,
    peer: Option<Extension<PeerAddr>>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Value>, Failure> {
    // An editor key is checked before everything else, so that it never reaches the proof of the
    // UI or the token (ADR 0261).
    if let Some(key) = editor_key_of(&headers) {
        return run_for_editor(&app, &id, key.to_owned(), body, &headers).await;
    }
    // The proof of the UI comes before the right (ADR 0153): a command that requires it is
    // refused here, whatever the caller may do.
    let proof = ui_proof_of(&app, &id, &headers, peer.map(|Extension(peer)| peer))?;
    let descriptor = app
        .api
        .descriptor(&id)
        .filter(|descriptor| access::require(&app.principal, descriptor.permission).is_ok());
    if descriptor.is_none_or(needs_token) || app.api.token_required(&id) || app.api.editor_key(&id)
    {
        app.guard.check_token(&headers)?;
    }
    descriptor.ok_or_else(|| Failure::code(ErrorCode::CommandNotFound))?;
    let input = read_input(&headers, body, MAX_BODY_BYTES).await?;
    let output = app.api.run_with(app.principal, proof, &id, input).await?;
    Ok(Json(output))
}

/// The call of a command with an editor key (ADR 0261, decision 3). The key is checked first,
/// against the digests in the catalog: a wrong or revoked one is `API-401`. A right key opens
/// exactly the commands that carry the flag, and for any other command, existing or not, the
/// answer is the one for an unknown command (`API-201`), so the key is no way to learn which
/// commands there are.
async fn run_for_editor(
    app: &AppState,
    id: &str,
    key: String,
    body: Body,
    headers: &HeaderMap,
) -> Result<Json<Value>, Failure> {
    let keys = app
        .editor_keys
        .clone()
        .ok_or_else(|| Failure::code(ErrorCode::TokenMissingOrInvalid))?;
    tokio::task::spawn_blocking(move || keys.authenticate(&key))
        .await
        .map_err(|_| Failure::code(ErrorCode::UnexpectedInternalError))??;
    let opens = app.api.editor_key(id)
        && app.api.descriptor(id).is_some_and(|descriptor| {
            access::require(&app.principal, descriptor.permission).is_ok()
        });
    if !opens {
        return Err(Failure::code(ErrorCode::CommandNotFound));
    }
    let input = read_input(headers, body, MAX_BODY_BYTES).await?;
    Ok(Json(
        app.api.run_with(app.principal, None, id, input).await?,
    ))
}

/// The JSON value of the body; no body is `null`, which is the input of a command without input.
async fn read_input(headers: &HeaderMap, body: Body, limit: usize) -> Result<Value, Failure> {
    let bytes = read_body(headers, body, limit).await?;
    if bytes.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(&bytes).map_err(|_| Failure::code(ErrorCode::RequestInvalid))
}

/// The body as a value of type `T`; a body that is missing or not JSON is refused.
pub async fn read_json<T: DeserializeOwned>(
    headers: &HeaderMap,
    body: Body,
    limit: usize,
) -> Result<T, Failure> {
    let bytes = read_body(headers, body, limit).await?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::code(ErrorCode::RequestInvalid))
}

/// The bytes of a JSON body of at most `limit` bytes.
///
/// Anything but `application/json` is refused: a form or a plain-text request from another site
/// needs no CORS preflight, a JSON one does, and CORS is closed (S-04).
pub(crate) async fn read_body(
    headers: &HeaderMap,
    body: Body,
    limit: usize,
) -> Result<Bytes, Failure> {
    let bytes = timeout(BODY_READ_TIMEOUT, to_bytes(body, limit))
        .await
        .map_err(|_| Failure::code(ErrorCode::RequestTimedOut))?
        .map_err(|error| Failure::code(read_failure(&error)))?;
    if bytes.is_empty() {
        return Ok(bytes);
    }
    if is_json(headers) {
        Ok(bytes)
    } else {
        Err(Failure::code(ErrorCode::RequestInvalid))
    }
}

/// Whether the request says its body is `application/json`.
pub fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(MEDIA_PARAMETER_SEPARATOR).next())
        .is_some_and(|media| media.trim().eq_ignore_ascii_case(MEDIA_JSON))
}

/// The layer of the MCP route: reads the whole body within `BODY_READ_TIMEOUT` and `MAX_BODY_BYTES`
/// before the MCP service sees it, so a client that trickles its body cannot hold a connection
/// (S-04). It runs after the token check, so only a caller with the token gets this far.
pub async fn bound_body(request: Request, next: Next) -> Response {
    let (parts, body) = request.into_parts();
    match timeout(BODY_READ_TIMEOUT, to_bytes(body, MAX_BODY_BYTES)).await {
        Err(_) => Failure::code(ErrorCode::RequestTimedOut).into_response(),
        Ok(Err(error)) => Failure::code(read_failure(&error)).into_response(),
        Ok(Ok(bytes)) => {
            next.run(Request::from_parts(parts, Body::from(bytes)))
                .await
        }
    }
}

/// Gives the answers of the MCP service that are not JSON-RPC (a method it does not offer, a body it
/// cannot read) the error format of every other route, so a client always gets `{ code, description }`
/// (#400). Answers with any other status pass unchanged.
pub async fn mcp_error_format(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    match response.status() {
        StatusCode::METHOD_NOT_ALLOWED => wrong_method().await,
        StatusCode::UNSUPPORTED_MEDIA_TYPE => {
            Failure::code(ErrorCode::RequestInvalid).into_response()
        }
        _ => response,
    }
}

/// The too-large code only if the body was longer than the limit; a client that left or sent a broken
/// body is a plain invalid request.
fn read_failure(error: &axum::Error) -> ErrorCode {
    let mut cause: Option<&(dyn std::error::Error + 'static)> = std::error::Error::source(error);
    while let Some(inner) = cause {
        if inner.is::<LengthLimitError>() {
            return ErrorCode::RequestTooLarge;
        }
        cause = inner.source();
    }
    ErrorCode::RequestInvalid
}

/// Any other path: a file of the UI for a `GET`, if the server has a UI, else `API-201`.
pub async fn not_found(State(app): State<AppState>, method: Method, uri: Uri) -> Response {
    let path = uri.path();
    match (
        &app.assets,
        method == Method::GET,
        path.starts_with(API_PREFIX),
    ) {
        (Some(assets), true, false) => assets.get(path).await,
        _ => Failure::code(ErrorCode::CommandNotFound).into_response(),
    }
}

/// The project of the address `/mcp/<project>`: its id goes to the MCP service in the extensions
/// of the request; an address whose last part is no id is an unknown path (ADR 0295).
pub async fn mcp_project(
    Path(project): Path<String>,
    mut request: Request,
    next: Next,
) -> Response {
    let Ok(id) = project.parse::<u64>() else {
        return Failure::code(ErrorCode::CommandNotFound).into_response();
    };
    request.extensions_mut().insert(ProjectId::new(id));
    next.run(request).await
}

/// The path as the log shows it: at most `LOG_PATH_MAX_CHARS` characters, a longer one ends in
/// `LOG_CUT_MARK`.
fn cut_path(path: &str) -> String {
    let mut cut: String = path.chars().take(LOG_PATH_MAX_CHARS).collect();
    if path.chars().count() > LOG_PATH_MAX_CHARS {
        cut.push_str(LOG_CUT_MARK);
    }
    cut
}

/// Whether an answer with this code is the guard or the router turning a request away (an unknown
/// path, a foreign host, a missing token). Anyone who can reach the port can cause those at will,
/// so they go to the log at debug level only.
fn is_turned_away(code: Option<ErrorCode>) -> bool {
    matches!(
        code,
        Some(
            ErrorCode::CommandNotFound
                | ErrorCode::HostOrOriginRejected
                | ErrorCode::TokenMissingOrInvalid
        )
    )
}

/// Writes a line to the log for every answer of the API with an error status: status, method, the
/// path cut to `LOG_PATH_MAX_CHARS` and the registered code, if the answer has one. The path is the
/// address of a command, never its input, so no value of a project is logged. Requests that the
/// guard or the router turns away are logged at debug level only. Without this line a failure that
/// reaches the UI as a bare status could not be explained afterwards.
pub async fn log_failed(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = cut_path(request.uri().path());
    let is_api = request.uri().path().starts_with(API_PREFIX);
    let response = next.run(request).await;
    let status = response.status();
    if !is_api || !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    let answered = response.extensions().get::<AnsweredCode>().map(|a| a.0);
    let code = answered.map_or(LOG_NO_CODE, ErrorCode::id);
    let status = status.as_u16();
    if is_turned_away(answered) {
        tracing::debug!(event = LOG_REQUEST_FAILED, status, %method, %path, code);
    } else {
        tracing::warn!(event = LOG_REQUEST_FAILED, status, %method, %path, code);
    }
    response
}

/// A known path with a method it does not offer.
pub async fn wrong_method() -> Response {
    let mut response = Failure::code(ErrorCode::RequestInvalid).into_response();
    *response.status_mut() = StatusCode::METHOD_NOT_ALLOWED;
    response
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use codeskimr_codes::ErrorCode;

    use super::read_failure;

    #[tokio::test]
    async fn only_a_body_over_the_limit_is_too_large() {
        let error = to_bytes(Body::from(vec![u8::default(); 10]), 5)
            .await
            .unwrap_err();
        assert_eq!(read_failure(&error), ErrorCode::RequestTooLarge);
        let other = axum::Error::new(std::io::Error::other("client left"));
        assert_eq!(read_failure(&other), ErrorCode::RequestInvalid);
    }
}
