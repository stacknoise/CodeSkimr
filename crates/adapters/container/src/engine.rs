//! The two container engines.

use crate::consts::{DOCKER_PROGRAM, PODMAN_PROGRAM};

/// A container engine that the user installed. `CodeSkimr` never installs one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    /// Docker Engine or Docker Desktop.
    Docker,
    /// Podman, also with a `podman machine`.
    Podman,
}

impl Engine {
    /// The program that is looked up on the search path of the user.
    #[must_use]
    pub const fn program(self) -> &'static str {
        match self {
            Self::Docker => DOCKER_PROGRAM,
            Self::Podman => PODMAN_PROGRAM,
        }
    }
}
