//! The path of an editor call (ADR 0261, decision 5; blueprint S-05): a plain path relative to the
//! root of the working copy. It is refused, never repaired, so a path that looks odd selects nothing.

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Placement, RelativePath};

use crate::consts::{
    EDITOR_PATH_FOREIGN, EDITOR_PATH_HERE, EDITOR_PATH_MAX_CHARS, EDITOR_PATH_SEPARATOR,
    EDITOR_PATH_UP,
};

/// The path of an editor call, checked.
///
/// # Errors
/// `EDT-101` for a path that is empty, too long, absolute, names a drive, has a backslash or a
/// control character, or has an empty part or a part `.` or `..`.
pub fn editor_path(text: &str) -> Result<RelativePath, CodedError> {
    let invalid = || CodedError::new(ErrorCode::EditorPathInvalid);
    let plain_part =
        |part: &str| !part.is_empty() && part != EDITOR_PATH_HERE && part != EDITOR_PATH_UP;
    let clean = !text.is_empty()
        && text.chars().count() <= EDITOR_PATH_MAX_CHARS
        && !text
            .chars()
            .any(|c| c.is_control() || EDITOR_PATH_FOREIGN.contains(&c))
        && text.split(EDITOR_PATH_SEPARATOR).all(plain_part);
    if clean {
        RelativePath::new(text).map_err(|_| invalid())
    } else {
        Err(invalid())
    }
}

/// The path of a file inside the project: for a sub project the sub path is cut off (the editor
/// names the file from the root of the working copy, the project from its own folder, ADR 0256).
///
/// # Errors
/// `EDT-203` for a file outside the sub path of the project.
pub fn project_path(
    placement: Option<&Placement>,
    wanted: &RelativePath,
) -> Result<RelativePath, CodedError> {
    let Some(placement) = placement else {
        return Ok(wanted.clone());
    };
    wanted
        .as_str()
        .strip_prefix(placement.path.as_str())
        .and_then(|rest| rest.strip_prefix(EDITOR_PATH_SEPARATOR))
        .and_then(|rest| RelativePath::new(rest).ok())
        .ok_or_else(|| CodedError::new(ErrorCode::EditorFileNotFound))
}

#[cfg(test)]
mod tests {
    use codeskimr_codes::Coded;

    use super::*;

    #[test]
    fn a_plain_relative_path_passes() {
        assert_eq!(editor_path("src/a/b.rs").unwrap().as_str(), "src/a/b.rs");
        assert!(editor_path("a b/c.d").is_ok());
    }

    #[test]
    fn everything_else_is_refused_with_the_same_code() {
        let too_long = "a".repeat(EDITOR_PATH_MAX_CHARS + 1);
        for bad in [
            "",
            "/etc/passwd",
            "../x",
            "a/../b",
            "a//b",
            "./a",
            "a/",
            "C:/x",
            "a\\b",
            "a\0b",
            "a\nb",
            &too_long,
        ] {
            let error = editor_path(bad).unwrap_err();
            assert_eq!(error.code().id(), "EDT-101", "{bad:?}");
        }
    }

    #[test]
    fn a_sub_project_sees_the_path_below_its_folder() {
        let placement = Placement {
            parent: None,
            path: RelativePath::new("src/backend").unwrap(),
        };
        let inside = RelativePath::new("src/backend/a/b.cs").unwrap();
        let mapped = project_path(Some(&placement), &inside).unwrap();
        assert_eq!(mapped.as_str(), "a/b.cs");
        for outside in ["src/backendx/a.cs", "src/web/a.cs", "src/backend"] {
            let path = RelativePath::new(outside).unwrap();
            let error = project_path(Some(&placement), &path).unwrap_err();
            assert_eq!(error.code().id(), "EDT-203", "{outside}");
        }
        assert_eq!(project_path(None, &inside).unwrap(), inside);
    }
}
