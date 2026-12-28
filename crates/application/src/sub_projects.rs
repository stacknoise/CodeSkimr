//! The rules of sub projects that the core checks itself (ADR 0256): a sub path is a folder path,
//! sub paths never overlap, and a name of a sub project is unique among all projects. A client
//! that skips these rules in its tree gets an error and nothing is created.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectName, ProjectSource, RelativePath};

use crate::browse::first_overlap;
use crate::consts::{
    EXTENSION_MARK, GIT_DIR_NAME, GIT_DIR_SHORT_PREFIX, PATH_SEPARATOR, SUB_PATH_MAX_LEN,
    SUB_PATH_OPTION_MARK, SUB_PROJECT_NAME_SEPARATOR, WINDOWS_DEVICE_NUMBERS,
    WINDOWS_NUMBERED_RESERVED, WINDOWS_PART_TRAILING, WINDOWS_RESERVED_NAMES,
};
use crate::error::CodedError;
use crate::ports::SubProjectRequest;
use crate::scope::folder;
use crate::selection::Selection;

/// The sub path that `text` names, in the form the projects use (forward slashes, no `./` in
/// front, no separator at the end).
///
/// # Errors
/// `PRJ-107` for a path that is empty, absolute, names a drive, has a `..` part, a control
/// character (also NUL) or is longer than [`SUB_PATH_MAX_LEN`], and for one with a part that starts
/// with `-`, is the folder of Git in any spelling or is a name that Windows reserves for a device.
pub fn checked_sub_path(text: &str) -> Result<RelativePath, CodedError> {
    let tidy = Selection::new(&[text.to_owned()]);
    tidy.paths()
        .first()
        .filter(|path| path.chars().count() <= SUB_PATH_MAX_LEN)
        .filter(|path| path.split(PATH_SEPARATOR).all(is_safe_part))
        .and_then(|path| folder(path))
        .ok_or_else(|| CodedError::new(ErrorCode::SubPathInvalid))
}

/// Whether one part of a sub path is harmless on every system: no option mark in front, not the
/// folder of Git and no device name of Windows.
fn is_safe_part(part: &str) -> bool {
    !part.starts_with(SUB_PATH_OPTION_MARK) && is_portable_name(part)
}

/// Whether the name of a file or folder is harmless on every system: not the folder of Git in any
/// spelling (also its short names of Windows) and no device name of Windows, with or without an
/// extension. A name that starts with an option mark is fine here; that matters to a command line
/// only.
#[must_use]
pub fn is_portable_name(part: &str) -> bool {
    let name = part.trim_end_matches(WINDOWS_PART_TRAILING).to_lowercase();
    let stem = name
        .split(EXTENSION_MARK)
        .next()
        .unwrap_or_default()
        .trim_end();
    name != GIT_DIR_NAME
        && !is_short_git_name(&name)
        && !WINDOWS_RESERVED_NAMES.contains(&stem)
        && !is_numbered_device(stem)
}

