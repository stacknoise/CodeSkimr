//! The bridge uses in the text of `usages`, `impact` and `change` (ADR 0126). They are declared by
//! the project, so they have no line and no confidence, and they are listed and counted apart from
//! the usages, as the screens do. The text is made from the same JSON answer as `--json`.

use codeskimr_codes::i18n::{
    CHANGE_BRIDGE_LINE, CHANGE_BRIDGED, CHANGE_MD_BRIDGED, CHANGE_MD_ITEM_BRIDGE,
    CLI_QUERY_BRIDGE_HEAD, CLI_QUERY_BRIDGE_LINE,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::consts::change::{NOT_TOUCHED_STATUS, field_name, name};
use crate::consts::{LIST_INDENT, arg, key};
use crate::speech::{Speaker, child, count, entries, field, text};

/// The listed bridge uses of an answer of `usages` or `impact`.
fn uses_of(answer: &Value) -> &[Value] {
    answer
        .get(key::VIA_BRIDGE)
        .map_or(&[][..], |via| entries(via, key::USAGES))
}

/// Whether the answer of `usages` or `impact` has bridge uses.
pub(crate) fn has_uses(answer: &Value) -> bool {
    !uses_of(answer).is_empty()
}

fn use_line(speak: &Speaker<'_>, found: &Value) -> Result<String, I18nError> {
    let other = child(found, key::OTHER);
    let said = speak.say(
        CLI_QUERY_BRIDGE_LINE,
        &[
            (arg::PATH, text(field(found, key::PATH))),
            (arg::KIND, text(field(&other, key::KIND))),
            (arg::NAME, text(field(&other, key::QUALIFIED_NAME))),
            (arg::RULE, text(field(found, key::RULE))),
            (arg::CONTRACT, text(field(found, key::CONTRACT))),
        ],
    )?;
    Ok([LIST_INDENT, said.as_str()].concat())
}

/// `usages` and `impact`: the heading and the bridge uses; nothing if there are none.
pub(crate) fn use_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let found = uses_of(answer);
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let numbers = [
        (arg::SHOWN, FluentValue::from(found.len())),
        (
            arg::TOTAL,
            count(&child(answer, key::VIA_BRIDGE), key::TOTAL),
        ),
    ];
    let mut lines = vec![speak.say(CLI_QUERY_BRIDGE_HEAD, &numbers)?];
    for entry in found {
        lines.push(use_line(speak, entry)?);
    }
    Ok(lines)
}

/// The numbers of the bridge uses at the head of a change.
pub(crate) fn summary_args(summary: &Value) -> [(&'static str, FluentValue<'static>); 2] {
    [
        (name::BRIDGED, count(summary, field_name::USAGES_BRIDGED)),
        (
            name::OPEN_BRIDGED,
            count(summary, field_name::USAGES_NOT_TOUCHED_BRIDGED),
        ),
    ]
}

fn has_bridged(summary: &Value) -> bool {
    summary
        .get(field_name::USAGES_BRIDGED)
        .and_then(Value::as_u64)
        .is_some_and(|bridged| bridged > 0)
}

/// `change`: the line with the number of the uses over a bridge; nothing if there are none.
pub(crate) fn change_summary(
    speak: &Speaker<'_>,
    summary: &Value,
) -> Result<Option<String>, I18nError> {
    if !has_bridged(summary) {
        return Ok(None);
    }
    speak.say(CHANGE_BRIDGED, &summary_args(summary)).map(Some)
}

/// `change --markdown`: the bullet with the number of the uses over a bridge.
pub(crate) fn markdown_summary(
    speak: &Speaker<'_>,
    summary: &Value,
) -> Result<Option<String>, I18nError> {
    if !has_bridged(summary) {
        return Ok(None);
    }
    speak
        .say(CHANGE_MD_BRIDGED, &summary_args(summary))
        .map(Some)
}

/// `change`: the consumers of a symbol over a bridge, one line each, under its usages.
pub(crate) fn change_lines(
    speak: &Speaker<'_>,
    entry: &Value,
    status: fn(&Speaker<'_>, &Value) -> Result<String, I18nError>,
) -> Result<Vec<String>, I18nError> {
    let mut lines = Vec::new();
    for found in entries(&child(entry, field_name::BRIDGED), key::ITEMS) {
        let said = speak.say(
            CHANGE_BRIDGE_LINE,
            &[
                (
                    name::NAME,
                    text(field(&child(found, key::FROM), key::QUALIFIED_NAME)),
                ),
                (name::PATH, text(field(found, key::PATH))),
                (name::RULE, text(field(found, key::RULE))),
                (name::CONTRACT, text(field(found, key::CONTRACT))),
                (name::STATUS, text(status(speak, found)?)),
            ],
        )?;
        lines.push([LIST_INDENT, said.as_str()].concat());
    }
    Ok(lines)
}

/// `change --markdown`: the consumers over a bridge that were not touched, as checklist items.
pub(crate) fn markdown_items(
    speak: &Speaker<'_>,
    (entry, symbol, cause): (&Value, &str, &str),
) -> Result<Vec<String>, I18nError> {
    let mut lines = Vec::new();
    for found in entries(&child(entry, field_name::BRIDGED), key::ITEMS) {
        if field(found, field_name::STATUS) != NOT_TOUCHED_STATUS {
            continue;
        }
        lines.push(speak.say(
            CHANGE_MD_ITEM_BRIDGE,
            &[
                (
                    name::PATH,
                    text(crate::change_text::code(&field(found, key::PATH))),
                ),
                (name::SYMBOL, text(crate::change_text::code(symbol))),
                (name::CAUSE, text(crate::speech::plain(cause))),
                (
                    name::RULE,
                    text(crate::change_text::code(&field(found, key::RULE))),
                ),
                (
                    name::HOLDER,
                    text(crate::change_text::code(&field(
                        &child(found, key::FROM),
                        key::QUALIFIED_NAME,
                    ))),
                ),
            ],
        )?);
    }
    Ok(lines)
}
