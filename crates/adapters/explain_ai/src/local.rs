//! A model behind a local endpoint that speaks the chat form of the `OpenAI` API (Ollama,
//! llama.cpp, LM Studio).

use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AiRequest};
use codeskimr_codes::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::consts::{
    FINISH_LENGTH, LOCAL_PATH, ROLE_SYSTEM, ROLE_USER, SLASH, THINK_CLOSE, THINK_OPEN,
};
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
    #[serde(default)]
    finish_reason: Option<String>,
}

/// A reasoning model puts its thoughts into `reasoning_content` (LM Studio, llama.cpp) or
/// `reasoning` (Ollama) and only the answer into `content`; the thoughts are never shown.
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

/// The text of the first choice. `XPL-603` if the model ran out of tokens before it wrote one
/// (a reasoning model spends them on its thoughts first), `XPL-602` for any other answer without
/// text.
fn parse(text: &str, asked: &str) -> Result<AiAnswer, CodedError> {
    let reply: Reply =
        serde_json::from_str(text).map_err(|_| CodedError::new(ErrorCode::AiProviderRefused))?;
    let choice = reply
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| CodedError::new(ErrorCode::AiProviderRefused))?;
    let cut_off = choice.finish_reason.as_deref() == Some(FINISH_LENGTH);
    let content = choice
        .message
        .content
        .map(|content| without_thoughts(&content))
        .filter(|content| !content.is_empty());
    let Some(content) = content else {
        return Err(CodedError::new(if cut_off {
            ErrorCode::AiAnswerCutOff
        } else {
            ErrorCode::AiProviderRefused
        }));
    };
    let model = if reply.model.is_empty() {
        asked.to_owned()
    } else {
        reply.model
    };
    Ok(AiAnswer {
        text: content,
        model,
        cut_off,
    })
}

/// The answer without the thoughts that some models write in front of it between `<think>` and
/// `</think>`; a block that is not closed means the answer was cut off in the thoughts.
fn without_thoughts(content: &str) -> String {
    let mut rest = content;
    let mut kept = String::new();
    while let Some((before, thoughts)) = rest.split_once(THINK_OPEN) {
        kept.push_str(before);
        match thoughts.split_once(THINK_CLOSE) {
            Some((_, after)) => rest = after,
            None => return kept.trim().to_owned(),
        }
    }
    kept.push_str(rest);
    kept.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use codeskimr_codes::Coded;

    use super::*;

    /// What LM Studio answers for a reasoning model that ran out of tokens in its thoughts.
    const CUT_OFF: &str = r#"{"id":"chatcmpl-0bxugyhreh1ri9rn7tc3wc","object":"chat.completion","created":1796628890,"model":"prism-ml/bonsai-27b","choices":[{"index":0,"logprobs":null,"finish_reason":"length","message":{"role":"assistant","content":"","reasoning_content":"The user wants me to explain a method. Let me think","tool_calls":[]}}],"usage":{"prompt_tokens":160,"completion_tokens":1024,"total_tokens":1184},"stats":{},"system_fingerprint":"prism-ml/bonsai-27b"}"#;

    /// The same model with room enough: the thoughts are apart, the answer is in `content`.
    const ANSWERED: &str = r#"{"id":"chatcmpl-1","object":"chat.completion","created":1796628890,"model":"prism-ml/bonsai-27b","choices":[{"index":0,"logprobs":null,"finish_reason":"stop","message":{"role":"assistant","content":"It doubles x.","reasoning_content":"Let me think.","tool_calls":[]}}],"usage":{"prompt_tokens":160,"completion_tokens":300,"total_tokens":460},"stats":{}}"#;

    #[test]
    fn a_reasoning_model_that_ran_out_of_tokens_is_told_apart_from_a_refusal() {
        let error = parse(CUT_OFF, "m").unwrap_err();
        assert_eq!(error.code(), ErrorCode::AiAnswerCutOff);
        let nothing = r#"{"choices":[{"finish_reason":"stop","message":{"content":""}}]}"#;
        assert_eq!(
            parse(nothing, "m").unwrap_err().code(),
            ErrorCode::AiProviderRefused
        );
    }

    #[test]
    fn the_answer_of_lm_studio_is_read_and_its_thoughts_are_left_out() {
        let answer = parse(ANSWERED, "m").unwrap();
        assert_eq!(answer.text, "It doubles x.");
        assert!(!answer.cut_off);
        assert_eq!(answer.model, "prism-ml/bonsai-27b");
        let inline =
            r#"{"choices":[{"message":{"content":"<think>hm</think>\n\nIt doubles x."}}]}"#;
        assert_eq!(parse(inline, "m").unwrap().text, "It doubles x.");
        let open = r#"{"choices":[{"finish_reason":"length","message":{"content":"<think>hm"}}]}"#;
        assert_eq!(
            parse(open, "m").unwrap_err().code(),
            ErrorCode::AiAnswerCutOff
        );
    }

    #[test]
    fn an_answer_that_stopped_at_the_token_limit_is_marked_as_cut_off() {
        let part = r#"{"choices":[{"finish_reason":"length","message":{"content":"It doubles x and then"}}]}"#;
        let answer = parse(part, "m").unwrap();
        assert_eq!(answer.text, "It doubles x and then");
        assert!(answer.cut_off);
    }
}
