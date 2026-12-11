//! Technical constants that two or more crates share (ADR 0224).
//!
//! A leaf crate: it depends on no other crate and holds only `pub const` items, no logic, no
//! types and no limits (limits stay with their owner, ADR 0221).

mod consts;

pub use consts::{LAUNCH_CODE_PATH, LOOPBACK_HOST, MANIFEST_FILE};
