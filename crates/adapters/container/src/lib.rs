//! Level 2 references in a container (ADR 0138): the building blocks of the container backend.
//!

//! functions that tests can pin: the fixed, hardened argument list of a container for Podman and
//! Docker, the check of what an engine reports about itself, and the rules of the egress proxy
//! (which targets it may connect to, and which addresses it never reaches). The runner that
//! uses them behind the `IndexRunner` port is `ContainerIndexRunner`; it talks to the engine only
//! through the `ContainerEngine` port.

mod args;
mod cli;
mod compile_db;
mod consts;
mod database;
mod egress;
mod engine;
mod error;
mod files;
mod image;
mod info;
mod lock;
mod provider;
mod runner;
mod staging;
mod strict_json;
mod tar;
mod verify;

pub use args::{ArgsError, ContainerSpec, Network, create_args};
pub use cli::{CliEngine, CliEngines};
pub use codeskimr_egress::{Allowlist, Refusal, Target, is_blocked_address};
pub use compile_db::{Rejection, check_compile_db, rewrite_root};
pub use engine::Engine;
pub use error::{ContainerRunError, Failure};
pub use files::{FilesError, project_files};
pub use image::{ImageError, ImageRef};
pub use info::{
    Daemon, InfoError, classify_info, docker_endpoint_is_local, podman_service_is_local,
};
pub use provider::{EngineProvider, FixedEngine};
pub use runner::{ContainerIndexRunner, owner_tag};
pub use verify::{Expected, Mismatch, check_container};
