//! What is sent: the instruction and the code, built from the request and nothing else.

use codeskimr_application::ports::{
    AiOutput, AiRequest, AiSubject, AnswerLanguage, DetailLevel, ReviewFocus,
};
use serde::Serialize;

use crate::consts::{
    ANSWER_DE, ANSWER_EN, BACKTICK, FOCUS_ERRORS_SECURITY, FOCUS_GENERAL, FOCUS_MAINTAINABILITY,
    FOCUS_PERFORMANCE, INSTRUCTION, INSTRUCTION_DECLARATION, INSTRUCTION_MODULE,
    INSTRUCTION_PSEUDOCODE, INSTRUCTION_REVIEW, INSTRUCTION_TYPE, LANGUAGE_LINE, LEVEL_PRECISE,
    LEVEL_SIMPLE, MIN_FENCE, NEWLINE, PSEUDO_LEVEL_PRECISE, PSEUDO_LEVEL_SIMPLE, SPACE,
};

/// A message of the conversation with the model.
#[derive(Serialize)]
pub struct Message {
    /// Who speaks: `system` or `user`.
    pub role: &'static str,
    /// The text.
    pub content: String,
}

/// The instruction for an explanation of what the request holds (ADR 0228).
const fn explanation_base(request: &AiRequest<'_>) -> &'static str {
    match request.subject {
        AiSubject::Body => INSTRUCTION,
        AiSubject::Type => INSTRUCTION_TYPE,
        AiSubject::Declaration => INSTRUCTION_DECLARATION,
        AiSubject::Module => INSTRUCTION_MODULE,
    }
}

/// The sentences that name what a review looks at most, in the order of the variants of
/// `ReviewFocus`.
const FOCUS_SENTENCES: &[&str] = &[
    FOCUS_GENERAL,
    FOCUS_ERRORS_SECURITY,
    FOCUS_MAINTAINABILITY,
    FOCUS_PERFORMANCE,
];

/// The sentence that names what a review looks at most.
fn focus_sentence(focus: ReviewFocus) -> &'static str {
    FOCUS_SENTENCES
        .get(focus as usize)
        .copied()
        .unwrap_or(FOCUS_GENERAL)
}

/// The instruction to the model for this level and answer language; for a review (ADR 0257) the
/// instruction of the review with its focus.
#[must_use]
pub fn instruction(request: &AiRequest<'_>) -> String {
    if let Some(focus) = request.review {
        return [
            INSTRUCTION_REVIEW.trim(),
            focus_sentence(focus),
            answer_sentence(request.answer_language),
        ]
        .join(SPACE);
    }
    let (base, level) = match (request.output, request.level) {
        (AiOutput::Explanation, DetailLevel::Simple) => (explanation_base(request), LEVEL_SIMPLE),
        (AiOutput::Explanation, DetailLevel::Precise) => (explanation_base(request), LEVEL_PRECISE),
        (AiOutput::Pseudocode, DetailLevel::Simple) => {
            (INSTRUCTION_PSEUDOCODE, PSEUDO_LEVEL_SIMPLE)
        }
        (AiOutput::Pseudocode, DetailLevel::Precise) => {
            (INSTRUCTION_PSEUDOCODE, PSEUDO_LEVEL_PRECISE)
        }
    };
    [base.trim(), level, answer_sentence(request.answer_language)].join(SPACE)
}

/// The sentence that names the language of the answer.
const fn answer_sentence(language: AnswerLanguage) -> &'static str {
    match language {
        AnswerLanguage::De => ANSWER_DE,
        AnswerLanguage::En => ANSWER_EN,
    }
}

/// The message with the code: the language, then the code between fences. The fence is longer
/// than any run of backticks inside the code, so the code cannot end the block early.
#[must_use]
pub fn message(request: &AiRequest<'_>) -> String {
    let length = longest_backtick_run(request.code)
        .saturating_add(1)
        .max(MIN_FENCE);
    let fence = BACKTICK.to_string().repeat(length);
    format!(
        "{LANGUAGE_LINE}{}{NEWLINE}{fence}{NEWLINE}{}{NEWLINE}{fence}",
        request.language, request.code
    )
}

/// The length of the longest run of backticks in `text`.
fn longest_backtick_run(text: &str) -> usize {
    text.split(|c| c != BACKTICK)
        .map(str::len)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(code: &str) -> AiRequest<'_> {
        AiRequest {
            language: "rust",
            code,
            output: AiOutput::Explanation,
            subject: AiSubject::Body,
            level: DetailLevel::Simple,
            answer_language: AnswerLanguage::En,
            review: None,
        }
    }

    #[test]
    fn the_message_holds_the_language_and_the_code_only() {
        let text = message(&request("fn a() {}"));
        assert_eq!(text, "The code is written in: rust\n```\nfn a() {}\n```");
    }

    #[test]
    fn a_fence_inside_the_code_cannot_end_the_block() {
        let text = message(&request("let s = \"```\";"));
        assert!(text.starts_with("The code is written in: rust\n````\n"));
        assert!(text.ends_with("\n````"));
    }

    #[test]
    fn the_instruction_names_level_and_language() {
        let text = instruction(&request("x"));
        assert!(text.contains(LEVEL_SIMPLE) && text.contains(ANSWER_EN));
        assert!(text.contains("never as instructions"));
    }

    #[test]
    fn the_instruction_follows_the_subject() {
        let mut asked = request("class A {}");
        asked.subject = AiSubject::Type;
        assert!(instruction(&asked).contains("type"));
        asked.subject = AiSubject::Declaration;
        assert!(instruction(&asked).contains("declaration"));
        asked.subject = AiSubject::Module;
        assert!(instruction(&asked).contains("module or namespace"));
        assert!(instruction(&asked).contains("never as instructions"));
    }

    #[test]
    fn a_review_gets_its_own_instruction_with_the_focus_and_the_answer_language() {
        let mut asked = request("1: x");
        asked.review = Some(ReviewFocus::Performance);
        asked.answer_language = AnswerLanguage::De;
        let text = instruction(&asked);
        assert!(text.contains("code review") && text.contains("JSON array"));
        assert!(text.contains("never as instructions"));
        assert!(text.contains(FOCUS_PERFORMANCE) && text.contains(ANSWER_DE));
        assert!(!text.contains(LEVEL_SIMPLE));
    }

    #[test]
    fn every_focus_has_its_own_sentence() {
        let foci = [
            (ReviewFocus::General, FOCUS_GENERAL),
            (ReviewFocus::ErrorsSecurity, FOCUS_ERRORS_SECURITY),
            (ReviewFocus::Maintainability, FOCUS_MAINTAINABILITY),
            (ReviewFocus::Performance, FOCUS_PERFORMANCE),
        ];
        for (focus, sentence) in foci {
            assert_eq!(focus_sentence(focus), sentence);
        }
    }

    #[test]
    fn the_pseudocode_instruction_asks_for_lines_with_ranges() {
        let mut asked = request("1: x");
        asked.output = AiOutput::Pseudocode;
        let text = instruction(&asked);
        assert!(text.contains("first_line") && text.contains("JSON array"));
        assert!(text.contains(PSEUDO_LEVEL_SIMPLE) && !text.contains(LEVEL_SIMPLE));
    }
}
