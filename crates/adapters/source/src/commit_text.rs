//! Reading lines of a file of a Git clone as it was at a commit (ADR 0291, working mode).
//!
//! The clone is opened like every repository the reader looks at (`refs::open`: isolated options,
//! its own `.git`, owned by the user), nothing is written and no program is started. Only a
//! regular file within the byte limit is decoded, and the commit, every tree on the way and the file
//! are checked for size and delta chain before they are decoded; a link, a folder or a submodule is
//! treated as not found. No attribute, filter or text conversion is looked at.

use std::path::Path;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Excerpt, SourceAtCommit};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, FolderPath, RelativePath};
use gix::{ObjectId, Repository};

use crate::consts::{
    MAX_COMMIT_OBJECT_BYTES, MAX_DELTA_CHAIN, MAX_TREE_OBJECT_BYTES, RELATIVE_PATH_SEPARATOR,
};
use crate::refs::{commit_of, open, readable};
use crate::text::{excerpt_of, not_found};

/// Reads lines of the files of a clone at a commit.
#[derive(Debug, Clone, Copy, Default)]
pub struct CommitText;

/// The root tree of `commit`, if the commit and its tree may be read (size and delta chain).
fn root_tree<'a>(
    repository: &'a Repository,
    commit: &CommitHash,
) -> Result<gix::Tree<'a>, CodedError> {
    let wanted = ObjectId::from_hex(commit.as_str().as_bytes()).map_err(|_| not_found())?;
    let commit_id = commit_of(repository, wanted).ok_or_else(not_found)?;
    if !readable(repository, commit_id, MAX_COMMIT_OBJECT_BYTES) {
        return Err(not_found());
    }
    let tree_id = repository
        .find_commit(commit_id)
        .and_then(|found| found.tree_id())
        .map_err(|_| not_found())?
        .detach();
    tree_in(repository, tree_id)
}

/// The tree `id`, if it may be read (size and delta chain).
fn tree_in(repository: &Repository, id: ObjectId) -> Result<gix::Tree<'_>, CodedError> {
    if !readable(repository, id, MAX_TREE_OBJECT_BYTES) {
        return Err(not_found());
    }
    repository.find_tree(id).map_err(|_| not_found())
}

/// The id of the regular file at `path` below `tree`: the path is walked name by name, and every
/// tree on the way is checked before it is decoded. A link, a submodule or a folder at the end is
/// not found.
fn file_id<'a>(
    repository: &'a Repository,
    mut tree: gix::Tree<'a>,
    path: &RelativePath,
) -> Result<ObjectId, CodedError> {
    let mut names = path.as_str().split(RELATIVE_PATH_SEPARATOR).peekable();
    while let Some(name) = names.next() {
        let entry = tree.find_entry(name).ok_or_else(not_found)?;
        let (mode, id) = (entry.mode(), entry.object_id());
        if names.peek().is_none() {
            return mode.is_blob().then_some(id).ok_or_else(not_found);
        }
        if !mode.is_tree() {
            return Err(not_found());
        }
        tree = tree_in(repository, id)?;
    }
    Err(not_found())
}

/// The contents of `path` in the tree of `commit`, if it is a regular file the limit allows.
fn blob_at(
    root: &FolderPath,
    commit: &CommitHash,
    path: &RelativePath,
    max_bytes: u64,
) -> Result<Vec<u8>, CodedError> {
    let repository = open(Path::new(root.as_str())).ok_or_else(not_found)?;
    let tree = root_tree(&repository, commit)?;
    let id = file_id(&repository, tree, path)?;
    let header = repository.find_header(id).map_err(|_| not_found())?;
    if header
        .num_deltas()
        .is_some_and(|depth| depth > MAX_DELTA_CHAIN)
    {
        return Err(not_found());
    }
    if header.size() > max_bytes {
        return Err(CodedError::new(ErrorCode::SourceTooLarge));
    }
    Ok(repository
        .find_blob(id)
        .map_err(|_| not_found())?
        .detach()
        .data)
}

