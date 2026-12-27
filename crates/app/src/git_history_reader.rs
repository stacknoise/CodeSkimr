//! Reads the Git history of the folder of a project and masks secrets in it before it goes on
//! (ADR 0263, blueprint S-01).
//!
//! Subjects and paths come from a foreign repository and are stored and shown, so a token that
//! someone put into a commit message must not travel with them. The masking comes first and the
//! cutting to the length after it, so that no secret is cut in half. The names and addresses of
//! the authors are handed on as they are: the store turns the address into a hash and keeps the
//! name only while the project shows names.

use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    GitBlameReader, GitHistoryReader, HistoryRead, ProjectRepository,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, GitBlameFailure, GitBlameRead, GitCommitRead, ProjectId};
use codeskimr_source::{
    HistoryEnd, MAX_HISTORY_PATH_CHARS, MAX_HISTORY_SUBJECT_READ_CHARS, blame_file, head_of,
    read_history,
};

use crate::consts::{MAX_GIT_PATH_CHARS, MAX_GIT_SUBJECT_CHARS, MIN_MASK_MARGIN_CHARS};
use crate::project_roots::ProjectRoots;
use crate::redact::redact;

// The adapter cuts a subject or a path at its read limit before the masking (issue 2054). What
// the app keeps must lie far before that edge, or the fragment of a token could stay in it.
const _: () =
    assert!(MAX_GIT_SUBJECT_CHARS + MIN_MASK_MARGIN_CHARS <= MAX_HISTORY_SUBJECT_READ_CHARS);
const _: () = assert!(MAX_GIT_PATH_CHARS + MIN_MASK_MARGIN_CHARS <= MAX_HISTORY_PATH_CHARS);

/// The reader of the folders of the projects.
pub(crate) struct FolderHistory {
    projects: Arc<dyn ProjectRepository>,
    roots: ProjectRoots,
}

impl FolderHistory {
    /// A reader over the folders that `roots` names.
    pub(crate) fn new(projects: Arc<dyn ProjectRepository>, roots: ProjectRoots) -> Self {
        Self { projects, roots }
    }
}

/// `text` with every recognised secret masked first and then cut to `limit` characters.
fn masked(text: &str, limit: usize) -> String {
    redact(text).chars().take(limit).collect()
}

/// `text` masked and cut to `limit` characters like [`masked`], but a cut that falls inside a word
/// takes the rest of that word away too: a ticket number that straddles the cut must be no shorter
/// number (issue #2057).
fn masked_subject(text: &str, limit: usize) -> String {
    let whole = redact(text);
    let mut kept: Vec<char> = whole.chars().take(limit).collect();
    if whole.chars().nth(limit).is_some_and(char::is_alphanumeric) {
        let word_start = kept
            .iter()
            .rposition(|one| !one.is_alphanumeric())
            .map_or(0, |at| at + 1);
        // A subject that is one long word keeps the plain cut: nothing is left to shorten there.
        if word_start > 0 {
            kept.truncate(word_start);
        }
    }
    kept.into_iter().collect()
}

/// The commit with no recognised secret in its subject and its paths.
fn clean(mut commit: GitCommitRead) -> GitCommitRead {
    commit.subject = masked_subject(&commit.subject, MAX_GIT_SUBJECT_CHARS);
    for file in &mut commit.files {
        file.path = masked(&file.path, MAX_GIT_PATH_CHARS);
    }
    commit
}

/// Reads `folder`, handing masked batches to `sink`; the error of the sink ends the reading.
pub(crate) fn read_folder(
    folder: &Path,
    since: i64,
    sink: &mut dyn FnMut(Vec<GitCommitRead>) -> Result<(), CodedError>,
) -> Result<HistoryRead, CodedError> {
    let mut failure = None;
    let end = read_history(folder, since, &mut |batch| match sink(
        batch.into_iter().map(clean).collect(),
    ) {
        Ok(()) => ControlFlow::Continue(()),
        Err(error) => {
            failure = Some(error);
            ControlFlow::Break(())
        }
    });
    match (end, failure) {
        (_, Some(error)) => Err(error),
        (None, None) => Err(CodedError::new(ErrorCode::ProjectSourceInvalid)),
        (Some(HistoryEnd::Complete), None) => Ok(HistoryRead::Complete),
        (Some(HistoryEnd::Truncated | HistoryEnd::Stopped), None) => Ok(HistoryRead::Truncated),
    }
}

