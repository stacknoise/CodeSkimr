//! The egress proxy of level 2 in a container (ADR 0138, amendment of 2026-12-04).
//!
//! The proxy is the only way out of the internal network of a run. The rules (`Allowlist`,
//! `is_blocked_address`) are plain functions of text and addresses; the proxy itself uses them
//! and nothing else of the workspace, so the program in its image stays small.

mod consts;
mod launch;
mod proxy;
mod rules;

pub use consts::{LOG_REFUSED, OPTION_LISTEN, READY_LINE};
pub use launch::{report_failure, run};
pub use proxy::{Connector, Proxy, Resolver, SystemConnector, SystemResolver};
pub use rules::{Allowlist, Refusal, Target, is_blocked_address};
