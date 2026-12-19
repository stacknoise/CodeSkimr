//! Asking an AI provider to explain the code of one symbol (adapter: `codeskimr_explain_ai`,
//! ADR 0187). This is the only way in the product that source text leaves the machine, so the port
//! is small on purpose: it takes the text of one symbol and the language it is written in, nothing
//! else, never a path, a project name or other files.

use crate::error::CodedError;
use serde::Deserialize;

/// The AI provider that explains code (ADR 0187).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    /// No provider chosen: nothing can be sent.
    None,
    /// The API of Anthropic with an API key from the key store.
    Anthropic,
    /// A model behind a local endpoint (a loopback address), for example Ollama.
    Local,
}

/// The explanation of one symbol by an AI provider (ADR 0187, ADR 0158 step 6). It is off by
/// default and only the browser of the owner may use it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExplainAi {
    /// Whether the user allowed that the source text of one symbol is sent to the provider.
    pub enabled: bool,
    /// The provider that is asked.
    pub provider: AiProvider,
    /// Model name sent to the API of Anthropic.
    pub anthropic_model: String,
    /// Address of the local endpoint; only a loopback host counts as local.
    pub local_endpoint: String,
    /// Model name sent to the local endpoint.
    pub local_model: String,
    /// Most characters of source text that are sent; a longer symbol is refused, not cut.
    pub max_chars: u32,
    /// Most tokens the answer may have.
    pub max_output_tokens: u32,
    /// Seconds after which a request is given up.
    pub timeout_seconds: u32,
    /// Most characters of source text that a code review sends (ADR 0257); a longer text is
    /// refused, not cut.
    pub review_max_chars: u32,
    /// Most tokens the answer of a code review may have.
    pub review_max_output_tokens: u32,
    /// Seconds after which a request of a code review is given up.
    pub review_timeout_seconds: u32,
    /// Texts that mark a file as generated when one of its first lines holds one (the review
    /// leaves such a file out by default).
    pub review_generated_markers: Vec<String>,
    /// File name endings that mark a file as generated.
    pub review_generated_suffixes: Vec<String>,
}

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

/// What the model is asked to write (ADR 0187 point 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AiOutput {
    /// The explanation in plain words.
    #[default]
    Explanation,
    /// Pseudocode: a list of sentences, each with the lines of the code it describes. The code in
    /// the request then carries a line number in front of every line.
    Pseudocode,
}

/// What the text that is sent is (ADR 0228); it decides the instruction to the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiSubject {
    /// The body of a function, method or constructor.
    #[default]
    Body,
    /// A type: its text, or an outline of it (its first line and the first line of each member).
    Type,
    /// A declaration without a body: a field, property, constant, event, enum member or alias.
    Declaration,
    /// A module or a namespace: an overview of its direct children, no code (ADR 0259).
    Module,
}

/// What a code review looks at most (ADR 0257 point 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewFocus {
    /// Everything that a reviewer would remark.
    #[default]
    General,
    /// Errors and security problems first.
    ErrorsSecurity,
    /// Readability, structure and duplication first.
    Maintainability,
    /// Waste of time and memory first.
    Performance,
}

/// What is sent to the provider.
#[derive(Debug, Clone, Copy)]
pub struct AiRequest<'a> {
    /// Name of the language of the code (the id of its pack).
    pub language: &'a str,
    /// The source text of the one symbol; with a line number in front of every line for the output
    /// `Pseudocode`.
    pub code: &'a str,
    /// What the model writes.
    pub output: AiOutput,
    /// What the code is.
    pub subject: AiSubject,
    /// How much the answer says.
    pub level: DetailLevel,
    /// The language of the answer.
    pub answer_language: AnswerLanguage,
    /// Set for a code review (ADR 0257): the code is then the numbered text of a symbol or the
    /// files of a module, and the model is asked for findings and not for an explanation.
    pub review: Option<ReviewFocus>,
}

/// The explanation the provider gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiAnswer {
    /// The text of the explanation, plain text.
    pub text: String,
    /// The model that wrote it.
    pub model: String,
    /// The model stopped at the token limit (`explain.ai.max_output_tokens`), so the text ends
    /// where the limit was, not where the explanation did.
    pub cut_off: bool,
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

    /// The instruction that the provider sends with `request`, as text. A review hashes it into
    /// the digest of its preview (ADR 0257 point 5), so that only the instruction that was shown
    /// is sent. An implementation that sends none returns an empty text.
    fn instruction(&self, request: &AiRequest<'_>) -> String {
        let _ = request;
        String::new()
    }

    /// The same, and `on_text` is called with the text so far whenever the provider sends a part
    /// of it, so that a screen can show the explanation while it is written. A provider that
    /// does not send parts calls it once with the whole text. The answer is complete only if the
    /// provider said so (`cut_off` is false); a part is never an answer.
    ///
    /// # Errors
    /// The same as `explain`; `XPL-601` also if the provider is silent for the whole wait.
    fn explain_in_parts(
        &self,
        settings: &ExplainAi,
        request: &AiRequest<'_>,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<AiAnswer, CodedError> {
        let answer = self.explain(settings, request)?;
        on_text(&answer.text);
        Ok(answer)
    }
}
