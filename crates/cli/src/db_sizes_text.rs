//! The text of the command `db-sizes` (ADR 0125), made from the same JSON answer as `--json`:
//! how full the file of a project is, then every table and index with its room, the largest first.

use codeskimr_codes::i18n::{
    CLI_COMPACT_DONE, CLI_DB_SIZES_HEAD, CLI_DB_SIZES_LINE, CLI_DB_SIZES_NONE, CLI_DB_SIZES_SIZE,
    CLI_DB_SIZES_SIZE_BYTES,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::consts::{LIST_INDENT, SIZE_STEP, SIZE_TENTHS, SIZE_UNITS, arg, key};
use crate::speech::{Speaker, count, entries, field, text};

/// `bytes` in the largest unit that leaves a whole part, with a tenth from the first step up.
fn size_text(speak: &Speaker<'_>, bytes: u64) -> Result<String, I18nError> {
    let mut tenths = bytes.saturating_mul(SIZE_TENTHS);
    let mut steps = 0;
    while tenths >= SIZE_STEP * SIZE_TENTHS && steps + 1 < SIZE_UNITS.len() {
        tenths /= SIZE_STEP;
        steps += 1;
    }
    let unit_name = text(
        SIZE_UNITS
            .get(steps)
            .copied()
            .unwrap_or_default()
            .to_owned(),
    );
    if steps == 0 {
        let shown = [
            (arg::WHOLE, FluentValue::from(bytes)),
            (arg::UNIT, unit_name),
        ];
        return speak.say(CLI_DB_SIZES_SIZE_BYTES, &shown);
    }
    let shown = [
        (arg::WHOLE, FluentValue::from(tenths / SIZE_TENTHS)),
        (arg::TENTHS, FluentValue::from(tenths % SIZE_TENTHS)),
        (arg::UNIT, unit_name),
    ];
    speak.say(CLI_DB_SIZES_SIZE, &shown)
}

fn bytes_of(value: &Value, name: &str) -> u64 {
    value.get(name).and_then(Value::as_u64).unwrap_or_default()
}

fn space_line(speak: &Speaker<'_>, space: &Value) -> Result<String, I18nError> {
    let line = speak.say(
        CLI_DB_SIZES_LINE,
        &[
            (arg::NAME, text(field(space, key::NAME))),
            (arg::KIND, text(field(space, key::KIND))),
            (
                arg::SIZE,
                text(size_text(speak, bytes_of(space, key::BYTES))?),
            ),
            (
                arg::UNUSED,
                text(size_text(speak, bytes_of(space, key::UNUSED_BYTES))?),
            ),
            (arg::CELLS, count(space, key::CELLS)),
        ],
    )?;
    Ok([LIST_INDENT, line.as_str()].concat())
}

/// `compact`: the size of the file before and after.
pub(crate) fn compact_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    Ok(vec![speak.say(
        CLI_COMPACT_DONE,
        &[
            (
                arg::BEFORE,
                text(size_text(speak, bytes_of(answer, key::BEFORE_BYTES))?),
            ),
            (
                arg::AFTER,
                text(size_text(speak, bytes_of(answer, key::AFTER_BYTES))?),
            ),
        ],
    )?])
}

/// `db-sizes`: the head with the totals, then one line for every table and index.
pub(crate) fn db_sizes_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let spaces = entries(answer, key::ENTRIES);
    if spaces.is_empty() {
        return Ok(vec![speak.say(CLI_DB_SIZES_NONE, &[])?]);
    }
    let mut lines = vec![speak.say(
        CLI_DB_SIZES_HEAD,
        &[
            (
                arg::USED,
                text(size_text(speak, bytes_of(answer, key::USED_BYTES))?),
            ),
            (
                arg::FREE,
                text(size_text(speak, bytes_of(answer, key::FREE_BYTES))?),
            ),
            (
                arg::PAGE,
                text(size_text(speak, bytes_of(answer, key::PAGE_BYTES))?),
            ),
        ],
    )?];
    for space in spaces {
        lines.push(space_line(speak, space)?);
    }
    Ok(lines)
}
