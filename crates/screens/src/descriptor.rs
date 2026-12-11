//! The descriptor that the read-only commands of the screens share.

use codeskimr_application::registry::{CommandDescriptor, CommandId};
use codeskimr_domain::Permission;

/// The descriptor of a command that only reads and needs the right to read.
#[must_use]
pub const fn diff_descriptor(
    id: &'static str,
    title_key: &'static str,
    description_key: &'static str,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key,
        description_key,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    }
}
