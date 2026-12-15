//! The prompts of the server: `before_change`, `after_change` and `review_diff` (ADR 0237). A
//! prompt is a text that a client offers as a command; it names the tools to call and in which
//! order, so an agent that runs it does not have to know them. A prompt reads no project and
//! changes nothing: its text comes from the language packs and only the optional `symbol` of
//! `before_change` is put into it.

use codeskimr_application::error::CodedError;
use codeskimr_codes::i18n::{
    MCP_PROMPT_AFTER_CHANGE, MCP_PROMPT_AFTER_CHANGE_DESCRIPTION, MCP_PROMPT_ARG_SYMBOL,
    MCP_PROMPT_BEFORE_CHANGE, MCP_PROMPT_BEFORE_CHANGE_DESCRIPTION, MCP_PROMPT_REVIEW_DIFF,
    MCP_PROMPT_REVIEW_DIFF_DESCRIPTION, MCP_PROMPT_SYMBOL_LABEL,
};
use codeskimr_i18n::Messages;
use rmcp::model::{
    GetPromptResult, JsonObject, Prompt, PromptArgument, PromptMessage, Role as MessageRole,
};

use crate::consts::{
    ARG_SYMBOL, PROMPT_AFTER_CHANGE, PROMPT_BEFORE_CHANGE, PROMPT_KIND_COUNT, PROMPT_REVIEW_DIFF,
    PROMPT_SYMBOL_MAX_CHARS, PROMPT_SYMBOL_SEPARATOR, TEXT_LANGUAGE,
};
use crate::error::McpError;

/// Which prompt it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// What to look up before a change.
    BeforeChange,
    /// What to do after a change.
    AfterChange,
    /// How to review a change.
    ReviewDiff,
}

impl PromptKind {
    /// Every kind, in the order of the list.
    pub const ALL: [Self; PROMPT_KIND_COUNT] =
        [Self::BeforeChange, Self::AfterChange, Self::ReviewDiff];

    /// The name a client calls the prompt by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BeforeChange => PROMPT_BEFORE_CHANGE,
            Self::AfterChange => PROMPT_AFTER_CHANGE,
            Self::ReviewDiff => PROMPT_REVIEW_DIFF,
        }
    }

    /// The keys of the short description and of the text.
    const fn keys(self) -> (&'static str, &'static str) {
        match self {
            Self::BeforeChange => (
                MCP_PROMPT_BEFORE_CHANGE_DESCRIPTION,
                MCP_PROMPT_BEFORE_CHANGE,
            ),
            Self::AfterChange => (MCP_PROMPT_AFTER_CHANGE_DESCRIPTION, MCP_PROMPT_AFTER_CHANGE),
            Self::ReviewDiff => (MCP_PROMPT_REVIEW_DIFF_DESCRIPTION, MCP_PROMPT_REVIEW_DIFF),
        }
    }

    /// Whether the prompt takes the argument `symbol`.
    const fn takes_symbol(self) -> bool {
        matches!(self, Self::BeforeChange)
    }
}

/// A prompt with its texts, read from the language packs once.
#[derive(Debug, Clone)]
pub struct PromptEntry {
    kind: PromptKind,
    description: String,
    text: String,
    symbol_argument: String,
    symbol_label: String,
}

/// The texts of every prompt.
///
/// # Errors
/// `I18N-201` if a text is missing.
pub fn prompt_entries(messages: &Messages) -> Result<Vec<PromptEntry>, CodedError> {
    let text = |key: &str| {
        messages
            .format(TEXT_LANGUAGE, key, None)
            .map_err(CodedError::caused_by)
    };
    PromptKind::ALL
        .into_iter()
        .map(|kind| {
            let (description, body) = kind.keys();
            Ok(PromptEntry {
                kind,
                description: text(description)?,
                text: text(body)?,
                symbol_argument: text(MCP_PROMPT_ARG_SYMBOL)?,
                symbol_label: text(MCP_PROMPT_SYMBOL_LABEL)?,
            })
        })
        .collect()
}

impl PromptEntry {
    /// The name of the prompt.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.kind.name()
    }

    /// The entry of the list of prompts.
    #[must_use]
    pub fn definition(&self) -> Prompt {
        let arguments = self.kind.takes_symbol().then(|| {
            vec![
                PromptArgument::new(ARG_SYMBOL)
                    .with_description(self.symbol_argument.clone())
                    .with_required(false),
            ]
        });
        Prompt::new(self.name(), Some(self.description.clone()), arguments)
    }

    /// The messages of the prompt for the given arguments.
    ///
    /// # Errors
    /// `MCP-101` for an argument the prompt does not take, one that is no text, or a `symbol` that
    /// is empty, too long or holds a control character.
    pub fn render(&self, arguments: Option<&JsonObject>) -> Result<GetPromptResult, McpError> {
        let mut messages = vec![PromptMessage::new_text(MessageRole::User, &self.text)];
        if let Some(symbol) = self.symbol_of(arguments)? {
            let line = [self.symbol_label.as_str(), PROMPT_SYMBOL_SEPARATOR, &symbol].concat();
            messages.push(PromptMessage::new_text(MessageRole::User, line));
        }
        Ok(GetPromptResult::new(messages).with_description(&self.description))
    }

    /// The `symbol` the caller gave, checked; `None` if there is none.
    fn symbol_of(&self, arguments: Option<&JsonObject>) -> Result<Option<String>, McpError> {
        let invalid = || McpError::ArgumentsInvalid(ARG_SYMBOL.to_owned());
        let Some(given) = arguments.filter(|given| !given.is_empty()) else {
            return Ok(None);
        };
        if !self.kind.takes_symbol() || given.keys().any(|key| key != ARG_SYMBOL) {
            return Err(invalid());
        }
        let symbol = given
            .get(ARG_SYMBOL)
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .ok_or_else(invalid)?;
        let fits = !symbol.is_empty()
            && symbol.chars().count() <= PROMPT_SYMBOL_MAX_CHARS
            && !symbol.chars().any(char::is_control);
        fits.then(|| symbol.to_owned())
            .map(Some)
            .ok_or_else(invalid)
    }
}
