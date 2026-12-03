//! The name under which the person at this computer writes and approves instructions.

use super::consts::LOCAL_AUTHOR;
use crate::consts::{ENV_LOGNAME, ENV_USER, ENV_USERNAME, PERSON_NAME_MAX_CHARS};

/// The variables that name the user, the first that is set wins.
const NAME_VARIABLES: [&str; 3] = [ENV_USERNAME, ENV_USER, ENV_LOGNAME];

/// The name of the user of the operating system: what the environment says (`env` reads a
/// variable), without control characters, invisible formatting characters and blanks around it, and cut to a
/// sensible length. Until the team edition has
/// accounts (ADR 0068) there is one person per installation, so this is the name that shows who
/// wrote or approved an instruction. If the environment does not say, it is `local`.
pub(crate) fn person_name(env: impl Fn(&str) -> Option<String>) -> String {
    NAME_VARIABLES
        .iter()
        .filter_map(|key| env(key))
        .map(|name| clean(&name))
        .find(|name| !name.is_empty())
        .unwrap_or_else(|| LOCAL_AUTHOR.to_owned())
}

/// Invisible formatting characters that could reorder or hide text: zero-width characters, the
/// direction marks and overrides, the isolates and the byte order mark.
const FORMAT_RANGES: [(char, char); 5] = [
    ('\u{200B}', '\u{200F}'),
    ('\u{202A}', '\u{202E}'),
    ('\u{2060}', '\u{2064}'),
    ('\u{2066}', '\u{2069}'),
    ('\u{FEFF}', '\u{FEFF}'),
];

/// Whether the character may be part of a shown name.
fn is_shown(one: char) -> bool {
    !one.is_control()
        && !FORMAT_RANGES
            .iter()
            .any(|(from, to)| (*from..=*to).contains(&one))
}

/// The name without control and invisible formatting characters, without blanks at its ends and
/// at most `PERSON_NAME_MAX_CHARS` characters long.
fn clean(name: &str) -> String {
    let shown: String = name.chars().filter(|one| is_shown(*one)).collect();
    shown
        .trim()
        .chars()
        .take(PERSON_NAME_MAX_CHARS)
        .collect::<String>()
        .trim_end()
        .to_owned()
}