/// Whether `name` is a short name of the folder of Git, `git~` and a number.
fn is_short_git_name(name: &str) -> bool {
    name.strip_prefix(GIT_DIR_SHORT_PREFIX)
        .is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

/// Whether `stem` is `com` or `lpt` followed by one number, such as `com1`.
fn is_numbered_device(stem: &str) -> bool {
    WINDOWS_NUMBERED_RESERVED.iter().any(|device| {
        stem.strip_prefix(device).is_some_and(|number| {
            let mut chars = number.chars();
            chars
                .next()
                .is_some_and(|digit| WINDOWS_DEVICE_NUMBERS.contains(digit))
                && chars.next().is_none()
        })
    })
}

/// Whether the path is a sub path in the tidy form that [`checked_sub_path`] gives; a client that
/// skips the check cannot slip `../x`, `/abs` or `a//b` past the core.
fn is_tidy(path: &RelativePath) -> bool {
    checked_sub_path(path.as_str()).is_ok_and(|tidy| tidy == *path)
}

/// Whether the source of a sub project is the source of its main project plus the sub path: the
/// folder below the main folder, or for Git the very same repository, branch and credential (the
/// sub path then lies inside the shared clone). The caller composed it; the core does not trust
/// that.
///
/// # Errors
/// `PRJ-107` if a folder source is not the main folder plus the sub path, `PRJ-110` if the kinds
/// of the two sources differ or a Git source is not the one of the main project.
pub fn check_source(main: &ProjectSource, request: &SubProjectRequest) -> Result<(), CodedError> {
    match (main, &request.source) {
        (ProjectSource::Folder(main), ProjectSource::Folder(sub)) => {
            let expected = std::path::Path::new(main.as_str()).join(
                request
                    .path
                    .as_str()
                    .split(PATH_SEPARATOR)
                    .collect::<std::path::PathBuf>(),
            );
            if std::path::Path::new(sub.as_str()) == expected {
                Ok(())
            } else {
                Err(CodedError::new(ErrorCode::SubPathInvalid))
            }
        }
        (ProjectSource::Git { .. }, ProjectSource::Git { .. }) if *main == request.source => Ok(()),
        _ => Err(CodedError::new(ErrorCode::SubProjectSourceUnsupported)),
    }
}

/// Checks a request for new sub projects against what exists: the folders of the sub projects of
/// the main project (`taken_paths`) and the names of all projects (`taken_names`).
///
/// # Errors
/// `PRJ-108` if a folder overlaps one that is taken or another of the request, `PRJ-111` if a name
/// is taken or used twice in the request.
pub fn check_requests(
    taken_paths: &[RelativePath],
    taken_names: &[ProjectName],
    requests: &[SubProjectRequest],
) -> Result<(), CodedError> {
    let mut paths: Vec<RelativePath> = taken_paths.to_vec();
    paths.extend(requests.iter().map(|request| request.path.clone()));
    if requests.iter().any(|request| !is_tidy(&request.path)) {
        return Err(CodedError::new(ErrorCode::SubPathInvalid));
    }
    if first_overlap(&paths).is_some() {
        return Err(CodedError::new(ErrorCode::SubPathOverlaps));
    }
    let mut names: Vec<&ProjectName> = taken_names.iter().collect();
    for request in requests {
        if request.name.as_str().contains(SUB_PROJECT_NAME_SEPARATOR) {
            return Err(CodedError::new(ErrorCode::ProjectNameInvalid));
        }
        if names.contains(&&request.name) {
            return Err(CodedError::new(ErrorCode::SubProjectNameTaken));
        }
        names.push(&request.name);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{FolderPath, ProjectSource};

    use super::*;

    fn path(text: &str) -> RelativePath {
        RelativePath::new(text).unwrap()
    }

    fn request(name: &str, at: &str) -> SubProjectRequest {
        SubProjectRequest {
            name: ProjectName::new(name).unwrap(),
            path: path(at),
            source: ProjectSource::Folder(FolderPath::new(format!("/main/{at}")).unwrap()),
        }
    }

    #[test]
    fn a_sub_path_is_tidied_and_a_path_that_leaves_the_folder_is_refused() {
        assert_eq!(
            checked_sub_path("src\\backend/").unwrap(),
            path("src/backend")
        );
        assert_eq!(checked_sub_path("./web").unwrap(), path("web"));
        for bad in [
            "", ".", "/abs", "../up", "a/../b", "C:/x", "a//b", "a\u{7}b",
        ] {
            let error = checked_sub_path(bad).unwrap_err();
            assert_eq!(
                codeskimr_codes::Coded::code(&error),
                ErrorCode::SubPathInvalid,
                "{bad}"
            );
        }
    }

    #[test]
    fn a_sub_path_may_not_hide_an_option_the_folder_of_git_or_a_device_of_windows() {
        let long = "a/".repeat(SUB_PATH_MAX_LEN);
        let nul = "a\u{0}b";
        for bad in [
            "-rf",
            "web/-x",
            ".git",
            "web/.GIT",
            ".Git/hooks",
            ".git.",
            ".git ",
            "git~1",
            "web/GIT~2",
            "git~10.",
            "NUL",
            "src/con",
            "Aux.txt",
            "a/COM1",
            "lpt9.log",
            "com\u{b9}",
            "conin$",
            nul,
            &long,
        ] {
            assert!(checked_sub_path(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn harmless_names_close_to_the_reserved_ones_stay_allowed() {
        for fine in [
            "web",
            "src/gitlab",
            ".github",
            "console",
            "com10",
            "com",
            "a-b",
            "x/lpt0",
            "git~",
            "git~a",
            "git~1x",
        ] {
            assert!(checked_sub_path(fine).is_ok(), "{fine}");
        }
    }

    #[test]
    fn requests_may_not_overlap_each_other_or_what_exists() {
        let taken = [path("a")];
        let code = |result: Result<(), CodedError>| {
            result.map_err(|error| codeskimr_codes::Coded::code(&error))
        };
        assert_eq!(
            code(check_requests(
                &taken,
                &[],
                &[request("x", "b"), request("y", "b/c")]
            )),
            Err(ErrorCode::SubPathOverlaps)
        );
        assert_eq!(
            code(check_requests(&taken, &[], &[request("x", "a/b")])),
            Err(ErrorCode::SubPathOverlaps)
        );
        assert_eq!(
            code(check_requests(
                &taken,
                &[],
                &[request("x", "b"), request("y", "c")]
            )),
            Ok(())
        );
    }

    fn git(url: &str) -> ProjectSource {
        ProjectSource::Git {
            url: codeskimr_domain::GitUrl::new(url).unwrap(),
            branch: codeskimr_domain::BranchName::new("main").unwrap(),
            credential: None,
        }
    }

    #[test]
    fn a_git_sub_project_has_the_source_of_its_main_project() {
        let mut same = request("web", "web");
        same.source = git("https://example.org/a.git");
        assert!(check_source(&git("https://example.org/a.git"), &same).is_ok());
        let mut other = request("web", "web");
        other.source = git("https://example.org/b.git");
        for (main, sub) in [
            (git("https://example.org/a.git"), other),
            (git("https://example.org/a.git"), request("web", "web")),
        ] {
            let error = check_source(&main, &sub).unwrap_err();
            assert_eq!(
                codeskimr_codes::Coded::code(&error),
                ErrorCode::SubProjectSourceUnsupported
            );
        }
    }

    #[test]
    fn a_name_is_unique_among_all_projects_and_inside_the_request() {
        let taken = [ProjectName::new("web").unwrap()];
        let code = |result: Result<(), CodedError>| {
            result.map_err(|error| codeskimr_codes::Coded::code(&error))
        };
        assert_eq!(
            code(check_requests(&[], &taken, &[request("web", "w")])),
            Err(ErrorCode::SubProjectNameTaken)
        );
        assert_eq!(
            code(check_requests(
                &[],
                &[],
                &[request("x", "a"), request("x", "b")]
            )),
            Err(ErrorCode::SubProjectNameTaken)
        );
    }
}
