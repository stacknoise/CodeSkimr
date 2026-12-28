//! The files of a snapshot that a frame of a stack trace names (ADR 0311).
//!
//! The path of the trace is the path of the build machine. It is cut into segments, brought to
//! one form and compared with the end of the paths of the snapshot, the longest tail first. It
//! is never opened.

use codeskimr_domain::{Frame, RelativePath, SnapshotId};

use crate::error::CodedError;
use crate::ports::CodeIndex;

mod consts;
use self::consts::{
    CURRENT, DRIVE_MARK, MAX_FILES_PER_TAIL, MAX_TAIL_SEGMENTS, PARENT, SEGMENT_SEPARATOR,
    SEPARATORS,
};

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
        let found = files_with_tail(index, snapshot, &tail)?;
        if !found.is_empty() {
            return Ok(found);
        }
    }
    Ok(Vec::new())
}

fn files_with_tail(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    tail: &str,
) -> Result<Vec<RelativePath>, CodedError> {
    let exact = at_a_border(
        index.files_ending_with(snapshot, tail, false, MAX_FILES_PER_TAIL)?,
        tail,
    );
    if !exact.is_empty() {
        return Ok(exact);
    }
    let mut ignoring_case = at_a_border(
        index.files_ending_with(snapshot, tail, true, MAX_FILES_PER_TAIL)?,
        tail,
    );
    if ignoring_case.len() == 1 {
        Ok(std::mem::take(&mut ignoring_case))
    } else {
        Ok(Vec::new())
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
