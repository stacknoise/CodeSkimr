//! Whether agents may write the explanations of symbols (ADR 0292).

use crate::consts::{EXPLAIN_AGENT_WRITE_OFF, EXPLAIN_AGENT_WRITE_ON};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The setting `explain.agent_write` of a project. Only the UI sets it.
    ExplainAgentWrite {
        /// Agents may not write explanations; `sync_explanations` is not listed. The default.
        Off => EXPLAIN_AGENT_WRITE_OFF,
        /// Agents may write explanations through `sync_explanations`.
        On => EXPLAIN_AGENT_WRITE_ON,
    }
);
