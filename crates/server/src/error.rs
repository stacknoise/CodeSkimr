//! The error answer of every route: a registered code and its English description.

use axum::Json;
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use codeskimr_application::error::CodedError;
use codeskimr_codes::{Class, Coded, ErrorCode, ErrorDetail};
use serde::Serialize;

use crate::consts::RETRY_AFTER_SECONDS;

/// The body of an error response (blueprint 11.5). It names a code and, for the few codes that
/// register them, details (ADR 0296); never the permission that was missing nor the cause, so a
/// denial is no oracle (blueprint 10.1, S-06).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorBody {
    /// Registered code such as `API-401`.
    pub code: &'static str,
    /// English developer description of the code.
    pub description: &'static str,
    /// The details of the error (ADR 0296): fixed names and cleaned values that the same request
    /// or the right of its command already covers. Left out when there are none, so older clients
    /// see the body they know.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<DetailBody>,
}

/// One detail of an [`ErrorBody`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DetailBody {
    /// The fixed name, a variable of the Fluent text of the code.
    pub name: &'static str,
    /// The cleaned value, data and never an instruction.
    pub value: String,
}

impl From<ErrorDetail> for DetailBody {
    fn from(detail: ErrorDetail) -> Self {
        Self {
            name: detail.name,
            value: detail.value,
        }
    }
}

/// The registered code of an error answer, kept in the extensions of the response so that the log
/// of failed requests can name it without reading the body.
#[derive(Debug, Clone, Copy)]
pub struct AnsweredCode(pub &'static str);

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
            details: self.0.details().into_iter().map(DetailBody::from).collect(),
        };
        let mut response = (status_of(code), Json(body)).into_response();
        response.extensions_mut().insert(AnsweredCode(code.id()));
        if code == ErrorCode::ServerBusy {
            // The limit is a count of places; one frees up as soon as a client leaves.
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from_static(RETRY_AFTER_SECONDS));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use codeskimr_codes::{DETAIL_LAYER, DETAIL_NAMESPACE};

    use super::*;

    #[derive(Debug)]
    struct WithDetails;

    impl std::fmt::Display for WithDetails {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("with details")
        }
    }

    impl std::error::Error for WithDetails {}

    impl Coded for WithDetails {
        fn code(&self) -> ErrorCode {
            ErrorCode::ConfigInvalidValue
        }

        fn details(&self) -> Vec<ErrorDetail> {
            vec![
                ErrorDetail::new(DETAIL_NAMESPACE, "shop::cart"),
                ErrorDetail::new(DETAIL_LAYER, "domain"),
            ]
        }
    }

    async fn json_of(failure: Failure) -> serde_json::Value {
        let bytes = to_bytes(failure.into_response().into_body(), usize::MAX).await;
        serde_json::from_slice(&bytes.unwrap_or_default()).unwrap_or_default()
    }

    #[tokio::test]
    async fn the_details_of_a_code_are_in_the_body() {
        let body = json_of(Failure(CodedError::caused_by(WithDetails))).await;
        assert_eq!(body["details"][0]["name"], DETAIL_NAMESPACE);
        assert_eq!(body["details"][0]["value"], "shop::cart");
        assert_eq!(body["details"][1]["name"], DETAIL_LAYER);
    }

    #[tokio::test]
    async fn an_error_without_details_keeps_the_old_body() {
        let body = json_of(Failure::code(ErrorCode::PermissionDenied)).await;
        assert!(body.get("details").is_none());
        assert_eq!(body["code"], ErrorCode::PermissionDenied.id());
    }
}
