//! A model behind a local endpoint that speaks the chat form of the `OpenAI` API (Ollama,
//! llama.cpp, LM Studio).

use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AiRequest};
use codeskimr_codes::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::consts::{LOCAL_PATH, ROLE_SYSTEM, ROLE_USER, SLASH};
use crate::prompt::{self, Message};
use crate::{endpoint, http};

/// The request body.
#[derive(Serialize)]
struct Body<'a> {
    model: &'a str,
    max_tokens: u32,
    stream: bool,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    model: String,
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ReplyMessage,
}

#[derive(Deserialize)]
struct ReplyMessage {
    #[serde(default)]
    content: Option<String>,
}

/// Asks the local endpoint. An address that is not a loopback address is `XPL-402`.
pub fn ask(settings: &ExplainAi, request: &AiRequest<'_>) -> Result<AiAnswer, CodedError> {
    let base = endpoint::loopback_url(&settings.local_endpoint)
        .ok_or_else(|| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
    let url = base
        .join(LOCAL_PATH.trim_start_matches(SLASH))
        .map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
    let body = Body {
        model: &settings.local_model,
        max_tokens: settings.max_output_tokens,
        stream: false,
        messages: vec![
            Message {
                role: ROLE_SYSTEM,
                content: prompt::instruction(request),
            },
            Message {
                role: ROLE_USER,
                content: prompt::message(request),
            },
        ],
    };
    let body =
        serde_json::to_string(&body).map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
    let client = http::client(settings.timeout_seconds, false)?;
    let text = http::post_json(&client, url, Vec::new(), body)?;
    parse(&text, &settings.local_model)
}

/// The text of the first choice, or `XPL-602` if there is none.
fn parse(text: &str, asked: &str) -> Result<AiAnswer, CodedError> {
    let reply: Reply =
        serde_json::from_str(text).map_err(|_| CodedError::new(ErrorCode::AiProviderRefused))?;
    let content = reply
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .filter(|content| !content.trim().is_empty())
        .ok_or_else(|| CodedError::new(ErrorCode::AiProviderRefused))?;
    let model = if reply.model.is_empty() {
        asked.to_owned()
    } else {
        reply.model
    };
    Ok(AiAnswer {
        text: content,
        model,
    })
}
