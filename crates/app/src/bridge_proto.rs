//! Drafts of bridge rules from `.proto` files (ADR 0126, point 5): every `rpc` of a `service`
//! becomes the draft of a rule of the kind `name`. Like the drafts from `OpenAPI` files it names
//! the symbols the call suggests on both sides and leaves the languages to the user. The file is
//! read by a small tokenizer that knows comments, quotes and blocks, not the whole language.

use codeskimr_application::config::{BridgeKind, BridgeRule};

use crate::bridge_suggest::{FileDrafts, side_of};
use crate::consts::{
    SUGGEST_BLOCK_CLOSE, SUGGEST_BLOCK_OPEN, SUGGEST_CLOSE, SUGGEST_LINE_COMMENT, SUGGEST_NEWLINE,
    SUGGEST_OPEN, SUGGEST_PROTO_NAME_JOIN, SUGGEST_PROTO_NAME_PREFIX, SUGGEST_PROTO_RPC,
    SUGGEST_PROTO_SEPARATOR, SUGGEST_PROTO_SERVICE, SUGGEST_QUOTES, SUGGEST_WORD_EXTRA,
};

/// What a `.proto` file is made of, as far as services are concerned.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Open,
    Close,
}

/// What is left of `rest` when it is read to its end.
fn end_of(rest: &str) -> &str {
    &rest[rest.len()..]
}

/// The part of `rest` behind the comment or the text in quotes it starts with; `None` if it
/// starts with neither.
fn skip_quoted_or_comment(rest: &str) -> Option<&str> {
    if rest.starts_with(SUGGEST_LINE_COMMENT) {
        return Some(
            rest.find(SUGGEST_NEWLINE)
                .map_or(end_of(rest), |end| &rest[end..]),
        );
    }
    if let Some(body) = rest.strip_prefix(SUGGEST_BLOCK_OPEN) {
        return Some(
            body.find(SUGGEST_BLOCK_CLOSE)
                .map_or(end_of(body), |end| &body[end + SUGGEST_BLOCK_CLOSE.len()..]),
        );
    }
    let quote = rest.chars().next().filter(|c| SUGGEST_QUOTES.contains(c))?;
    let body = &rest[quote.len_utf8()..];
    Some(
        body.find(quote)
            .map_or(end_of(body), |end| &body[end + quote.len_utf8()..]),
    )
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || SUGGEST_WORD_EXTRA.contains(&c)
}

/// The words and braces of `text`; comments and texts in quotes are left out.
fn tokens(text: &str) -> Vec<Token> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = skip_quoted_or_comment(rest) {
            rest = after;
            continue;
        }
        rest = &rest[c.len_utf8()..];
        if is_word_char(c) {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            found.push(Token::Word(std::mem::take(&mut word)));
        }
        if c == SUGGEST_OPEN {
            found.push(Token::Open);
        } else if c == SUGGEST_CLOSE {
            found.push(Token::Close);
        }
    }
    if !word.is_empty() {
        found.push(Token::Word(word));
    }
    found
}

/// The pairs of a service and a call of it, in the order of the file.
fn calls(tokens: &[Token]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut depth = usize::default();
    let mut inside: Option<(&str, usize)> = None;
    let mut at = usize::default();
    while let Some(token) = tokens.get(at) {
        match token {
            Token::Open => depth += 1,
            Token::Close => {
                depth = depth.saturating_sub(1);
                if inside.is_some_and(|(_, level)| depth < level) {
                    inside = None;
                }
            }
            Token::Word(word) => match (inside, word.as_str()) {
                (None, SUGGEST_PROTO_SERVICE) => {
                    if let (Some(Token::Word(name)), Some(Token::Open)) =
                        (tokens.get(at + 1), tokens.get(at + 1 + 1))
                    {
                        depth += 1;
                        inside = Some((name, depth));
                        at += 1 + 1;
                    }
                }
                (Some((service, level)), SUGGEST_PROTO_RPC) if depth == level => {
                    if let Some(Token::Word(call)) = tokens.get(at + 1) {
                        found.push((service.to_owned(), call.clone()));
                        at += 1;
                    }
                }
                _ => {}
            },
        }
        at += 1;
    }
    found
}

fn draft(service: &str, call: &str) -> BridgeRule {
    BridgeRule {
        name: [
            SUGGEST_PROTO_NAME_PREFIX,
            service,
            SUGGEST_PROTO_NAME_JOIN,
            call,
        ]
        .concat(),
        kind: BridgeKind::Name,
        contract: [service, SUGGEST_PROTO_SEPARATOR, call].concat(),
        provider: side_of(call),
        consumer: side_of(call),
        reason: None,
    }
}

/// The drafts of a `.proto` file: one per call of a service; a call that an earlier service of
/// the file has under the same names is listed once.
#[must_use]
pub(crate) fn drafts_from_proto(text: &str) -> FileDrafts {
    let mut drafts: Vec<BridgeRule> = Vec::new();
    for (service, call) in calls(&tokens(text)) {
        let rule = draft(&service, &call);
        if drafts.iter().all(|known| known.name != rule.name) {
            drafts.push(rule);
        }
    }
    FileDrafts { drafts, skipped: 0 }
}
