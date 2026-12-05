//! Asking an AI provider to explain the code of one symbol (adapter: `codeskimr_explain_ai`,
//! ADR 0186). This is the only way in the product that source text leaves the machine, so the port
//! is small on purpose: it takes the text of one symbol and the language it is written in, nothing
//! else, never a path, a project name or other files.

use crate::config::ExplainAi;
use crate::error::CodedError;

/// How much the answer should say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DetailLevel {
    /// A few plain sentences for a reader who does not know the language well.
    Simple,
    /// Step by step, with the details of the code.
    Precise,
}

/// The language the answer is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AnswerLanguage {
    /// German.
    De,
    /// English.
    En,
}

/// What is sent to the provider.
#[derive(Debug, Clone, Copy)]
pub struct AiRequest<'a> {
    /// Name of the language of the code (the id of its pack).
    pub language: &'a str,
    /// The source text of the one symbol.
    pub code: &'a str,
    /// How much the answer says.
    pub level: DetailLevel,
    /// The language of the answer.
    pub answer_language: AnswerLanguage,
}

/// The explanation the provider gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiAnswer {
    /// The text of the explanation, plain text.
    pub text: String,
    /// The model that wrote it.
    pub model: String,
}

/// Sends the code of one symbol to the provider that `settings` choose and returns its answer.
pub trait AiExplainer: Send + Sync {
    /// The explanation of `request`.
    ///
    /// # Errors
    /// `XPL-402` if no provider is chosen or its key is missing, `XPL-601` if the provider does
    /// not answer, `XPL-602` if it refuses the request or the answer is not an explanation.
    fn explain(
        &self,
        settings: &ExplainAi,
        request: &AiRequest<'_>,
    ) -> Result<AiAnswer, CodedError>;
}
