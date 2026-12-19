//! The rules of sub projects that the core checks itself (ADR 0256): a sub path is a folder path,
//! sub paths never overlap, and a name of a sub project is unique among all projects. A client
//! that skips these rules in its tree gets an error and nothing is created.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectName, ProjectSource, RelativePath};

use crate::browse::first_overlap;
use crate::consts::{PATH_SEPARATOR, SUB_PROJECT_NAME_SEPARATOR};
use crate::error::CodedError;
use crate::ports::SubProjectRequest;
use crate::scope::folder;
use crate::selection::Selection;

/// The sub path that `text` names, in the form the projects use (forward slashes, no `./` in
/// front, no separator at the end).
///
/// # Errors
/// `PRJ-107` for a path that is empty, absolute, names a drive, has a `..` part or a control
/// character.
pub fn checked_sub_path(text: &str) -> Result<RelativePath, CodedError> {
    let tidy = Selection::new(&[text.to_owned()]);
    tidy.paths()
        .first()
        .and_then(|path| folder(path))
        .ok_or_else(|| CodedError::new(ErrorCode::SubPathInvalid))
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
