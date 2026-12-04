//! Level 2 references in a container (ADR 0138): the building blocks of the container backend.
//!
//! This crate starts nothing by itself. It holds the parts that decide what is allowed, as plain
//! functions that tests can pin: the fixed, hardened argument list of a container for Podman and
//! Docker, the check of what an engine reports about itself, and the rules of the egress proxy
//! (which targets it may connect to, and which addresses it never reaches). The runner that
//! uses them comes with the next package.

mod args;
mod consts;
mod egress;
mod engine;
mod image;
mod info;

pub use args::{ArgsError, ContainerSpec, Network, create_args};
pub use egress::{Allowlist, Refusal, Target, is_blocked_address};
pub use engine::Engine;
pub use image::{ImageError, ImageRef};
pub use info::{Daemon, InfoError, classify_info};
