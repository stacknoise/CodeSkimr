//! The start with the login of the user (ADR 0271; adapter: `crate::autostart` of the program).

use crate::error::CodedError;

/// The entry of the start with the login in the start list of the operating system.
pub trait Autostart: Send + Sync {
    /// Whether this system can start the program at login at all.
    fn supported(&self) -> bool;

    /// Whether the entry exists now.
    ///
    /// # Errors
    /// `APP-608` if the system cannot be asked.
    fn enabled(&self) -> Result<bool, CodedError>;

    /// Creates the entry (it then points at this program) or removes it.
    ///
    /// # Errors
    /// `APP-608` if the entry cannot be written or removed.
    fn set(&self, on: bool) -> Result<(), CodedError>;

    /// Points an entry that exists, but names another program than this one (the program was
    /// moved or replaced), at this program again. No entry stays no entry.
    ///
    /// # Errors
    /// `APP-608` if the entry cannot be read or written.
    fn refresh(&self) -> Result<(), CodedError> {
        Ok(())
    }
}
