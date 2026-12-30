//! The reference that the fetch of the tip of a followed branch asks for (ADR 0315).
//!
//! Source and target are built from fixed parts, the id of the work and the name that the
//! remote offered; the whole of both is checked as a reference name again, so no name can form a
//! pattern, a second reference or a way out of the namespace of the work.

use codeskimr_domain::WorkId;

use crate::consts::{
    BASE_FETCH_BRANCH_SOURCE, REFSPEC_FORCE, REFSPEC_SEPARATOR, WORK_FETCH_TARGET,
    WORK_NAME_NO_START, WORK_TARGET_SEPARATOR,
};

/// The pattern `+refs/heads/<name>:refs/codeskimr/work/<id>/<name>` for the branch `name`, or
/// `None` if the name is not a valid name of a reference or holds a wildcard.
pub(super) fn work_refspec(work: WorkId, name: &str) -> Option<String> {
    if name.starts_with(WORK_NAME_NO_START) {
        return None;
    }
    let source = [BASE_FETCH_BRANCH_SOURCE, name].concat();
    let target = [
        WORK_FETCH_TARGET,
        &work.get().to_string(),
        WORK_TARGET_SEPARATOR,
        name,
    ]
    .concat();
    let checked = |text: &str| gix::validate::reference::name(text.into()).is_ok();
    (checked(&source) && checked(&target))
        .then(|| [REFSPEC_FORCE, &source, REFSPEC_SEPARATOR, &target].concat())
}

#[cfg(test)]
#[path = "work_refspec_tests.rs"]
mod tests;
