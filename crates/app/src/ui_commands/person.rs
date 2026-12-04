//! The name under which the person at this computer writes and approves instructions.

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::Serialize;

use super::consts::{AUTH_ME, AUTH_ME_DESCRIPTION, AUTH_ME_TITLE, LOCAL_AUTHOR};
use crate::consts::{
    ENV_LOGNAME, ENV_USER, ENV_USERNAME, PERSON_NAME_FORMAT_RANGES, PERSON_NAME_MAX_CHARS,
};

/// The variables that name the user, the first that is set wins.
const NAME_VARIABLES: &[&str] = &[ENV_USERNAME, ENV_USER, ENV_LOGNAME];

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

/// The name of the person at this computer, read from the environment of the process.
pub(crate) fn current_person() -> String {
    person_name(|key| std::env::var(key).ok())
}

/// Whether the character may be part of a shown name.
fn is_shown(one: char) -> bool {
    !one.is_control()
        && !PERSON_NAME_FORMAT_RANGES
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

/// The answer of `auth.me`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MeOut {
    /// The name under which the caller writes annotations and instructions.
    pub name: String,
}

/// Says under which name the person at this computer writes (issue 515): the screens show "Mine"
/// from it, not from the author of the last annotation made in the browser.
pub struct AuthMe;

impl Command for AuthMe {
    type Input = ();
    type Output = MeOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(AUTH_ME),
        title_key: AUTH_ME_TITLE,
        description_key: AUTH_ME_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read.
    fn execute(&self, request: Request<'_, Self>) -> Result<MeOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        Ok(MeOut {
            name: current_person(),
        })
    }
}
