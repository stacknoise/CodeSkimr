//! What an agent may write into the layers and architecture rules of a project (ADR 0188).

use crate::consts::{
    ARCHITECTURE_WRITE_FULL, ARCHITECTURE_WRITE_OFF, ARCHITECTURE_WRITE_STRENGTHEN,
};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The setting `architecture.agent_write` of a project. Only the UI sets it.
    ArchitectureWrite {
        /// Nothing: `edit_architecture` is not allowed. The default.
        Off => ARCHITECTURE_WRITE_OFF,
        /// An agent may add layers and rules and narrow what a layer may use, but nothing that
        /// loosens the architecture.
        Strengthen => ARCHITECTURE_WRITE_STRENGTHEN,
        /// An agent may also loosen the architecture; the change is marked in the answer and the log.
        Full => ARCHITECTURE_WRITE_FULL,
    }
);