impl SourceAtCommit for CommitText {
    fn excerpt_at(
        &self,
        at: (&FolderPath, &CommitHash),
        path: &RelativePath,
        range: (u32, u32),
        limits: (u32, u64),
    ) -> Result<Excerpt, CodedError> {
        let bytes = blob_at(at.0, at.1, path, limits.1)?;
        excerpt_of(&bytes, range, limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack_tests::add_pack_bomb;
    use crate::testing_git::git;
    use codeskimr_codes::Coded;
    use std::fs;

    const LIMITS: (u32, u64) = (100, 10_000);

    /// A clone with two commits: the file has three lines in the first and its middle line
    /// changed in the second. Returns the folder and the hashes of both commits.
    fn clone_with_two_commits() -> (tempfile::TempDir, CommitHash, CommitHash) {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        fs::write(dir.path().join("a.txt"), "one\ntwo\nthree\n").unwrap();
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "first"]);
        let first = head(dir.path());
        fs::write(dir.path().join("a.txt"), "one\nTWO\nthree\n").unwrap();
        git(dir.path(), &["commit", "-q", "-a", "-m", "second"]);
        let second = head(dir.path());
        (dir, first, second)
    }

    fn head(folder: &Path) -> CommitHash {
        let repository = open(folder).unwrap();
        let id = repository.head_id().unwrap().to_hex().to_string();
        CommitHash::new(id).unwrap()
    }

    fn read(
        dir: &tempfile::TempDir,
        commit: &CommitHash,
        path: &str,
    ) -> Result<Excerpt, CodedError> {
        let root = FolderPath::new(dir.path().to_str().unwrap()).unwrap();
        CommitText.excerpt_at(
            (&root, commit),
            &RelativePath::new(path).unwrap(),
            (1, 3),
            LIMITS,
        )
    }

    #[test]
    fn a_file_is_read_as_it_was_at_each_commit_whatever_the_working_tree_holds() {
        let (dir, first, second) = clone_with_two_commits();
        fs::write(dir.path().join("a.txt"), "changed on disk\n").unwrap();
        assert_eq!(
            read(&dir, &first, "a.txt").unwrap().lines,
            ["one", "two", "three"]
        );
        assert_eq!(
            read(&dir, &second, "a.txt").unwrap().lines,
            ["one", "TWO", "three"]
        );
    }

    #[test]
    fn a_commit_with_a_huge_base_and_a_tiny_delta_is_not_inflated_and_is_not_found() {
        let (dir, _first, _second) = clone_with_two_commits();
        let bomb = add_pack_bomb(dir.path(), 40 * 1024 * 1024);
        let error = read(&dir, &CommitHash::new(bomb).unwrap(), "a.txt").unwrap_err();
        assert_eq!(error.code().entry().id, "SRC-201");
    }

    #[test]
    fn what_is_missing_is_not_found() {
        let (dir, first, _) = clone_with_two_commits();
        let unknown = CommitHash::new("0".repeat(40)).unwrap();
        for (commit, path) in [(&first, "missing.txt"), (&unknown, "a.txt")] {
            let error = read(&dir, commit, path).unwrap_err();
            assert_eq!(error.code().entry().id, "SRC-201");
        }
    }

