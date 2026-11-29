//! The text of the command `bridges` (ADR 0126), made from the same JSON answer as `--json`: the
//! bridge rules of a project, each with what it linked, then the first links of the rule.

use codeskimr_codes::i18n::{
    CLI_BRIDGES_LINK, CLI_BRIDGES_NONE, CLI_BRIDGES_RULE, CLI_BRIDGES_RULE_UNSCANNED,
    CLI_BRIDGES_RULE_WIDE, CLI_BRIDGES_UNSCANNED,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::consts::{LIST_INDENT, arg, key};
use crate::speech::{Speaker, child, count, entries, field, text};

fn link_line(speak: &Speaker<'_>, link: &Value) -> Result<String, I18nError> {
    let (from, to) = (child(link, key::FROM), child(link, key::TO));
    let said = speak.say(
        CLI_BRIDGES_LINK,
        &[
            (arg::FROM, text(field(&from, key::QUALIFIED_NAME))),
            (arg::FROM_PATH, text(field(&from, key::PATH))),
            (arg::TO, text(field(&to, key::QUALIFIED_NAME))),
            (arg::TO_PATH, text(field(&to, key::PATH))),
        ],
    )?;
    Ok([LIST_INDENT, LIST_INDENT, said.as_str()].concat())
}

/// A rule before the first scan: what it says, but no count that could read as "checked".
fn unscanned_line(speak: &Speaker<'_>, rule: &Value) -> Result<String, I18nError> {
    let head = speak.say(
        CLI_BRIDGES_RULE_UNSCANNED,
        &[
            (arg::NAME, text(field(rule, key::NAME))),
            (arg::KIND, text(field(rule, key::KIND))),
            (arg::CONTRACT, text(field(rule, key::CONTRACT))),
        ],
    )?;
    Ok([LIST_INDENT, head.as_str()].concat())
}

fn rule_lines(speak: &Speaker<'_>, rule: &Value) -> Result<Vec<String>, I18nError> {
    let message = if rule.get(key::CODE).is_some_and(|code| !code.is_null()) {
        CLI_BRIDGES_RULE_WIDE
    } else {
        CLI_BRIDGES_RULE
    };
    let head = speak.say(
        message,
        &[
            (arg::NAME, text(field(rule, key::NAME))),
            (arg::KIND, text(field(rule, key::KIND))),
            (arg::CONTRACT, text(field(rule, key::CONTRACT))),
            (arg::COUNT, count(rule, key::LINKS)),
            (arg::CODE, text(field(rule, key::CODE))),
        ],
    )?;
    let mut lines = vec![[LIST_INDENT, head.as_str()].concat()];
    for link in entries(rule, key::SAMPLE) {
        lines.push(link_line(speak, link)?);
    }
    Ok(lines)
}

/// `bridges`: one line for every rule, each followed by its first links.
pub(crate) fn bridges_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let rules = entries(answer, key::RULES);
    if rules.is_empty() {
        return Ok(vec![speak.say(CLI_BRIDGES_NONE, &[])?]);
    }
    if answer.get(key::SCANNED).and_then(Value::as_bool) == Some(false) {
        let mut lines = vec![speak.say(CLI_BRIDGES_UNSCANNED, &[])?];
        for rule in rules {
            lines.push(unscanned_line(speak, rule)?);
        }
        return Ok(lines);
    }
    let mut lines = Vec::new();
    for rule in rules {
        lines.extend(rule_lines(speak, rule)?);
    }
    Ok(lines)
}

#[cfg(test)]
#[path = "bridges_text_tests.rs"]
mod tests;
