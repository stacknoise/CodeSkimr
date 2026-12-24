//! The symbols to look at first in the Markdown of `change`: those of high level of attention with
//! their reasons (ADR 0291). It is made from the same answer as `--json`.

use codeskimr_codes::i18n::{CHANGE_MD_RISK, CHANGE_MD_RISK_LINE, CHANGE_MD_RISK_REASON};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::change_text::titled;
use crate::consts::change::{RISK_LEVEL_HIGH, RISK_REASON_SEPARATOR, field_name, name};
use crate::consts::key;
use crate::speech::{Speaker, code, count, entries, field, text};

/// The text of one reason of a line, with the number behind it if it has one.
fn reason_text(speak: &Speaker<'_>, reason: &Value) -> Result<String, I18nError> {
    speak.say(
        CHANGE_MD_RISK_REASON,
        &[
            (name::REASON, text(field(reason, field_name::REASON))),
            (name::COUNT, count(reason, key::COUNT)),
        ],
    )
}

/// The line of one symbol: its kind, its name in a code span and its reasons.
fn risk_line(speak: &Speaker<'_>, entry: &Value) -> Result<String, I18nError> {
    let reasons = entries(entry, field_name::REASONS)
        .iter()
        .map(|reason| reason_text(speak, reason))
        .collect::<Result<Vec<_>, _>>()?
        .join(RISK_REASON_SEPARATOR);
    speak.say(
        CHANGE_MD_RISK_LINE,
        &[
            (name::KIND, text(field(entry, key::KIND))),
            (name::NAME, text(code(&field(entry, key::QUALIFIED_NAME)))),
            (name::REASONS, text(reasons)),
        ],
    )
}

/// The heading and the lines of the symbols of high level of attention, nothing if there are none
/// (or if the answer has no levels).
pub(crate) fn risk_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let lines = entries(answer, field_name::RISK)
        .iter()
        .filter(|entry| field(entry, field_name::LEVEL) == RISK_LEVEL_HIGH)
        .map(|entry| risk_line(speak, entry))
        .collect::<Result<Vec<_>, _>>()?;
    titled(speak, CHANGE_MD_RISK, lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_i18n::Messages;
    use serde_json::json;

    fn markdown(language: &str) -> String {
        let messages = Messages::load().unwrap();
        let speak = Speaker {
            messages: &messages,
            language,
        };
        let answer = json!({"risk": [
            {"kind": "method", "qualified_name": "Shop.Price`Round", "level": "high",
             "reasons": [{"reason": "open_usages", "hard": true, "count": 2},
                         {"reason": "untested", "hard": false, "count": null}]},
            {"kind": "method", "qualified_name": "Shop.Format", "level": "routine", "reasons": []}
        ]});
        risk_lines(&speak, &answer).unwrap().join("\n")
    }

    #[test]
    fn only_high_symbols_are_listed_with_their_reasons() {
        let text = markdown("en");
        assert!(text.contains("Look at these first"), "{text}");
        assert!(
            text.contains("2 usages not adapted; no test found"),
            "{text}"
        );
        assert!(!text.contains("Shop.Format"), "{text}");
        assert!(!text.contains("`Shop.Price`Round`"), "{text}");
    }

    #[test]
    fn german_text_exists_and_no_high_symbol_means_no_heading() {
        assert!(markdown("de").contains("Zuerst ansehen"));
        let messages = Messages::load().unwrap();
        let speak = Speaker {
            messages: &messages,
            language: "en",
        };
        assert!(risk_lines(&speak, &json!({})).unwrap().is_empty());
    }
}