impl GitHistoryReader for FolderHistory {
    fn read(
        &self,
        project: ProjectId,
        since: i64,
        sink: &mut dyn FnMut(Vec<GitCommitRead>) -> Result<(), CodedError>,
    ) -> Result<HistoryRead, CodedError> {
        let project = self.projects.project(project)?;
        let folder = self.roots.of_checked(&project)?;
        read_folder(Path::new(folder.as_str()), since, sink)
    }
}

impl GitBlameReader for FolderHistory {
    fn blame(
        &self,
        project: ProjectId,
        path: &str,
        since: i64,
    ) -> Result<Result<GitBlameRead, GitBlameFailure>, CodedError> {
        let project = self.projects.project(project)?;
        let folder = self.roots.of_checked(&project)?;
        Ok(blame_file(Path::new(folder.as_str()), path, since))
    }

    fn head(&self, project: ProjectId) -> Result<Option<CommitHash>, CodedError> {
        let project = self.projects.project(project)?;
        let folder = self.roots.of_checked(&project)?;
        Ok(head_of(Path::new(folder.as_str())))
    }
}

/// Every commit of `dir`, masked, as the reader of the app hands it on (for tests).
#[cfg(test)]
pub(crate) fn read_all(dir: &Path) -> Vec<GitCommitRead> {
    let mut all = Vec::new();
    read_folder(dir, 0, &mut |batch| {
        all.extend(batch);
        Ok(())
    })
    .unwrap();
    all
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use codeskimr_domain::tickets_in;

    /// How many characters of the token stay at the cut: its prefix and no more.
    const TOKEN_PREFIX_ONLY: usize = 8;
    const CANARY_TOKEN: &str = "ghp_CANARYaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn git(dir: &Path, args: &[&str]) {
        let author = ["-c", "user.name=Ada", "-c", "user.email=ada@example.com"];
        let status = Command::new("git")
            .current_dir(dir)
            .args(author)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn a_token_in_a_subject_or_a_path_is_masked_before_it_goes_on() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        let name = format!("{CANARY_TOKEN}.txt");
        std::fs::write(dir.path().join(&name), "x").unwrap();
        git(dir.path(), &["add", &name]);
        git(
            dir.path(),
            &["commit", "-q", "-m", &format!("use {CANARY_TOKEN} here")],
        );
        let commits = read_all(dir.path());
        assert_eq!(commits.len(), 1);
        assert!(
            !commits[0].subject.contains("CANARY"),
            "{}",
            commits[0].subject
        );
        assert!(
            commits[0]
                .files
                .iter()
                .all(|file| !file.path.contains("CANARY"))
        );
    }

    #[test]
    fn a_token_at_the_place_where_the_subject_is_cut_is_masked_whole() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        let subject = format!("{} {CANARY_TOKEN}", "a".repeat(MAX_GIT_SUBJECT_CHARS - 8));
        git(
            dir.path(),
            &["commit", "-q", "--allow-empty", "-m", &subject],
        );
        let kept = &read_all(dir.path())[0].subject;
        assert!(!kept.contains("ghp_"), "{kept}");
        assert!(kept.chars().count() <= MAX_GIT_SUBJECT_CHARS);
    }

    /// A relative path of exactly `length` characters whose names are short enough for a file system.
    fn long_path(length: usize) -> String {
        const NAME_CHARS: usize = 100;
        let mut path = String::new();
        while path.len() < length {
            if !path.is_empty() {
                path.push('/');
            }
            let room = (length - path.len()).min(NAME_CHARS);
            path.push_str(&"d".repeat(room));
        }
        path
    }

    #[test]
    fn a_token_at_the_read_limit_of_the_adapter_leaves_nothing_in_a_subject_or_a_path() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        // The token starts a few characters before the adapter cuts, so its fragment is the last
        // thing the adapter keeps; the app must not hand it on.
        let fragment = &CANARY_TOKEN[..CANARY_TOKEN.len() / 2];
        let subject = format!(
            "{} {CANARY_TOKEN}",
            "a".repeat(MAX_HISTORY_SUBJECT_READ_CHARS - fragment.len() - 1)
        );
        let name = format!(
            "{}/{CANARY_TOKEN}",
            long_path(MAX_HISTORY_PATH_CHARS - fragment.len() - 1)
        );
        std::fs::create_dir_all(dir.path().join(name.rsplit_once('/').unwrap().0)).unwrap();
        std::fs::write(dir.path().join(&name), "x").unwrap();
        git(dir.path(), &["add", "-A"]);
        git(dir.path(), &["commit", "-q", "-m", &subject]);
        let commits = read_all(dir.path());
        assert_eq!(commits.len(), 1);
        assert!(!commits[0].subject.contains("ghp_"), "subject");
        assert!(!commits[0].subject.contains("CANARY"), "subject");
        assert!(
            commits[0]
                .files
                .iter()
                .all(|file| !file.path.contains("CANARY"))
        );
        assert!(
            commits[0]
                .files
                .iter()
                .all(|file| !file.path.contains("ghp_"))
        );
    }

    /// The masking shortens a text: a long value of a field named like a secret in front of the token becomes a short mark,
    /// and the fragment of the token at the cut of the adapter would move into what the app keeps.
    #[test]
    fn a_masked_block_in_front_of_the_cut_does_not_move_the_fragment_of_a_token_forward() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        // shorter than the shortest token the masking knows, so that it is no token any more
        let fragment = &CANARY_TOKEN[..CANARY_TOKEN.len().min(TOKEN_PREFIX_ONLY)];
        let begin = "password=";
        let end = " x ";
        let fixed = begin.len() + end.len();
        let body = "A".repeat(MAX_HISTORY_SUBJECT_READ_CHARS - fragment.len() - fixed);
        let subject = format!("{begin}{body}{end}{CANARY_TOKEN}");
        git(
            dir.path(),
            &["commit", "-q", "--allow-empty", "-m", &subject],
        );
        let kept = &read_all(dir.path())[0].subject;
        assert!(
            kept.contains("redacted"),
            "the control: the key is masked: {kept}"
        );
        assert!(!kept.contains("ghp_") && !kept.contains("CANARY"), "{kept}");
    }

    #[test]
    fn a_ticket_number_at_the_place_where_the_subject_is_cut_is_dropped_and_never_shortened() {
        let ticket = "SHOP-377";
        let straddling = format!("{} {ticket}", "a".repeat(MAX_GIT_SUBJECT_CHARS - 6));
        let kept = masked_subject(&straddling, MAX_GIT_SUBJECT_CHARS);
        assert!(!kept.contains("377") && !kept.contains("37"), "{kept}");
        assert_eq!(tickets_in(&kept), Vec::<String>::new(), "{kept}");
        // A number that fits whole stays, and so does a subject that is not cut.
        let fits = format!("{} {ticket}", "a".repeat(MAX_GIT_SUBJECT_CHARS - 20));
        assert_eq!(
            tickets_in(&masked_subject(&fits, MAX_GIT_SUBJECT_CHARS)),
            [ticket]
        );
        assert_eq!(masked_subject("short", MAX_GIT_SUBJECT_CHARS), "short");
        // One long word has no place to cut before: it keeps the plain cut and is not emptied.
        let one_word = "w".repeat(MAX_GIT_SUBJECT_CHARS + 5);
        assert_eq!(
            masked_subject(&one_word, MAX_GIT_SUBJECT_CHARS)
                .chars()
                .count(),
            MAX_GIT_SUBJECT_CHARS
        );
    }

    #[test]
    fn an_error_of_the_receiver_ends_the_reading_and_is_the_answer() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        git(dir.path(), &["commit", "-q", "--allow-empty", "-m", "one"]);
        let answer = read_folder(dir.path(), 0, &mut |_| {
            Err(CodedError::new(ErrorCode::JobCancelled))
        });
        assert!(answer.is_err_and(|error| {
            codeskimr_codes::Coded::code(&error) == ErrorCode::JobCancelled
        }));
    }

    #[test]
    fn a_folder_without_a_repository_is_a_source_that_cannot_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let answer = read_folder(dir.path(), 0, &mut |_| Ok(()));
        assert!(answer.is_err_and(|error| {
            codeskimr_codes::Coded::code(&error) == ErrorCode::ProjectSourceInvalid
        }));
    }
}
