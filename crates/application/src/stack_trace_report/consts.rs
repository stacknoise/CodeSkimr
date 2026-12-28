//! Fixed values of the report of a mapped stack trace (ADR 0311).

use codeskimr_domain::FrameStatus;

pub(crate) const LANGUAGE_CSHARP: &str = "csharp";
pub(crate) const LANGUAGE_JAVA: &str = "java";
pub(crate) const STATUS_NOT_FOUND: &str = "not_found";
pub(crate) const STATUS_LABELS: [(FrameStatus, &str); 5] = [
    (FrameStatus::Sure, "sure"),
    (FrameStatus::Probable, "probable"),
    (FrameStatus::Choice, "choice"),
    (FrameStatus::NotFound, STATUS_NOT_FOUND),
    (FrameStatus::Outside, "outside"),
];
pub(crate) const BASIS_LINE: &str = "line";
pub(crate) const BASIS_NAME: &str = "name";
pub(crate) const BASIS_BRIDGE: &str = "bridge";
pub(crate) const DEBUG_FRAME_REPORT: &str = "FrameReport";
pub(crate) const DEBUG_INDEX: &str = "index";
pub(crate) const DEBUG_STATUS: &str = "status";
