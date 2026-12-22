//! The two commands behind the switch "Start with the login" of the settings (ADR 0271): what the
//! operating system says now, and switching the entry on or off.
//!
//! No command takes a path or a program: the entry always points at the program that is running.
//! Changing it is a change to the start list of the user's account, so it needs the right to manage
//! and the token. Whoever holds both, also over REST, can switch it (ADR 0271); the server listens
//! on the loopback address only.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    ports::Autostart,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};

use crate::consts::{
    AUTOSTART_SET, AUTOSTART_SET_DESCRIPTION, AUTOSTART_SET_TITLE, AUTOSTART_STATUS,
    AUTOSTART_STATUS_DESCRIPTION, AUTOSTART_STATUS_TITLE,
};

/// What the switch shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AutostartStatus {
    /// Whether this system can start the program at login (Windows and macOS).
    pub supported: bool,
    /// Whether the entry exists now.
    pub enabled: bool,
}

/// The state of the entry; a system without one is off.
fn status(entry: &dyn Autostart) -> Result<AutostartStatus, CodedError> {
    let supported = entry.supported();
    Ok(AutostartStatus {
        supported,
        enabled: supported && entry.enabled()?,
    })
}

/// What the commands share.
pub struct AutostartPorts {
    /// The start list of the system.
    pub entry: Arc<dyn Autostart>,
}

/// Tells whether the program starts with the login.
pub struct AutostartStatusCommand {
    /// What the command reads.
    pub ports: Arc<AutostartPorts>,
}

impl Command for AutostartStatusCommand {
    type Input = ();
    type Output = AutostartStatus;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(AUTOSTART_STATUS),
        title_key: AUTOSTART_STATUS_TITLE,
        description_key: AUTOSTART_STATUS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read; `APP-608` if the system cannot be asked.
    fn execute(&self, request: Request<'_, Self>) -> Result<AutostartStatus, CodedError> {
        access::require(request.principal, Permission::Read)?;
        status(self.ports.entry.as_ref())
    }
}

/// The input of `autostart.set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutostartInput {
    /// Whether the program should start with the login.
    pub enabled: bool,
}

/// Switches the start with the login on or off.
pub struct AutostartSet {
    /// What the command reads.
    pub ports: Arc<AutostartPorts>,
}

impl Command for AutostartSet {
    type Input = AutostartInput;
    type Output = AutostartStatus;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(AUTOSTART_SET),
        title_key: AUTOSTART_SET_TITLE,
        description_key: AUTOSTART_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage; `APP-608` if the system does not support the
    /// entry or it cannot be written.
    fn execute(&self, request: Request<'_, Self>) -> Result<AutostartStatus, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let entry = self.ports.entry.as_ref();
        entry.set(request.input.enabled)?;
        status(entry)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use codeskimr_codes::{Coded, ErrorCode};

    use super::*;

    /// A start list in memory.
    struct Memory {
        supported: bool,
        on: Mutex<bool>,
    }

    impl Autostart for Memory {
        fn supported(&self) -> bool {
            self.supported
        }

        fn enabled(&self) -> Result<bool, CodedError> {
            Ok(*self.on.lock().unwrap())
        }

        fn set(&self, on: bool) -> Result<(), CodedError> {
            if !self.supported {
                return Err(CodedError::new(ErrorCode::AutostartFailed));
            }
            *self.on.lock().unwrap() = on;
            Ok(())
        }
    }

    fn memory(supported: bool) -> Memory {
        Memory {
            supported,
            on: Mutex::new(false),
        }
    }

    #[test]
    fn the_status_follows_the_entry() {
        let entry = memory(true);
        assert_eq!(
            status(&entry).unwrap(),
            AutostartStatus {
                supported: true,
                enabled: false
            }
        );
        entry.set(true).unwrap();
        assert!(status(&entry).unwrap().enabled);
    }

    #[test]
    fn a_system_without_the_entry_is_off_and_refuses_to_switch_on() {
        let entry = memory(false);
        let seen = status(&entry).unwrap();
        assert!(!seen.supported && !seen.enabled);
        assert_eq!(
            entry.set(true).unwrap_err().code(),
            ErrorCode::AutostartFailed
        );
    }
}
