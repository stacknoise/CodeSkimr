//! The files of a snapshot that a frame of a stack trace names (ADR 0311).
//!
//! The path of the trace is the path of the build machine. It is cut into segments, brought to
//! one form and compared with the end of the paths of the snapshot, the longest tail first. It
//! is never opened.

use std::time::{Duration, Instant};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Frame, RelativePath, SnapshotId};

use crate::error::CodedError;
use crate::ports::CodeIndex;

mod consts;
use self::consts::{
    CURRENT, DRIVE_MARK, MAX_FILES_PER_TAIL, MAX_TAIL_SEGMENTS, PARENT, SEGMENT_SEPARATOR,
    SEPARATORS,
};

/// The end of the time one request may take.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Deadline(Instant);

impl Deadline {
    /// The deadline `budget` from now.
    pub(crate) fn after(budget: Duration) -> Self {
        Self(Instant::now() + budget)
    }

    /// `TRC-501` once the time is over.
    pub(crate) fn check(self) -> Result<(), CodedError> {
        if Instant::now() >= self.0 {
            Err(CodedError::new(ErrorCode::StackTraceBudgetExceeded))
        } else {
            Ok(())
        }
    }
}

/// The segments of a path: one separator form, no empty, `.` or `..` segment and no drive
/// letter.
pub(crate) fn path_segments(path: &str) -> Vec<&str> {
    path.split(SEPARATORS)
        .filter(|segment| !segment.is_empty() && *segment != CURRENT && *segment != PARENT)
        .filter(|segment| !segment.ends_with(DRIVE_MARK))
        .collect()
}

/// The files of the snapshot that the frame names: those that match the longest tail of its path;
/// a match that differs only in case counts when it is the only one.
pub(crate) fn files_of_frame(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    frame: &Frame,
    deadline: Deadline,
) -> Result<Vec<RelativePath>, CodedError> {
    let Some(path) = &frame.file else {
        return Ok(Vec::new());
    };
    let segments = path_segments(path);
    let longest = segments.len().min(MAX_TAIL_SEGMENTS);
    for count in (1..=longest).rev() {
        let tail = segments
            .get(segments.len() - count..)
            .unwrap_or_default()
            .join(SEGMENT_SEPARATOR);
        deadline.check()?;
        match files_with_tail(index, snapshot, &tail)? {
            Tail::Files(found) => return Ok(found),
            Tail::Ambiguous => return Ok(Vec::new()),
            Tail::Nothing => {}
        }
    }
    Ok(Vec::new())
}

/// What the paths of the snapshot say about one tail.
enum Tail {
    /// These files end with it.
    Files(Vec<RelativePath>),
    /// No file does.
    Nothing,
    /// Too many files do, so that none of them can be taken for the frame.
    Ambiguous,
}

fn files_with_tail(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    tail: &str,
) -> Result<Tail, CodedError> {
    let wanted = MAX_FILES_PER_TAIL.saturating_add(1);
    let exact = at_a_border(
        index.files_ending_with(snapshot, tail, false, wanted)?,
        tail,
    );
    if exact.len() > MAX_FILES_PER_TAIL as usize {
        return Ok(Tail::Ambiguous);
    }
    if !exact.is_empty() {
        return Ok(Tail::Files(exact));
    }
    let mut ignoring_case =
        at_a_border(index.files_ending_with(snapshot, tail, true, wanted)?, tail);
    if ignoring_case.len() == 1 {
        Ok(Tail::Files(std::mem::take(&mut ignoring_case)))
    } else {
        Ok(Tail::Nothing)
    }
}

/// The paths whose tail starts at a segment border: the whole path or after a separator.
fn at_a_border(paths: Vec<RelativePath>, tail: &str) -> Vec<RelativePath> {
    paths
        .into_iter()
        .filter(|path| {
            let rest = path.as_str().len().saturating_sub(tail.len());
            rest == 0
                || path
                    .as_str()
                    .get(..rest)
                    .is_some_and(|front| front.ends_with(SEPARATORS))
        })
        .collect()
}