    #[test]
    fn a_folder_and_a_file_over_the_limit_are_refused() {
        let (dir, first, _) = clone_with_two_commits();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub/b.txt"), "x\n").unwrap();
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "third"]);
        let third = head(dir.path());
        let folder = read(&dir, &third, "sub").unwrap_err();
        assert_eq!(folder.code().entry().id, "SRC-201");
        let root = FolderPath::new(dir.path().to_str().unwrap()).unwrap();
        let path = RelativePath::new("a.txt").unwrap();
        let big = CommitText.excerpt_at((&root, &first), &path, (1, 3), (100, 4));
        assert_eq!(big.unwrap_err().code().entry().id, "SRC-501");
    }

    /// The tracing output of `work`, as text.
    fn logged(work: impl FnOnce()) -> String {
        #[derive(Clone, Default)]
        struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Captured {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        impl tracing_subscriber::fmt::MakeWriter<'_> for Captured {
            type Writer = Self;
            fn make_writer(&self) -> Self {
                self.clone()
            }
        }
        let captured = Captured::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(captured.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::TRACE)
            .finish();
        tracing::subscriber::with_default(subscriber, work);
        let bytes = captured.0.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    }

    /// Canary text in a file at a commit (issue #2337, S-02): the text comes out of the read that
    /// succeeds, and no error of the failing reads (`SRC-201`, `SRC-501`) and no log line of any of
    /// them holds a line of it.
    #[test]
    fn a_canary_line_of_the_code_reaches_no_error_and_no_log() {
        const CANARY: &str = "ghp_CANARYcccccccccccccccccccccccccccccccccccc";
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        fs::write(dir.path().join("a.txt"), format!("one\n{CANARY}\nthree\n")).unwrap();
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "canary"]);
        let commit = head(dir.path());
        let root = FolderPath::new(dir.path().to_str().unwrap()).unwrap();
        let path = RelativePath::new("a.txt").unwrap();
        let log = logged(|| {
            // the control: the text is read, so the search below looks at something
            let shown = CommitText.excerpt_at((&root, &commit), &path, (1, 3), LIMITS);
            assert_eq!(shown.unwrap().lines[1], CANARY);
            let too_large = CommitText.excerpt_at((&root, &commit), &path, (1, 3), (100, 4));
            let missing = RelativePath::new("missing.txt").unwrap();
            let not_found = CommitText.excerpt_at((&root, &commit), &missing, (1, 3), LIMITS);
            let refusals = [too_large.unwrap_err(), not_found.unwrap_err()];
            let ids: Vec<&str> = refusals
                .iter()
                .map(|error| error.code().entry().id)
                .collect();
            assert_eq!(ids, ["SRC-501", "SRC-201"]);
            for error in &refusals {
                for text in [error.to_string(), format!("{error:?}")] {
                    assert!(!text.contains(CANARY) && !text.contains("three"), "{text}");
                }
            }
        });
        assert!(!log.contains(CANARY) && !log.contains("three"), "{log}");
    }

    #[test]
    fn a_folder_that_is_no_clone_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let commit = CommitHash::new("1".repeat(40)).unwrap();
        let error = read(&dir, &commit, "a.txt").unwrap_err();
        assert_eq!(error.code().entry().id, "SRC-201");
    }

    #[test]
    fn a_file_in_a_folder_is_read_and_a_link_or_a_submodule_is_not_found() {
        let (dir, _, _) = clone_with_two_commits();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub/b.txt"), "deep\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("a.txt", dir.path().join("link.txt")).unwrap();
        git(dir.path(), &["add", "."]);
        let gitlink = format!("160000,{},module", "2".repeat(40));
        git(
            dir.path(),
            &["update-index", "--add", "--cacheinfo", &gitlink],
        );
        git(dir.path(), &["commit", "-q", "-m", "more"]);
        let commit = head(dir.path());
        assert_eq!(read(&dir, &commit, "sub/b.txt").unwrap().lines, ["deep"]);
        for path in ["module", "sub/b.txt/x", "sub/missing.txt"] {
            let error = read(&dir, &commit, path).unwrap_err();
            assert_eq!(error.code().entry().id, "SRC-201", "{path}");
        }
        #[cfg(unix)]
        assert_eq!(
            read(&dir, &commit, "link.txt")
                .unwrap_err()
                .code()
                .entry()
                .id,
            "SRC-201"
        );
    }

    #[test]
    fn a_commit_over_the_limit_is_not_read() {
        let (dir, _, _) = clone_with_two_commits();
        let big = "x".repeat(usize::try_from(MAX_COMMIT_OBJECT_BYTES).unwrap() + 1);
        fs::write(dir.path().join("message.txt"), big).unwrap();
        git(
            dir.path(),
            &["commit", "-q", "--allow-empty", "-F", "message.txt"],
        );
        let commit = head(dir.path());
        let error = read(&dir, &commit, "a.txt").unwrap_err();
        assert_eq!(error.code().entry().id, "SRC-201");
    }
}
