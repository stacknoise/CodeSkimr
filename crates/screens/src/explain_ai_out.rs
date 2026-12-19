//! The answer of `symbols.explain_ai` (ADR 0158, ADR 0259).

use codeskimr_application::config::AiProvider;
use serde::Serialize;

use crate::consts::{FORM_WHOLE, MODE_AI, OUTPUT_EXPLANATION, OUTPUT_PSEUDOCODE};
use crate::explain_gate::provider_label;
use crate::explain_overview::ChildrenOut;
use crate::explain_pseudocode::{PseudoLine, Span, parse};

/// The answer of `symbols.explain_ai`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AiExplainOut {
    /// Always `ai`.
    pub mode: &'static str,
    /// What the model writes: `explanation` or `pseudocode`.
    pub output: &'static str,
    /// Id of the symbol.
    pub symbol: u64,
    /// Qualified name.
    pub name: String,
    /// Id of the language pack.
    pub language: String,
    /// Whether the file changed since the newest scan (as in ADR 0099).
    pub stale: Option<bool>,
    /// The provider that is asked: `anthropic` or `local`.
    pub provider: &'static str,
    /// Number of lines that are sent.
    pub lines: u32,
    /// Number of characters that are sent.
    pub chars: u32,
    /// Hash of what would be sent (language, provider and text); `confirm` of the call that sends.
    pub digest: String,
    /// Whether the text was sent. `false` for a preview and for an answer from the cache.
    pub sent: bool,
    /// Whether the explanation was kept from an earlier request and nothing was sent now.
    pub cached: bool,
    /// Since when a request for this very text runs, in milliseconds since the Unix epoch. While it
    /// runs, no second one is started; ask again for the preview to see the answer.
    pub running_since_ms: Option<i64>,
    /// The text of the explanation that the provider has written so far, while the request runs
    /// (ADR 0200). It is a part, not the answer: it is never kept.
    pub partial_text: Option<String>,
    /// The explanation; if the text was sent now or an answer is kept.
    pub text: Option<String>,
    /// The pseudocode, for the output `pseudocode` once there is an answer: the sentences, each
    /// with the lines of the symbol it describes (none if the model named lines outside the
    /// symbol).
    pub pseudocode: Option<Vec<PseudoLine>>,
    /// The model that wrote it; only if the text was sent.
    pub model: Option<String>,
    /// What form the text that is sent has: `whole`, or `outline` for a long type, of which only
    /// the first line and the first line of each member go out (ADR 0228).
    pub text_form: &'static str,
    /// The explanation stops at the token limit of the model, not where it ended. Such an answer is
    /// shown with a note and never kept.
    pub cut_off: bool,
    /// For a module or a namespace (text form `overview`): how many children go out (ADR 0259).
    pub children: Option<ChildrenOut>,
}

/// The symbol an answer is about: id, qualified name, language, and whether the file changed.
pub struct AnswerSymbol {
    /// Id of the symbol.
    pub id: u64,
    /// Qualified name.
    pub name: String,
    /// Id of the language pack.
    pub language: String,
    /// Whether the file changed since the newest scan.
    pub stale: Option<bool>,
}

impl AiExplainOut {
    /// The answer that says what would be sent, before anything is.
    #[must_use]
    pub fn preview(
        symbol: AnswerSymbol,
        (provider, digest): (AiProvider, String),
        text: &str,
    ) -> Self {
        Self {
            mode: MODE_AI,
            output: OUTPUT_EXPLANATION,
            pseudocode: None,
            symbol: symbol.id,
            name: symbol.name,
            language: symbol.language,
            stale: symbol.stale,
            provider: provider_label(provider),
            lines: u32::try_from(text.lines().count()).unwrap_or(u32::MAX),
            chars: u32::try_from(text.chars().count()).unwrap_or(u32::MAX),
            digest,
            sent: false,
            cached: false,
            cut_off: false,
            children: None,
            text_form: FORM_WHOLE,
            running_since_ms: None,
            partial_text: None,
            text: None,
            model: None,
        }
    }

    /// For the output `pseudocode`, parses `text` into the entries; `false` if it is not a list of
    /// entries. The output `explanation` needs nothing and is always fine.
    pub fn fill_pseudocode(&mut self, text: &str, span: Span) -> bool {
        if self.output != OUTPUT_PSEUDOCODE {
            return true;
        }
        match parse(text, span) {
            Ok(lines) => {
                self.pseudocode = Some(lines);
                true
            }
            Err(_) => false,
        }
    }
}
