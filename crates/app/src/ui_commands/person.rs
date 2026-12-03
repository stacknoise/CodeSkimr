//! The name under which the person at this computer writes and approves instructions.

use super::consts::LOCAL_AUTHOR;
use crate::consts::{ENV_LOGNAME, ENV_USER, ENV_USERNAME};

/// The variables that name the user, the first that is set wins.
const NAME_VARIABLES: [&str; 3] = [ENV_USERNAME, ENV_USER, ENV_LOGNAME];

/// The name of the user of the operating system: what the environment says (`env` reads a
/// variable), without control characters and blanks around it. Until the team edition has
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

/// The name without control characters and without blanks at its ends.
fn clean(name: &str) -> String {
    name.chars()
        .filter(|one| !one.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}
