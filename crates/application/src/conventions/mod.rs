//! The convention check of blueprint 10.4 (`check_conventions`): reads the code the way a scan
//! does and reports where it breaks the code rules of blueprint section 3.
//!
//! The check analyses the selected files afresh, so it sees edits that no scan has seen yet. Only
//! the layer rule (`CHK-103`) reads the stored references of the newest snapshot, so it does not
//! see unscanned edits. The report lists what it does not check in `not_checked`.

mod allowed;
mod baseline;
pub(crate) mod checker;
pub(crate) mod data_sink;
mod data_store;
mod duplicates;
mod file_data;
mod known;
mod layering;
mod length;
mod model;
mod preview;
mod stored;
mod trend;

pub use crate::consts::BASELINE_FILE;
pub use allowed::Marks;
pub use baseline::{Baseline, Identity, Known};
pub use checker::ConventionChecker;
pub use data_sink::CheckDataSink;
pub use data_store::{CheckDataStore, DataRow, HashedFile};
pub use file_data::{CheckedCallable, FileCheckData};
pub use known::{KnownFiles, KnownSource, StoredKnownFiles};
pub use model::{
    CheckReport, CheckRequest, Detail, Finding, Location, Measure, RuleSeverities, StoredProject,
    Unchecked, UncheckedLanguage,
};
pub use preview::{EntryMatches, PreviewKind, preview};
pub use trend::{ConventionFigures, ConventionSource, ConventionStep, ConventionStore};
