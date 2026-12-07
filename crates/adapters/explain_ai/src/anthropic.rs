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
    ANTHROPIC_VERSION_HEADER, ERROR_OVERLOADED, EVENT_BLOCK_DELTA, EVENT_ERROR,
    EVENT_MESSAGE_DELTA, EVENT_MESSAGE_START, EVENT_MESSAGE_STOP, ROLE_USER, STOP_MAX_TOKENS,
};
use crate::prompt::{self, Message};
use crate::stream::{self, OnText, Outcome, Parts, Post, Wait};

/// The request body.
#[derive(Serialize)]
struct Body<'a> {
    model: &'a str,
    max_tokens: u32,
    stream: bool,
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

/// One event of an answer that arrives in parts.
#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    message: Option<Reply>,
    #[serde(default)]
    delta: Option<Delta>,
    #[serde(default)]
    error: Option<Failure>,
}

#[derive(Deserialize)]
struct Delta {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    stop_reason: Option<String>,
}

#[derive(Deserialize)]
struct Failure {
    #[serde(rename = "type", default)]
    kind: String,
}

/// The answer of Anthropic as it arrives in parts.
#[derive(Default)]
struct AnthropicParts {
    model: String,
    text: String,
    stop: Option<String>,
    done: bool,
}

impl Parts for AnthropicParts {
    fn data(&mut self, payload: &str) -> Result<(), CodedError> {
        let event: Event = serde_json::from_str(payload)
            .map_err(|_| CodedError::new(ErrorCode::AiProviderRefused))?;
        match event.kind.as_str() {
            EVENT_MESSAGE_START => {
                self.model = event
                    .message
                    .map(|message| message.model)
                    .unwrap_or_default();
            }
            EVENT_BLOCK_DELTA => {
                if let Some(text) = event.delta.and_then(|delta| delta.text) {
                    self.text.push_str(&text);
                }
            }
            EVENT_MESSAGE_DELTA => {
                self.stop = event.delta.and_then(|delta| delta.stop_reason);
            }
            EVENT_MESSAGE_STOP => self.done = true,
            EVENT_ERROR => return Err(failure(event.error.as_ref())),
            _ => {}
        }
        Ok(())
    }

    fn shown(&self) -> String {
        self.text.clone()
    }

    fn complete(&self) -> bool {
        self.done
    }
}

/// An overloaded service is worth another try, any other error is a refusal.
fn failure(error: Option<&Failure>) -> CodedError {
    CodedError::new(
        if error.is_some_and(|error| error.kind == ERROR_OVERLOADED) {
            ErrorCode::AiProviderUnreachable
        } else {
            ErrorCode::AiProviderRefused
        },
    )
}

impl AnthropicParts {
    /// The answer that was read; `cut_short` if a limit of the reading stopped it.
    fn into_answer(self, asked: &str, cut_short: bool) -> Result<AiAnswer, CodedError> {
        if self.text.trim().is_empty() {
            return Err(CodedError::new(ErrorCode::AiProviderRefused));
        }
        let model = if self.model.is_empty() {
            asked.to_owned()
        } else {
            self.model
        };
        Ok(AiAnswer {
            text: self.text,
            model,
            cut_off: cut_short || self.stop.as_deref() == Some(STOP_MAX_TOKENS),
        })
    }
}

/// Asks the API with `key`; `host` replaces the public host in tests. `on_text` gets the text so
/// far whenever a part came.
pub fn ask(
    settings: &ExplainAi,
    request: &AiRequest<'_>,
    key: &str,
    (host, on_text): (Option<&str>, OnText<'_>),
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
        stream: true,
        system: prompt::instruction(request),
        messages: vec![Message {
            role: ROLE_USER,
            content: prompt::message(request),
        }],
    };
    key.set_sensitive(true);
    let name = HeaderName::from_static(ANTHROPIC_KEY_HEADER);
    let post = Post {
        url,
        headers: vec![(name, key), version_header()],
        body: serde_json::to_string(&body)
            .map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?,
    };
    let wait = Wait {
        idle_seconds: settings.timeout_seconds,
        use_proxy: true,
    };
    let mut parts = AnthropicParts::default();
    match stream::read(post, wait, (&mut parts, on_text))? {
        Outcome::Whole(text) => parse(&text, &settings.anthropic_model),
        Outcome::Streamed { cut_short } => parts.into_answer(&settings.anthropic_model, cut_short),
    }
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
