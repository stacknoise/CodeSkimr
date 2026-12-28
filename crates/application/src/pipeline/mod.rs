//! The scan pipeline (pipes and filters, blueprint section 7) and the typestate of a scan job.
//!
//! `flow` holds the generic engine, `stages` the six concrete stages built from the ports,
//! `job` the job lifecycle and `scanner` the entry point that ties them together.

mod analyze_watch;
mod carry;
mod flow;
mod job;
mod naming_log;
mod naming_state;
mod program_version;
mod report_step;
mod scanner;
mod shape;
mod stages;
mod workspace;

pub use crate::workers::analyze_workers;
pub use carry::Carried;
pub use flow::{
    Chain, Flow, Halt, Interruption, Pipeline, PipelineError, Single, Stage, StageContext,
};
pub use job::{Cancelled, Failed, Finished, Job, JobState, Queued, Running};
pub use naming_state::packs_changed;
pub use report_step::ReportStep;
pub use scanner::{JobResult, Level2Run, Scanner, ScannerPorts};
pub use stages::{Analyzed, Discovered, Measured, Persisted, Resolved, ScanRequest, ScanRun};
