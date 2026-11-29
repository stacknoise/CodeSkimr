//! The text of `similar` and `constants`: one line for each function, constant or key.

use codeskimr_codes::i18n::{
    CLI_QUERY_CONSTANT_BARE_LINE, CLI_QUERY_CONSTANT_LINE, CLI_QUERY_KEY_LINE, CLI_QUERY_KEYS_HEAD,
    CLI_QUERY_KEYS_NOT_SEARCHED, CLI_QUERY_NONE, CLI_QUERY_SIMILAR_LINE,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::consts::{LIST_INDENT, arg, key};
use crate::speech::{Speaker, count, entries, field, text};

/// `similar`: the functions, the most similar first.
pub fn similar_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let found = entries(answer, key::MATCHES);
    if found.is_empty() {
        return Ok(vec![speak.say(CLI_QUERY_NONE, &[])?]);
    }
    found
        .iter()
        .map(|hit| {
            speak.say(
                CLI_QUERY_SIMILAR_LINE,
                &[
                    (arg::PERCENT, count(hit, key::SIMILARITY_PERCENT)),
                    (arg::KIND, text(field(hit, key::KIND))),
                    (arg::NAME, text(field(hit, key::QUALIFIED_NAME))),
                    (arg::PATH, text(field(hit, key::PATH))),
                    (arg::LINE, count(hit, key::LINE)),
                    (arg::END, count(hit, key::END_LINE)),
                ],
            )
        })
        .collect()
}

fn constant_line(speak: &Speaker<'_>, constant: &Value) -> Result<String, I18nError> {
    let named = [
        (arg::NAME, text(field(constant, key::QUALIFIED_NAME))),
        (arg::PATH, text(field(constant, key::PATH))),
    ];
    if constant.get(key::SIGNATURE).is_some_and(Value::is_string) {
        let mut all = named.to_vec();
        all.push((arg::SIGNATURE, text(field(constant, key::SIGNATURE))));
        speak.say(CLI_QUERY_CONSTANT_LINE, &all)
    } else {
        speak.say(CLI_QUERY_CONSTANT_BARE_LINE, &named)
    }
}

fn key_line(speak: &Speaker<'_>, found: &Value) -> Result<String, I18nError> {
    let line = speak.say(
        CLI_QUERY_KEY_LINE,
        &[
            (arg::KIND, text(field(found, key::KIND))),
            (arg::NAME, text(field(found, key::NAME))),
            (arg::PATH, text(field(found, key::PATH))),
            (arg::LINE, count(found, key::LINE)),
        ],
    )?;
    Ok([LIST_INDENT, line.as_str()].concat())
}

/// `constants`: the constants, then the keys, or that the keys were not looked at.
pub fn constants_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let constants = entries(answer, key::CONSTANTS);
    let keys = entries(answer, key::KEYS);
    let searched = answer.get(key::KEYS_SEARCHED).and_then(Value::as_bool) == Some(true);
    let mut lines = constants
        .iter()
        .map(|constant| constant_line(speak, constant))
        .collect::<Result<Vec<_>, _>>()?;
    if !keys.is_empty() {
        lines.push(speak.say(CLI_QUERY_KEYS_HEAD, &[])?);
        for found in keys {
            lines.push(key_line(speak, found)?);
        }
    }
    if !searched {
        lines.push(speak.say(CLI_QUERY_KEYS_NOT_SEARCHED, &[])?);
    }
    if constants.is_empty() && keys.is_empty() {
        lines.insert(0, speak.say(CLI_QUERY_NONE, &[])?);
    }
    Ok(lines)
}
