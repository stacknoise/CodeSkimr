//! The error answer of every route: a registered code and its English description.

use axum::Json;
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use codeskimr_application::error::CodedError;
use codeskimr_codes::{Class, Coded, ErrorCode};
use serde::Serialize;

use crate::consts::RETRY_AFTER_SECONDS;

/// The body of an error response (blueprint 11.5). It names a code and nothing else: neither the
/// permission that was missing nor the cause, so a denial is no oracle (blueprint 10.1, S-06).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorBody {
    /// Registered code such as `API-401`.
    pub code: &'static str,
    /// English developer description of the code.
    pub description: &'static str,
}

/// A failed request. It turns into the status of the code's class and an [`ErrorBody`].
#[derive(Debug)]
pub struct Failure(pub CodedError);

impl Failure {
    /// A failure with `code` and no cause.
    #[must_use]
    pub const fn code(code: ErrorCode) -> Self {
        Self(CodedError::new(code))
    }
}

impl From<CodedError> for Failure {
    fn from(error: CodedError) -> Self {
        Self(error)
    }
}

/// The HTTP status that belongs to `code`.
#[must_use]
pub fn status_of(code: ErrorCode) -> StatusCode {
    match code {
        // A caller that may not confirm an indexer is forbidden, like any denied caller.
        ErrorCode::PermissionDenied
        | ErrorCode::HostOrOriginRejected
        | ErrorCode::IndexerNotPermitted => StatusCode::FORBIDDEN,
        ErrorCode::RequestTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        ErrorCode::RequestTimedOut => StatusCode::REQUEST_TIMEOUT,
        ErrorCode::ConfirmWindowRateLimited | ErrorCode::EditorPairingPaused => {
            StatusCode::TOO_MANY_REQUESTS
        }
        // ADR 0071, decision 11: the state of the configuration, not the request, is the reason;
        // a start that failed is the server's.
        ErrorCode::Level2SwitchOff | ErrorCode::Level2NoLanguage => StatusCode::CONFLICT,
        ErrorCode::ConfirmWindowFailed => StatusCode::INTERNAL_SERVER_ERROR,
        _ => match code.class() {
            Class::InvalidInput => StatusCode::BAD_REQUEST,
            Class::NotFound => StatusCode::NOT_FOUND,
            Class::Conflict => StatusCode::CONFLICT,
            Class::Permission => StatusCode::UNAUTHORIZED,
            Class::Limit => StatusCode::SERVICE_UNAVAILABLE,
            Class::External => StatusCode::BAD_GATEWAY,
            Class::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        },
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let code = self.0.code();
        let body = ErrorBody {
            code: code.id(),
            description: code.description(),
        };
        let mut response = (status_of(code), Json(body)).into_response();
        if code == ErrorCode::ServerBusy {
            // The limit is a count of places; one frees up as soon as a client leaves.
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from_static(RETRY_AFTER_SECONDS));
        }
        response
    }
}
