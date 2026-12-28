//! `POST /api/v1/editors/pair`: an editor exchanges the short code of the app for its key (ADR
//! 0261, decision 4).
//!
//! The route lies outside the command registry and has an order of its own. It has no logic
//! beyond that order: the code is checked, counted and redeemed by the `PairingDesk`.

use axum::Extension;
use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::HeaderValue;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use codeskimr_application::error::CodedError;
use codeskimr_application::level2::hides_text;
use codeskimr_application::ports::EditorKind;
use codeskimr_codes::{Coded, ErrorCode};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::consts::{
    EDITOR_NAME_MAX_CHARS, LOG_EDITOR_PAIRED, LOG_EDITOR_PAIRING_REFUSED, MAX_PAIR_BYTES,
};
use crate::error::Failure;
use crate::guard::Guard;
use crate::pairing::{Pairing, PairingDesk};
use crate::peer::PeerAddr;
use crate::routes::{is_json, read_body};
use crate::state::AppState;

/// Body of the request.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairRequest {
    #[serde(deserialize_with = "deserialize_code")]
    code: Zeroizing<String>,
    name: String,
    kind: String,
}

/// Answer of the route: the key, shown once, and the number the list shows. The key is wiped
/// from memory when the answer is dropped (the buffer of the JSON text that carries it to the
/// connection is not: residual risk, see ADR 0261).
#[derive(Serialize)]
struct PairAnswer {
    id: u64,
    #[serde(serialize_with = "serialize_key")]
    key: Zeroizing<String>,
}

fn serialize_key<S: serde::Serializer>(
    key: &Zeroizing<String>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(key)
}

fn deserialize_code<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Zeroizing<String>, D::Error> {
    String::deserialize(deserializer).map(Zeroizing::new)
}

impl PairRequest {
    /// The request if `name` is 1 to 64 printable characters and `kind` is one of the fixed list.
    fn checked(self) -> Result<Pairing, CodedError> {
        let invalid = || CodedError::new(ErrorCode::RequestInvalid);
        let length = self.name.chars().count();
        let printable = (1..=EDITOR_NAME_MAX_CHARS).contains(&length)
            && !hides_text(&self.name)
            && !self.name.trim().is_empty();
        let kind = EditorKind::from_label(&self.kind).ok_or_else(invalid)?;
        if !printable {
            return Err(invalid());
        }
        Ok(Pairing {
            code: self.code,
            name: self.name,
            kind,
        })
    }
}

/// The checks that need no body: where the request says it comes from, and its content type.
fn check_headers(headers: &HeaderMap) -> Result<(), CodedError> {
    Guard::check_fetch_site_absent_or_none(headers)?;
    if is_json(headers) {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::RequestInvalid))
    }
}

/// The peer must be on `127.0.0.1`, as the connection saw it.
fn check_peer(peer: Option<PeerAddr>) -> Result<(), CodedError> {
    if peer.is_some_and(PeerAddr::is_ipv4_loopback) {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::IndexerNotPermitted))
    }
}

/// The route. Without a desk (a server that was not wired for editors) there is no such route.
/// `Host` and `Origin` were checked by the layer around every route; the order from here is the
/// one of ADR 0261: `Sec-Fetch-Site`, content type, size of the body, peer, name and kind, code.
pub async fn pair(
    State(app): State<AppState>,
    peer: Option<Extension<PeerAddr>>,
    headers: HeaderMap,
    body: Body,
) -> Result<Response, Failure> {
    let desk = app
        .pairing
        .clone()
        .ok_or_else(|| Failure::code(ErrorCode::CommandNotFound))?;
    check_headers(&headers)?;
    let bytes = read_body(&headers, body, MAX_PAIR_BYTES).await?;
    check_peer(peer.map(|Extension(peer)| peer))?;
    let request: PairRequest =
        serde_json::from_slice(&bytes).map_err(|_| Failure::code(ErrorCode::RequestInvalid))?;
    let request = request.checked()?;
    let worker = desk.clone();
    // The catalog is read and written; that is blocking work.
    let result = tokio::task::spawn_blocking(move || worker.pair(request))
        .await
        .map_err(|_| Failure::code(ErrorCode::UnexpectedInternalError))?;
    Ok(answer(result, &desk))
}

/// The answer, and one line in the log that names the outcome and neither the code nor the key.
fn answer(result: Result<crate::pairing::Paired, CodedError>, desk: &PairingDesk) -> Response {
    match result {
        Ok(paired) => {
            tracing::info!(event = LOG_EDITOR_PAIRED, key = paired.id.0);
            Json(PairAnswer {
                id: paired.id.0,
                key: paired.key,
            })
            .into_response()
        }
        Err(error) => {
            let code = error.code();
            tracing::warn!(event = LOG_EDITOR_PAIRING_REFUSED, code = code.id());
            let mut response = Failure(error).into_response();
            if code == ErrorCode::EditorPairingPaused {
                response.headers_mut().insert(
                    RETRY_AFTER,
                    HeaderValue::from(desk.retry_after_seconds().max(1)),
                );
            }
            response
        }
    }
}
