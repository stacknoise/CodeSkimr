//! One JSON request to a provider. The answer is read up to a limit and never put into an error.

use std::io::Read;
use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use reqwest::blocking::Client;
use reqwest::header::{CONTENT_TYPE, HeaderName, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{StatusCode, Url};

use crate::consts::{CONTENT_TYPE_JSON, MAX_RESPONSE_BYTES};

/// Builds the client: no redirect (it would carry the code to another host), a timeout, and for a
/// local endpoint no proxy, so that the code never takes a detour.
pub fn client(timeout_seconds: u32, use_proxy: bool) -> Result<Client, CodedError> {
    let builder = Client::builder()
        .timeout(Duration::from_secs(u64::from(timeout_seconds)))
        .redirect(Policy::none());
    let builder = if use_proxy {
        builder
    } else {
        builder.no_proxy()
    };
    builder
        .build()
        .map_err(|_| CodedError::new(ErrorCode::AiProviderUnreachable))
}

/// Posts `body` and returns the text of the answer.
///
/// # Errors
/// `XPL-601` if there is no answer in time or the server is overloaded or broken, `XPL-602` for
/// any other refusal.
pub fn post_json(
    client: &Client,
    url: Url,
    headers: Vec<(HeaderName, HeaderValue)>,
    body: String,
) -> Result<String, CodedError> {
    let mut request = client
        .post(url)
        .header(CONTENT_TYPE, CONTENT_TYPE_JSON)
        .body(body);
    for (name, mut value) in headers {
        value.set_sensitive(true);
        request = request.header(name, value);
    }
    let response = request
        .send()
        .map_err(|_| CodedError::new(ErrorCode::AiProviderUnreachable))?;
    let status = response.status();
    if !status.is_success() {
        return Err(CodedError::new(refusal(status)));
    }
    let mut text = String::new();
    response
        .take(MAX_RESPONSE_BYTES)
        .read_to_string(&mut text)
        .map_err(|_| CodedError::new(ErrorCode::AiProviderUnreachable))?;
    Ok(text)
}

/// Whether a status means "try again later" or "the provider said no".
fn refusal(status: StatusCode) -> ErrorCode {
    if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
        ErrorCode::AiProviderUnreachable
    } else {
        ErrorCode::AiProviderRefused
    }
}
