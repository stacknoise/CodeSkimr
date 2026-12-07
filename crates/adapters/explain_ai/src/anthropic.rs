//! The messages API of Anthropic.

use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AiRequest};
use codeskimr_codes::ErrorCode;
use reqwest::Url;
use reqwest::header::{HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};

use crate::consts::{
    ANTHROPIC_HOST, ANTHROPIC_KEY_HEADER, ANTHROPIC_PATH, ANTHROPIC_VERSION,
    ANTHROPIC_VERSION_HEADER, ROLE_USER, STOP_MAX_TOKENS,
};
use crate::http;
use crate::prompt::{self, Message};

/// The request body.
#[derive(Serialize)]
struct Body<'a> {
    model: &'a str,
    max_tokens: u32,
    system: String,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    model: String,
    #[serde(default)]
    content: Vec<Block>,
    #[serde(default)]
    stop_reason: Option<String>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(default)]
    text: Option<String>,
}

/// Asks the API with `key`; `host` replaces the public host in tests.
pub fn ask(
    settings: &ExplainAi,
    request: &AiRequest<'_>,
    key: &str,
    host: Option<&str>,
) -> Result<AiAnswer, CodedError> {
    let url = Url::parse(&format!(
        "{}{ANTHROPIC_PATH}",
        host.unwrap_or(ANTHROPIC_HOST)
    ))
    .map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
    let mut key =
        HeaderValue::from_str(key).map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
    let body = Body {
        model: &settings.anthropic_model,
        max_tokens: settings.max_output_tokens,
        system: prompt::instruction(request),
        messages: vec![Message {
            role: ROLE_USER,
            content: prompt::message(request),
        }],
    };
    let client = http::client(settings.timeout_seconds, true)?;
    key.set_sensitive(true);
    let name = HeaderName::from_static(ANTHROPIC_KEY_HEADER);
    let headers = vec![(name, key), version_header()];
    let text = http::post_json(
        &client,
        url,
        headers,
        serde_json::to_string(&body).map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?,
    )?;
    parse(&text, &settings.anthropic_model)
}

/// The text of the answer, or `XPL-602` if the answer is not a message with text.
fn parse(text: &str, asked: &str) -> Result<AiAnswer, CodedError> {
    let reply: Reply =
        serde_json::from_str(text).map_err(|_| CodedError::new(ErrorCode::AiProviderRefused))?;
    let joined: String = reply
        .content
        .into_iter()
        .filter_map(|block| block.text)
        .collect();
    if joined.trim().is_empty() {
        return Err(CodedError::new(ErrorCode::AiProviderRefused));
    }
    let model = if reply.model.is_empty() {
        asked.to_owned()
    } else {
        reply.model
    };
    Ok(AiAnswer {
        text: joined,
        model,
        cut_off: reply.stop_reason.as_deref() == Some(STOP_MAX_TOKENS),
    })
}

/// The header that names the version of the API, set on every request.
fn version_header() -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static(ANTHROPIC_VERSION_HEADER),
        HeaderValue::from_static(ANTHROPIC_VERSION),
    )
}
